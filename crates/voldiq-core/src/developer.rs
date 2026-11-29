use crate::metadata::Eligibility;
use crate::{Kind, NodeId, Result, index::Index};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

pub mod git;
#[cfg(windows)]
mod go;
#[cfg(windows)]
pub use go::go_cache_locations;
mod package_context;
pub use package_context::{Context as PackageContext, Status as PackageStatus};

pub struct CacheLocation {
    pub path: PathBuf,
    pub tool: &'static str,
    pub category: Category,
}

pub struct CacheEvidence {
    pub id: NodeId,
    pub tool: &'static str,
    pub category: Category,
}

pub(crate) const CACHE_TOOLS: [&str; 7] = ["Cargo", "Go", "npm", "pnpm", "pip", "Gradle", "NuGet"];

pub(crate) fn capture_caches(
    index: &Index,
    caches: &[CacheLocation],
    cancel: &std::sync::atomic::AtomicBool,
) -> Result<Vec<CacheEvidence>> {
    if caches.len() > 1024
        || caches
            .iter()
            .any(|cache| !CACHE_TOOLS.contains(&cache.tool))
    {
        return Err(crate::Error::Invalid(
            "Unsupported cache capture metadata.".into(),
        ));
    }
    if caches.is_empty() {
        return Ok(Vec::new());
    }
    let names: HashSet<_> = caches
        .iter()
        .filter_map(|cache| cache.path.file_name())
        .collect();
    let mut evidence = Vec::new();
    for entry in &index.entries {
        if cancel.load(std::sync::atomic::Ordering::Relaxed) {
            return Err(crate::Error::Invalid("Snapshot capture cancelled.".into()));
        }
        let name = index
            .native_names
            .get(&entry.id)
            .map(|name| name.as_os_str())
            .unwrap_or_else(|| std::ffi::OsStr::new(&entry.name));
        if entry.kind == Kind::Directory && (entry.id == NodeId(0) || names.contains(name)) {
            let path = index.path(entry.id)?;
            if let Some(cache) = matching_cache(&path, entry.id == NodeId(0), caches) {
                evidence.push(CacheEvidence {
                    id: entry.id,
                    tool: cache.tool,
                    category: cache.category,
                });
                if evidence.len() > 1024 {
                    return Err(crate::Error::Invalid(
                        "Too many captured cache roots.".into(),
                    ));
                }
            }
        }
    }
    Ok(evidence)
}

fn matching_cache<'a>(
    path: &std::path::Path,
    scoped: bool,
    caches: &'a [CacheLocation],
) -> Option<&'a CacheLocation> {
    caches
        .iter()
        .filter(|cache| path == cache.path || (scoped && path.starts_with(&cache.path)))
        .max_by_key(|cache| {
            (
                cache.path.components().count(),
                cache.category == Category::Dependencies,
            )
        })
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Category {
    Dependencies,
    Build,
    Cache,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Sort {
    #[default]
    Size,
    Name,
}

#[derive(Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Query {
    pub scope: NodeId,
    pub offset: usize,
    pub limit: usize,
    pub category: Option<Category>,
    pub sort: Sort,
}

impl Default for Query {
    fn default() -> Self {
        Self {
            scope: NodeId(0),
            offset: 0,
            limit: 50,
            category: None,
            sort: Sort::Size,
        }
    }
}

#[derive(Serialize)]
pub struct Item {
    pub id: NodeId,
    pub path: String,
    pub tool: &'static str,
    pub category: Category,
    pub logical: u64,
    pub allocated: u64,
    pub files: u64,
    pub incomplete: bool,
    pub allocation_known: bool,
    pub package_context: Option<PackageContext>,
}

