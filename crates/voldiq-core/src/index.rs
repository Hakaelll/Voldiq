use crate::{Entry, Error, Issue, Kind, NodeId, Result, search::CompiledQuery};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
pub(crate) mod rank;

pub(crate) struct PreparedQuery<'i, 'q> {
    index: &'i Index,
    compiled: &'q CompiledQuery<'q>,
    applications: Option<crate::applications::capture::ApplicationMatches>,
}

impl PreparedQuery<'_, '_> {
    pub(crate) fn matches(
        &self,
        id: NodeId,
        budget: &mut u64,
        cancelled: &mut impl FnMut() -> bool,
    ) -> Result<Option<bool>> {
        let entry = self.index.entry(id)?;
        if self
            .applications
            .as_ref()
            .is_some_and(|matches| !matches.contains(id))
        {
            return Ok(Some(false));
        }
        self.index
            .matches_metadata(self.compiled, entry, budget, cancelled)
    }
}

pub struct Index {
    pub observation: Option<Observation>,
    pub root: PathBuf,
    pub entries: Vec<Entry>,
    pub issues: Vec<Issue>,
    pub error_count: u64,
    pub native_names: std::collections::HashMap<NodeId, std::ffi::OsString>,
    pub root_identity: Option<(u64, u64)>,
    pub exclusions: Vec<PathBuf>,
    pub snapshot_id: Option<i64>,
    pub snapshot_allocation: Option<crate::space::AllocationEvidence>,
    pub captured_caches: Vec<crate::developer::CacheEvidence>,
    pub captured_applications: Option<crate::applications::Capture>,
    pub captured_libraries: Option<crate::libraries::Capture>,
    pub ntfs_checkpoint: Option<crate::ntfs::Checkpoint>,
}

