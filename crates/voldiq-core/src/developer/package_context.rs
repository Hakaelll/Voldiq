use crate::{Entry, Kind, NodeId, cloud::CloudState, index::Index, metadata::path_key};
use serde::Serialize;
use std::{borrow::Cow, collections::HashMap};

const OLD_INSTALL_SECONDS: u64 = 30 * 24 * 60 * 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    ProjectAssociated,
    SharedStore,
    PossibleRemnant,
    Protected,
    Unknown,
}

#[derive(Serialize)]
pub struct Context {
    pub status: Status,
    pub evidence: Cow<'static, str>,
    pub marker_modified: Option<u64>,
    pub rule_version: u8,
}

impl Context {
    fn new(
        status: Status,
        evidence: impl Into<Cow<'static, str>>,
        marker_modified: Option<u64>,
    ) -> Self {
        Self {
            status,
            evidence: evidence.into(),
            marker_modified,
            rule_version: 1,
        }
    }

    pub(super) fn shared(tool: &str) -> Self {
        let evidence = match tool {
            "Cargo" => "Indexed files in a shared Cargo registry source or Git checkout directory.",
            "Go" => "Indexed files in the shared Go module store.",
            "pnpm" => "Indexed files in the shared links directory of a pnpm store.",
            "NuGet" => "Falls within the recorded configuration for NuGet global packages.",
            _ => "Indexed files in a configured dependency store.",
        };
        Self::new(Status::SharedStore, evidence, None)
    }

    pub(super) fn unverified(&mut self) {
        self.status = Status::Unknown;
        self.evidence = "Recorded install layout found. Current folder identity or protection could not be confirmed.".into();
    }

    pub(super) fn protected(&mut self) {
        self.status = Status::Protected;
        self.evidence = "The package directory or its parent is protected from cleanup.".into();
    }
}

struct NodeLayout {
    tool: &'static str,
    install_marker: &'static str,
    lockfile: &'static str,
}

const NODE_LAYOUTS: [NodeLayout; 3] = [
    NodeLayout {
        tool: "npm",
        install_marker: ".package-lock.json",
        lockfile: "package-lock.json",
    },
    NodeLayout {
        tool: "pnpm",
        install_marker: ".modules.yaml",
        lockfile: "pnpm-lock.yaml",
    },
    NodeLayout {
        tool: "Yarn",
        install_marker: ".yarn-state.yml",
        lockfile: "yarn.lock",
    },
];

#[derive(Default)]
struct Markers {
    node_project: bool,
    node_lock: [bool; NODE_LAYOUTS.len()],
    node_install: [Option<NodeId>; NODE_LAYOUTS.len()],
    python_project: bool,
    python_lock: bool,
    venv_configuration: Option<NodeId>,
    venv_interpreter: bool,
    venv_packages: bool,
}

#[derive(Default)]
pub(super) struct Signals {
    by_parent: HashMap<NodeId, Markers>,
}

impl Signals {
    pub(super) fn observe(&mut self, index: &Index, entry: &Entry) {
        let Some(parent) = entry.parent else {
            return;
        };
        if entry.incomplete || entry.cloud != CloudState::NotPlaceholder {
            return;
        }
        if entry.kind == Kind::File {
            match entry.name.as_str() {
                "package.json" | "pnpm-workspace.yaml" => {
                    self.by_parent.entry(parent).or_default().node_project = true;
                }
                "pyproject.toml" | "Pipfile" | "requirements.txt" => {
                    self.by_parent.entry(parent).or_default().python_project = true;
                }
                "Pipfile.lock" | "poetry.lock" => {
                    self.by_parent.entry(parent).or_default().python_lock = true;
                }
                "pyvenv.cfg" => {
                    self.by_parent.entry(parent).or_default().venv_configuration = Some(entry.id);
                }
                name => {
                    for (position, layout) in NODE_LAYOUTS.iter().enumerate() {
                        if name == layout.install_marker {
                            self.by_parent.entry(parent).or_default().node_install[position] =
                                Some(entry.id);
                            break;
                        }
                        if name == layout.lockfile {
                            self.by_parent.entry(parent).or_default().node_lock[position] = true;
                            break;
                        }
                    }
                }
            }
        }
        if entry.kind == Kind::File && entry.name.eq_ignore_ascii_case("python.exe") {
            if let Some(root) = layout_root(index, parent, "Scripts") {
                self.by_parent.entry(root).or_default().venv_interpreter = true;
            }
        } else if entry.kind == Kind::Directory
            && entry.name.eq_ignore_ascii_case("site-packages")
            && let Some(root) = layout_root(index, parent, "Lib")
        {
            self.by_parent.entry(root).or_default().venv_packages = true;
        }
    }