#[derive(Serialize)]
pub struct Page {
    pub items: Vec<Item>,
    pub total: usize,
    pub logical: u64,
    pub allocated: u64,
    pub categories: Vec<CategoryTotal>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct CategoryTotal {
    pub category: Category,
    pub directories: usize,
    pub logical: u64,
}

/// Classifies indexed project directories. It does not discover or remove data on disk.
pub fn query(index: &Index, query: &Query) -> Result<Page> {
    query_with_caches(index, query, &[])
}

fn classified(
    index: &Index,
    scope: NodeId,
    caches: &[CacheLocation],
) -> Result<(Vec<Item>, Vec<NodeId>)> {
    index.entry(scope)?;
    let captured;
    let caches = if index.snapshot_id.is_some() {
        captured = index
            .captured_caches
            .iter()
            .map(|cache| {
                Ok(CacheLocation {
                    path: index.path(cache.id)?,
                    tool: cache.tool,
                    category: cache.category,
                })
            })
            .collect::<Result<Vec<_>>>()?;
        captured.as_slice()
    } else {
        caches
    };
    let cache_names: HashSet<_> = caches
        .iter()
        .filter_map(|cache| cache.path.file_name())
        .collect();
    let mut markers: HashMap<NodeId, HashSet<&str>> = HashMap::new();
    let mut packages = package_context::Signals::default();
    for entry in &index.entries {
        packages.observe(index, entry);
        if entry.kind != Kind::File || entry.incomplete {
            continue;
        }
        if let Some(parent) = entry.parent
            && (matches!(
                entry.name.as_str(),
                "Cargo.toml"
                    | "package.json"
                    | "pyproject.toml"
                    | "CMakeLists.txt"
                    | "build.gradle"
                    | "build.gradle.kts"
                    | "settings.gradle"
                    | "settings.gradle.kts"
            ) || entry.name.ends_with(".csproj")
                || entry.name.ends_with(".fsproj"))
        {
            markers.entry(parent).or_default().insert(&entry.name);
        }
    }
    let mut candidates = Vec::new();
    let mut configured_children = Vec::new();
    for entry in &index.entries {
        if entry.kind != Kind::Directory || !index.in_scope(entry.id, scope) {
            continue;
        }
        let siblings = entry.parent.and_then(|parent| markers.get(&parent));
        let has = |marker| siblings.is_some_and(|set| set.contains(marker));
        let name = index
            .native_names
            .get(&entry.id)
            .map(|name| name.as_os_str())
            .unwrap_or_else(|| std::ffi::OsStr::new(&entry.name));
        let cache_classification =
            if !caches.is_empty() && (entry.id == scope || cache_names.contains(name)) {
                let path = index.path(entry.id)?;
                matching_cache(&path, entry.id == scope, caches)
                    .map(|cache| (cache.tool, cache.category))
            } else {
                None
            };
        let package = packages.classify(index, entry, scope);
        let classification = cache_classification
            .or_else(|| {
                package
                    .as_ref()
                    .map(|&(tool, _)| (tool, Category::Dependencies))
            })
            .or_else(|| match entry.name.as_str() {
                "target" if has("Cargo.toml") => Some(("Cargo", Category::Build)),
                "node_modules" if has("package.json") => Some(("Node.js", Category::Dependencies)),
                "dist" | "build" if has("package.json") => Some(("Node.js", Category::Build)),
                "build" if has("CMakeLists.txt") => Some(("CMake", Category::Build)),
                "__pycache__" => Some(("Python", Category::Cache)),
                ".gradle"
                    if has("build.gradle")
                        || has("build.gradle.kts")
                        || has("settings.gradle")
                        || has("settings.gradle.kts") =>
                {
                    Some(("Gradle", Category::Cache))
                }
                "bin" | "obj"
                    if siblings.is_some_and(|set| {
                        set.iter()
                            .any(|name| name.ends_with(".csproj") || name.ends_with(".fsproj"))
                    }) =>
                {
                    Some((".NET", Category::Build))
                }
                _ => None,
            });
        if let Some((tool, category)) = classification {
            if cache_classification.is_some_and(|(tool, category)| {
                category == Category::Dependencies || tool == "Cargo"
            }) {
                configured_children.push(entry.id);
            }
            let package_context = if cache_classification
                .is_some_and(|(_, category)| category == Category::Dependencies)
            {
                Some(PackageContext::shared(tool))
            } else {
                package
                    .filter(|_| cache_classification.is_none())
                    .map(|(_, context)| context)
            };
            candidates.push(Item {
                id: entry.id,
                path: String::new(),
                tool,
                category,
                logical: entry.logical,
                allocated: entry.allocated,
                files: entry.files,
                incomplete: entry.incomplete,
                allocation_known: entry.allocation_known,
                package_context,
            });
        }
    }
    Ok((candidates, configured_children))
}

#[derive(Default)]
pub(crate) struct BuildScopes {
    builds: HashSet<NodeId>,
    excluded: HashSet<NodeId>,
}

impl BuildScopes {
    pub(crate) fn contains(&self, index: &Index, id: NodeId) -> bool {
        let mut next = Some(id);
        let mut inside = false;
        while let Some(id) = next {
            if self.excluded.contains(&id) {
                return false;
            }
            inside |= self.builds.contains(&id);
            next = index.entries[id.0 as usize].parent;
        }
        inside
    }
}

pub(crate) fn project_build_scopes(index: &Index, caches: &[CacheLocation]) -> Result<BuildScopes> {
    let mut scopes = BuildScopes::default();
    let (candidates, _) = classified(index, NodeId(0), caches)?;
    for item in candidates {
        if item.category == Category::Build {
            scopes.builds.insert(item.id);
        } else {
            scopes.excluded.insert(item.id);
        }
    }
    Ok(scopes)
}

pub fn query_with_caches(index: &Index, query: &Query, caches: &[CacheLocation]) -> Result<Page> {
    query_with_protections(index, query, caches, None)
}

pub fn query_with_protections(
    index: &Index,
    query: &Query,
    caches: &[CacheLocation],
    protections: Option<&crate::metadata::Protections>,
) -> Result<Page> {
    let (mut candidates, configured_children) = classified(index, query.scope, caches)?;
    // Omit ambiguous aggregate cache rows from totals, retaining their full cleanup exclusions.
    let mut configured_ancestors = HashSet::new();
    for child in configured_children {
        let mut parent = index.entries[child.0 as usize].parent;
        while let Some(id) = parent {
            if !configured_ancestors.insert(id) {
                break;
            }
            parent = index.entries[id.0 as usize].parent;
        }
    }
    candidates.retain(|item| {
        item.category != Category::Cache || !configured_ancestors.contains(&item.id)
    });
    // Nested artifacts belong to the outer candidate so totals never double-count a subtree.
    let ids: HashSet<_> = candidates.iter().map(|item| item.id).collect();
    candidates.retain(|item| {
        let mut parent = index.entries[item.id.0 as usize].parent;
        while let Some(id) = parent {
            if ids.contains(&id) {
                return false;
            }
            parent = index.entries[id.0 as usize].parent;
        }
        true
    });
    let mut categories: Vec<_> = [Category::Dependencies, Category::Build, Category::Cache]
        .into_iter()
        .map(|category| CategoryTotal {
            category,
            directories: 0,
            logical: 0,
        })
        .collect();
    for item in &candidates {
        let slot = match item.category {
            Category::Dependencies => 0,
            Category::Build => 1,
            Category::Cache => 2,
        };
        categories[slot].logical += item.logical;
        categories[slot].directories += 1;
    }
    if let Some(category) = query.category {
        candidates.retain(|item| item.category == category);
    }
    let total = candidates.len();
    let logical = candidates.iter().map(|item| item.logical).sum();
    let allocated = candidates.iter().map(|item| item.allocated).sum();
    candidates.sort_unstable_by(|a, b| {
        let order = match query.sort {
            Sort::Size => b.logical.cmp(&a.logical),
            Sort::Name => index.entries[a.id.0 as usize]
                .name
                .cmp(&index.entries[b.id.0 as usize].name),
        };
        order.then(a.id.0.cmp(&b.id.0))
    });
    let mut items: Vec<_> = candidates
        .into_iter()
        .skip(query.offset)
        .take(query.limit.clamp(1, 100))
        .collect();
    let needs_pin = |item: &Item| {
        item.package_context
            .as_ref()
            .is_some_and(|context| context.status == PackageStatus::PossibleRemnant)
    };
    let cancel = AtomicBool::new(false);
    let mask = if items.iter().any(needs_pin) {
        protections.and_then(|policy| policy.for_index(index, &cancel).ok())
    } else {
        None
    };
    for item in &mut items {
        item.path = index.path(item.id)?.to_string_lossy().into_owned();
        if let Some(context) = &mut item.package_context
            && context.status == PackageStatus::PossibleRemnant
        {
            match mask
                .as_ref()
                .and_then(|mask| mask.eligibility(item.id).ok())
            {
                Some(Eligibility::Protected) => context.protected(),
                Some(Eligibility::Allowed) if index.pin_folder(item.id).is_ok() => {}
                _ => context.unverified(),
            }
        }
    }
    Ok(Page {
        items,
        total,
        logical,
        allocated,
        categories,
    })
}