pub const ACCOUNTING_VERSION: u32 = 1;

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct Observation {
    pub completed_at: u64,
    pub complete: bool,
    pub engine_version: String,
    pub accounting_version: u32,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Query {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent: Option<NodeId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<NodeId>,
    pub text: String,
    pub expression: String,
    pub extension: String,
    pub without_extension: bool,
    pub min_size: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub modified_before: Option<u64>,
    pub files_only: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<Kind>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cloud: Option<crate::cloud::CloudFilter>,
    pub sort: String,
    pub offset: usize,
    pub limit: usize,
}

impl Default for Query {
    fn default() -> Self {
        Self {
            parent: None,
            scope: None,
            text: String::new(),
            expression: String::new(),
            extension: String::new(),
            without_extension: false,
            min_size: 0,
            modified_before: None,
            files_only: false,
            kind: None,
            cloud: None,
            sort: "size".into(),
            offset: 0,
            limit: 100,
        }
    }
}

#[derive(Serialize)]
pub struct Page {
    pub items: Vec<Entry>,
    pub total: usize,
    pub largest: u64,
    pub analysis: DetailAnalysis,
}

#[derive(Serialize)]
pub struct Details {
    pub entry: Entry,
    pub path: String,
    pub path_exact: bool,
    pub ancestors: Vec<Entry>,
    pub sensitive: Option<crate::security::SensitiveWarning>,
    pub analysis: DetailAnalysis,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DetailAnalysis {
    Indexed {
        observation: Option<Observation>,
    },
    Snapshot {
        snapshot_id: i64,
        observation: Option<Observation>,
    },
}

#[derive(Serialize)]
pub struct FileType {
    pub extension: Option<String>,
    pub bytes: u64,
    pub count: u64,
}

#[derive(Serialize)]
pub struct FileTypes {
    pub items: Vec<FileType>,
    pub total_bytes: u64,
    pub total_files: u64,
    pub total_folders: u64,
    pub largest_files: Vec<RankedEntry>,
    pub largest_folders: Vec<RankedEntry>,
}

#[derive(Serialize)]
pub struct RankedEntry {
    pub entry: Entry,
    pub path: String,
}

fn retain_largest<'a>(ranking: &mut Vec<&'a Entry>, entry: &'a Entry) {
    const LIMIT: usize = 10;
    let key = |entry: &Entry| (std::cmp::Reverse(entry.logical), entry.id.0);
    if ranking.len() == LIMIT {
        if key(entry) >= key(ranking[LIMIT - 1]) {
            return;
        }
        ranking.pop();
    }
    let insertion = ranking.partition_point(|current| key(current) < key(entry));
    ranking.insert(insertion, entry);
}

impl Index {
    pub fn analysis(&self) -> DetailAnalysis {
        let observation = self.observation.clone();
        match self.snapshot_id {
            Some(snapshot_id) => DetailAnalysis::Snapshot {
                snapshot_id,
                observation,
            },
            None => DetailAnalysis::Indexed { observation },
        }
    }

    pub(crate) fn record_observation(&mut self, cancelled: bool) {
        self.observation = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .ok()
            .map(|time| Observation {
                completed_at: time.as_secs(),
                complete: !cancelled
                    && self.error_count == 0
                    && self.entries.first().is_some_and(|root| !root.incomplete),
                engine_version: env!("CARGO_PKG_VERSION").into(),
                accounting_version: ACCOUNTING_VERSION,
            });
    }

    pub(crate) fn pin_folder(&self, node: NodeId) -> Result<crate::agents::AuthorizedPath> {
        let entry = self.entry(node)?;
        let expected = if node == NodeId(0) {
            self.root_identity
        } else {
            entry.file_state.map(|state| state.identity)
        }
        .ok_or_else(|| {
            Error::Invalid("Folder identity was not captured. Rescan before continuing.".into())
        })?;
        self.pin_folder_expected(node, expected)
    }
    pub(crate) fn pin_folder_expected(
        &self,
        node: NodeId,
        expected: (u64, u64),
    ) -> Result<crate::agents::AuthorizedPath> {
        let entry = self.entry(node)?;
        if entry.kind != Kind::Directory {
            return Err(Error::Invalid(
                "This action requires an indexed local directory.".into(),
            ));
        }
        let root = crate::agents::pin_directory(&self.root)?;
        let folder = crate::agents::pin_directory(&self.path(node)?)?;
        if Some(root.identity()) != self.root_identity || folder.identity() != expected {
            return Err(Error::Invalid(
                "Folder identity changed or was not captured. Rescan before continuing.".into(),
            ));
        }
        Ok(folder)
    }
    pub fn entry(&self, id: NodeId) -> Result<&Entry> {
        self.entries.get(id.0 as usize).ok_or_else(|| {
            Error::Invalid("Item is no longer in the index. Rescan and try again.".into())
        })
    }

    pub fn path(&self, id: NodeId) -> Result<PathBuf> {
        self.path_inner(id, || false)?
            .ok_or_else(|| Error::Invalid("Query cancelled.".into()))
    }

    pub fn path_cancellable(
        &self,
        id: NodeId,
        cancelled: impl FnMut() -> bool,
    ) -> Result<Option<PathBuf>> {
        self.path_inner(id, cancelled)
    }

    fn path_inner(
        &self,
        id: NodeId,
        mut cancelled: impl FnMut() -> bool,
    ) -> Result<Option<PathBuf>> {
        if cancelled() {
            return Ok(None);
        }
        let mut names = Vec::new();
        let mut node = self.entry(id)?;
        while let Some(parent) = node.parent {
            if names.len() % 256 == 0 && cancelled() {
                return Ok(None);
            }
            names.push(
                self.native_names
                    .get(&node.id)
                    .map(|name| name.as_os_str())
                    .unwrap_or_else(|| std::ffi::OsStr::new(&node.name)),
            );
            node = self.entry(parent)?;
        }
        let mut path = self.root.clone();
        for (position, name) in names.into_iter().rev().enumerate() {
            if position % 256 == 0 && cancelled() {
                return Ok(None);
            }
            path.push(name);
        }
        if cancelled() {
            return Ok(None);
        }
        Ok(Some(path))
    }

    pub fn details(&self, id: NodeId) -> Result<Details> {
        self.details_cancellable(id, || false)?
            .ok_or_else(|| Error::Invalid("Query cancelled.".into()))
    }

    pub fn details_cancellable(
        &self,
        id: NodeId,
        mut cancelled: impl FnMut() -> bool,
    ) -> Result<Option<Details>> {
        if cancelled() {
            return Ok(None);
        }
        let entry = self.entry(id)?.clone();
        let mut ancestors = Vec::new();
        let mut parent = entry.parent;
        while let Some(id) = parent {
            if ancestors.len() % 256 == 0 && cancelled() {
                return Ok(None);
            }
            let node = self.entry(id)?;
            ancestors.push(node.clone());
            parent = node.parent;
        }
        for position in 0..ancestors.len() / 2 {
            if position % 256 == 0 && cancelled() {
                return Ok(None);
            }
            let last = ancestors.len() - 1 - position;
            ancestors.swap(position, last);
        }
        let Some(path) = self.path_inner(id, &mut cancelled)? else {
            return Ok(None);
        };
        let details = Details {
            sensitive: crate::security::warning(&path),
            entry,
            path: path.to_string_lossy().into_owned(),
            path_exact: path.to_str().is_some(),
            ancestors,
            analysis: self.analysis(),
        };
        if cancelled() {
            return Ok(None);
        }
        Ok(Some(details))
    }

    pub fn in_scope(&self, id: NodeId, scope: NodeId) -> bool {
        if scope == NodeId(0) {
            return true;
        }
        let mut next = Some(id);
        while let Some(id) = next {
            if id == scope {
                return true;
            }
            next = self.entries[id.0 as usize].parent;
        }
        false
    }

    pub fn query(&self, query: &Query) -> Result<Page> {
        self.query_compiled(&query.compile()?)
    }

    pub fn query_compiled(&self, query: &CompiledQuery<'_>) -> Result<Page> {
        self.query_inner(query, || false, false)?
            .ok_or_else(|| Error::Invalid("Query cancelled.".into()))
    }

    pub fn query_cancellable(
        &self,
        query: &Query,
        cancelled: impl FnMut() -> bool,
    ) -> Result<Option<Page>> {
        self.query_inner(&query.compile()?, cancelled, true)
    }

    pub(crate) fn validate_query_scope(&self, compiled: &CompiledQuery<'_>) -> Result<()> {
        for id in [compiled.query.parent, compiled.query.scope]
            .into_iter()
            .flatten()
        {
            self.entry(id)?;
        }
        Ok(())
    }

    pub(crate) fn prepare_query<'i, 'q>(
        &'i self,
        compiled: &'q CompiledQuery<'q>,
        capture: Option<&crate::applications::Capture>,
        cancelled: &mut impl FnMut() -> bool,
    ) -> Result<Option<PreparedQuery<'i, 'q>>> {
        self.validate_query_scope(compiled)?;
        if cancelled() {
            return Ok(None);
        }
        let applications = if let Some(filter) = compiled.search.application_filter() {
            let capture = capture.or(self.captured_applications.as_ref()).ok_or_else(|| Error::Invalid("Application evidence was not captured for this analysis. Run a new scan to search by application.".into()))?;
            let result = capture.matching_files(self, &filter, compiled.query.scope, cancelled);
            if cancelled() {
                return Ok(None);
            }
            Some(result?)
        } else {
            None
        };
        Ok(Some(PreparedQuery {
            index: self,
            compiled,
            applications,
        }))
    }

    fn matches_metadata(
        &self,
        compiled: &CompiledQuery<'_>,
        entry: &Entry,
        budget: &mut u64,
        cancelled: &mut impl FnMut() -> bool,
    ) -> Result<Option<bool>> {
        let query = compiled.query;
        if entry.id == NodeId(0) || query.parent.is_some_and(|id| entry.parent != Some(id)) {
            return Ok(Some(false));
        }
        if let Some(scope) = query.scope {
            match self.scope_matches(entry.id, scope, cancelled) {
                None => return Ok(None),
                Some(false) => return Ok(Some(false)),
                Some(true) => {}
            }
        }
        match compiled.search.matches_entry(entry, budget, cancelled)? {
            None => return Ok(None),
            Some(false) => return Ok(Some(false)),
            Some(true) => {}
        }
        if compiled.search.needs_path() {
            let Some(path) = self.path_cancellable(entry.id, &mut *cancelled)? else {
                return Ok(None);
            };
            return Ok(compiled
                .search
                .matches_path(path.to_str(), budget, cancelled)?);
        }
        Ok(Some(true))
    }

    fn query_inner(
        &self,
        compiled: &CompiledQuery<'_>,
        mut cancelled: impl FnMut() -> bool,
        cancellable_ranking: bool,
    ) -> Result<Option<Page>> {
        if cancelled() {
            return Ok(None);
        }
        let query = compiled.query;
        let Some(prepared) = self.prepare_query(compiled, None, &mut cancelled)? else {
            return Ok(None);
        };
        let mut budget = crate::search::GLOB_WORK_LIMIT;
        let mut matches = Vec::new();
        let mut largest = 0;
        for (position, entry) in self.entries.iter().skip(1).enumerate() {
            if position % 256 == 0 && cancelled() {
                return Ok(None);
            }
            match prepared.matches(entry.id, &mut budget, &mut cancelled)? {
                None => return Ok(None),
                Some(false) => continue,
                Some(true) => {}
            }
            matches.push(entry);
            largest = largest.max(entry.logical);
        }
        if cancelled() {
            return Ok(None);
        }
        let total = matches.len();
        if query.offset >= total {
            return Ok(Some(Page {
                total,
                largest,
                items: Vec::new(),
                analysis: self.analysis(),
            }));
        }
        let compare = |a: &&Entry, b: &&Entry| match query.sort.as_str() {
            "allocated" => {
                let known = |entry: &Entry| {
                    (entry.allocation_known || entry.allocated > 0).then_some(entry.allocated)
                };
                known(b).cmp(&known(a)).then(a.id.0.cmp(&b.id.0))
            }
            "name" => compare_name(&a.name, &b.name).then(a.id.0.cmp(&b.id.0)),
            "modified" => b.modified.cmp(&a.modified).then(a.id.0.cmp(&b.id.0)),
            _ => b.logical.cmp(&a.logical).then(a.id.0.cmp(&b.id.0)),
        };
        if query.offset > 0 {
            if cancellable_ranking {
                if !rank::select(&mut matches, query.offset, &compare, &mut cancelled) {
                    return Ok(None);
                }
            } else {
                matches.select_nth_unstable_by(query.offset, compare);
            }
        }
        let remaining = &mut matches[query.offset..];
        let limit = query.limit.clamp(1, 500).min(remaining.len());
        if limit < remaining.len() {
            if cancellable_ranking {
                if !rank::select(remaining, limit, &compare, &mut cancelled) {
                    return Ok(None);
                }
            } else {
                remaining.select_nth_unstable_by(limit, compare);
            }
        }
        let page = &mut remaining[..limit];
        page.sort_unstable_by(compare);
        if cancelled() {
            return Ok(None);
        }
        Ok(Some(Page {
            total,
            largest,
            items: page.iter().map(|entry| (*entry).clone()).collect(),
            analysis: self.analysis(),
        }))
    }

    pub fn file_types(&self, scope: NodeId) -> Result<FileTypes> {
        self.file_types_inner(scope, || false, false)?
            .ok_or_else(|| Error::Invalid("Query cancelled.".into()))
    }

    pub fn file_types_cancellable(
        &self,
        scope: NodeId,
        cancelled: impl FnMut() -> bool,
    ) -> Result<Option<FileTypes>> {
        self.file_types_inner(scope, cancelled, true)
    }

    fn scope_matches(
        &self,
        id: NodeId,
        scope: NodeId,
        cancelled: &mut impl FnMut() -> bool,
    ) -> Option<bool> {
        if scope == NodeId(0) {
            return Some(true);
        }
        let mut parent = Some(id);
        let mut depth = 0;
        while let Some(id) = parent {
            if id == scope {
                return Some(true);
            }
            if depth % 256 == 0 && cancelled() {
                return None;
            }
            parent = self.entries[id.0 as usize].parent;
            depth += 1;
        }
        Some(false)
    }

    fn file_types_inner(
        &self,
        scope: NodeId,
        mut cancelled: impl FnMut() -> bool,
        cancellable_ranking: bool,
    ) -> Result<Option<FileTypes>> {
        if cancelled() {
            return Ok(None);
        }
        self.entry(scope)?;
        let mut types =
            std::collections::HashMap::<Option<std::borrow::Cow<'_, str>>, (u64, u64)>::new();
        let mut total_bytes = 0;
        let mut total_files = 0;
        let mut total_folders = 0;
        let mut largest_files = Vec::new();
        let mut largest_folders = Vec::new();
        for (position, entry) in self.entries.iter().enumerate() {
            if position % 256 == 0 && cancelled() {
                return Ok(None);
            }
            let file = entry.is_metadata_file();
            let folder = entry.id != scope && entry.is_metadata_directory();
            if !file && !folder {
                continue;
            }
            match self.scope_matches(entry.id, scope, &mut cancelled) {
                None => return Ok(None),
                Some(false) => continue,
                Some(true) => {}
            }
            if folder {
                total_folders += 1;
                retain_largest(&mut largest_folders, entry);
                continue;
            }
            retain_largest(&mut largest_files, entry);
            let ext = std::path::Path::new(&entry.name)
                .extension()
                .map(|extension| {
                    let extension = extension.to_string_lossy();
                    if extension.is_ascii()
                        && !extension.bytes().any(|byte| byte.is_ascii_uppercase())
                    {
                        extension
                    } else {
                        std::borrow::Cow::Owned(extension.to_lowercase())
                    }
                });
            let total = types.entry(ext).or_default();
            total.0 += entry.logical;
            total.1 += 1;
            total_bytes += entry.logical;
            total_files += 1;
        }
        if cancelled() {
            return Ok(None);
        }
        let mut result = Vec::with_capacity(types.len());
        for (position, (extension, (bytes, count))) in types.into_iter().enumerate() {
            if position % 256 == 0 && cancelled() {
                return Ok(None);
            }
            result.push(FileType {
                extension: extension.map(std::borrow::Cow::into_owned),
                bytes,
                count,
            });
        }
        let compare =
            |a: &FileType, b: &FileType| b.bytes.cmp(&a.bytes).then(a.extension.cmp(&b.extension));
        if result.len() > 30 {
            if cancellable_ranking {
                if !rank::select(&mut result, 30, &compare, &mut cancelled) {
                    return Ok(None);
                }
            } else {
                result.select_nth_unstable_by(30, compare);
            }
        }
        // shortcut: only the largest 30 extension groups cross IPC; request a filtered file list to inspect the rest.
        result.truncate(30);
        result.sort_unstable_by(compare);
        if cancelled() {
            return Ok(None);
        }
        let mut ranked = |entries: Vec<&Entry>| -> Result<Option<Vec<RankedEntry>>> {
            let mut items = Vec::with_capacity(entries.len());
            for entry in entries {
                let Some(path) = self.path_cancellable(entry.id, &mut cancelled)? else {
                    return Ok(None);
                };
                items.push(RankedEntry {
                    entry: entry.clone(),
                    path: path.to_string_lossy().into_owned(),
                });
            }
            Ok(Some(items))
        };
        let Some(largest_files) = ranked(largest_files)? else {
            return Ok(None);
        };
        let Some(largest_folders) = ranked(largest_folders)? else {
            return Ok(None);
        };
        Ok(Some(FileTypes {
            items: result,
            total_bytes,
            total_files,
            total_folders,
            largest_files,
            largest_folders,
        }))
    }

    pub fn accumulate(&mut self, child: &Entry) {
        let mut parent = child.parent;
        while let Some(id) = parent {
            let entry = &mut self.entries[id.0 as usize];
            entry.logical += child.logical;
            entry.allocated += child.allocated;
            entry.allocation_known &= child.allocation_known;
            entry.files += child.files;
            entry.incomplete |= child.incomplete;
            parent = entry.parent;
        }
    }
}

fn compare_name(a: &str, b: &str) -> std::cmp::Ordering {
    if a.is_ascii() && b.is_ascii() {
        a.bytes()
            .map(|byte| byte.to_ascii_lowercase())
            .cmp(b.bytes().map(|byte| byte.to_ascii_lowercase()))
    } else {
        a.to_lowercase().cmp(&b.to_lowercase())
    }
}