    pub(super) fn classify(
        &self,
        index: &Index,
        entry: &Entry,
        scope: NodeId,
    ) -> Option<(&'static str, Context)> {
        let markers = self.by_parent.get(&entry.id);
        let parent = entry
            .parent
            .filter(|&id| index.in_scope(id, scope))
            .and_then(|id| index.entry(id).ok());
        let project = parent.and_then(|parent| self.by_parent.get(&parent.id));
        if entry.name.eq_ignore_ascii_case("node_modules") {
            return node_context(index, entry, parent, project, markers);
        }
        let markers = markers.filter(|files| files.venv_interpreter && files.venv_packages)?;
        let configuration = markers.venv_configuration?;
        let modified = marker_date(index, Some(configuration));
        let context = if project.is_some_and(|files| files.python_project) {
            Context::new(
                Status::ProjectAssociated,
                "The indexed pyvenv.cfg, Scripts/python.exe and Lib/site-packages match a Windows virtual environment beside a Python project marker.",
                modified,
            )
        } else if project.is_some_and(|files| files.python_lock)
            && possible(index, entry, parent, modified)
        {
            Context::new(
                Status::PossibleRemnant,
                "The Windows environment has a pyvenv.cfg at least 30 days old. A sibling lockfile remains and the parent has no indexed project manifest.",
                modified,
            )
        } else {
            Context::new(
                Status::Unknown,
                "The indexed pyvenv.cfg, interpreter and package layout identify a Windows virtual environment. Project association is unconfirmed.",
                modified,
            )
        };
        Some(("Python", context))
    }
}

fn node_context(
    index: &Index,
    entry: &Entry,
    parent: Option<&Entry>,
    project: Option<&Markers>,
    markers: Option<&Markers>,
) -> Option<(&'static str, Context)> {
    let project_associated = project.is_some_and(|files| files.node_project);
    let mut installs = NODE_LAYOUTS
        .iter()
        .enumerate()
        .filter_map(|(position, layout)| {
            markers?.node_install[position].map(|marker| (position, layout, marker))
        });
    let node = |status, evidence, modified| Context {
        status,
        evidence,
        marker_modified: modified,
        rule_version: 2,
    };
    let Some((position, layout, marker)) = installs.next() else {
        return project_associated.then(|| ("Node.js", node(
            Status::ProjectAssociated,
            "An indexed JavaScript project or workspace marker shares this directory's parent.".into(),
            None,
        )));
    };
    if installs.next().is_some() {
        return Some((
            "Node.js",
            node(
                Status::Unknown,
                "Indexed install markers from multiple Node.js package managers coexist here."
                    .into(),
                None,
            ),
        ));
    }
    let date = marker_date(index, Some(marker));
    let (status, evidence) = if project_associated {
        (
            Status::ProjectAssociated,
            format!(
                "Indexed {} and a sibling JavaScript project or workspace marker.",
                layout.install_marker
            ),
        )
    } else if project.is_some_and(|files| files.node_lock[position])
        && possible(index, entry, parent, date)
    {
        (
            Status::PossibleRemnant,
            format!(
                "Indexed {} at least 30 days old and a sibling {}. The parent has no indexed JavaScript project or workspace marker.",
                layout.install_marker, layout.lockfile
            ),
        )
    } else {
        (
            Status::Unknown,
            format!(
                "Indexed {} identifies the install layout. Project association is unconfirmed.",
                layout.install_marker
            ),
        )
    };
    Some((layout.tool, node(status, evidence.into(), date)))
}

fn layout_root(index: &Index, parent: NodeId, name: &str) -> Option<NodeId> {
    let folder = index.entry(parent).ok()?;
    if folder.kind == Kind::Directory
        && folder.name.eq_ignore_ascii_case(name)
        && !folder.incomplete
    {
        folder.parent
    } else {
        None
    }
}

fn marker_date(index: &Index, marker: Option<NodeId>) -> Option<u64> {
    index.entry(marker?).ok()?.modified
}

fn possible(index: &Index, folder: &Entry, parent: Option<&Entry>, modified: Option<u64>) -> bool {
    if folder.incomplete || index.snapshot_id.is_some() {
        return false;
    }
    let Some(observation) = &index.observation else {
        return false;
    };
    if !modified.is_some_and(|date| {
        observation
            .completed_at
            .checked_sub(date)
            .is_some_and(|age| age >= OLD_INSTALL_SECONDS)
    }) {
        return false;
    }
    let Some(parent) = parent.filter(|parent| !parent.incomplete) else {
        return false;
    };
    index.path(parent.id).is_ok_and(|path| {
        let path = path_key(&path);
        index.exclusions.iter().all(|excluded| {
            let excluded = path_key(excluded);
            !excluded.starts_with(&path) && !path.starts_with(excluded)
        })
    })
}
