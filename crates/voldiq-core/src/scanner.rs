mod control;
mod directory;
mod folder;
mod pin;
pub use control::{ScanControl, ScanControlState};
pub use folder::ScanFolder;
mod profile;
use crate::{
    Entry, Error, Issue, Kind, NodeId, Progress, Result, ScanOptions, ScanPhase, index::Index,
    windows,
};
pub use profile::{ScanProfile, ScanResources};
use std::{
    path::Path,
    sync::{
        Arc, RwLock,
        atomic::{AtomicBool, Ordering},
    },
    time::{Instant, UNIX_EPOCH},
};

pub type SharedIndex = Arc<RwLock<Index>>;
pub(crate) const DEFAULT_ENTRY_LIMIT: usize = 5_000_000;

#[derive(Clone, Copy)]
pub enum ScanBaseline<'a> {
    None,
    Live(&'a SharedIndex),
    Saved(&'a Index),
}

#[cfg(windows)]
pub(crate) fn scan_checkpoint(control: Option<&ScanControl>, cancel: &AtomicBool) -> Result<bool> {
    match control {
        Some(control) => control.checkpoint(cancel),
        None => Ok(!cancel.load(Ordering::Relaxed)),
    }
}

pub fn refresh_or_scan(
    root: &Path,
    options: &ScanOptions,
    cancel: &AtomicBool,
    progress: impl FnMut(Progress),
    publish: impl FnOnce(SharedIndex),
    previous: Option<&SharedIndex>,
) -> Result<SharedIndex> {
    scan_with_baseline(
        root,
        options,
        cancel,
        progress,
        publish,
        previous.map_or(ScanBaseline::None, ScanBaseline::Live),
    )?
    .ok_or_else(|| Error::Invalid("Scan was cancelled before publishing an index.".into()))
}

pub fn scan_with_baseline(
    root: &Path,
    options: &ScanOptions,
    cancel: &AtomicBool,
    mut progress: impl FnMut(Progress),
    publish: impl FnOnce(SharedIndex),
    baseline: ScanBaseline<'_>,
) -> Result<Option<SharedIndex>> {
    let _control_run = options
        .control
        .as_deref()
        .map(ScanControl::begin)
        .transpose()?;
    #[cfg(windows)]
    if options.mode == crate::ScanMode::Auto && !matches!(baseline, ScanBaseline::None) {
        let live = match baseline {
            ScanBaseline::Live(previous) => {
                Some(previous.read().map_err(|e| Error::Invalid(e.to_string()))?)
            }
            _ => None,
        };
        let index = match baseline {
            ScanBaseline::Saved(index) => index,
            _ => live
                .as_deref()
                .ok_or_else(|| Error::Invalid("Missing live scan baseline.".into()))?,
        };
        let previous_visible = live.is_some();
        let mut exclusions: Vec<_> = options
            .exclusions
            .iter()
            .map(std::fs::canonicalize)
            .collect::<std::io::Result<_>>()?;
        exclusions.sort();
        exclusions.dedup();
        if index.ntfs_checkpoint.is_some()
            && index.root == std::fs::canonicalize(root)?
            && index.exclusions == exclusions
            && options.expected_root.is_none_or(|expected| {
                index.root_identity == Some(expected)
                    && windows::identity(root).is_ok_and(|identity| identity.key == expected)
            })
        {
            let start = Instant::now();
            progress(Progress {
                previous: previous_visible,
                phase: ScanPhase::Scanning,
                entries: 0,
                files: 0,
                logical: 0,
                errors: 0,
                elapsed_ms: 0,
                method: "USN Journal".into(),
            });
            let limit = options
                .max_entries
                .unwrap_or(DEFAULT_ENTRY_LIMIT)
                .clamp(1, u32::MAX as usize);
            if let Ok(mut updated) = crate::ntfs::refresh_controlled(
                index,
                limit,
                cancel,
                options.profile,
                options.control.as_deref(),
            ) {
                updated.record_observation(cancel.load(Ordering::Relaxed));
                let update = Progress {
                    previous: false,
                    phase: ScanPhase::Complete,
                    entries: updated.entries.len(),
                    files: updated.entries[0].files,
                    logical: updated.entries[0].logical,
                    errors: updated.error_count,
                    elapsed_ms: start.elapsed().as_millis() as u64,
                    method: "USN Journal".into(),
                };
                drop(live);
                let shared = Arc::new(RwLock::new(updated));
                if previous_visible {
                    publish(shared.clone());
                }
                progress(update);
                return Ok(Some(shared));
            }
            if cancel.load(Ordering::Relaxed) {
                let update = Progress {
                    previous: previous_visible,
                    phase: ScanPhase::Cancelled,
                    entries: if previous_visible {
                        index.entries.len()
                    } else {
                        0
                    },
                    files: if previous_visible {
                        index.entries[0].files
                    } else {
                        0
                    },
                    logical: if previous_visible {
                        index.entries[0].logical
                    } else {
                        0
                    },
                    errors: if previous_visible {
                        index.error_count
                    } else {
                        0
                    },
                    elapsed_ms: start.elapsed().as_millis() as u64,
                    method: "USN Journal".into(),
                };
                drop(live);
                progress(update);
                return Ok(match baseline {
                    ScanBaseline::Live(previous) => Some(previous.clone()),
                    _ => None,
                });
            }
        }
    }
    #[cfg(not(windows))]
    let _ = baseline;
    scan_live_inner(root, options, cancel, progress, publish).map(Some)
}

pub fn scan(
    root: &Path,
    options: &ScanOptions,
    cancel: &AtomicBool,
    progress: impl FnMut(Progress),
) -> Result<Index> {
    let index = scan_live(root, options, cancel, progress, |_| {})?;
    Arc::try_unwrap(index)
        .map_err(|_| Error::Invalid("Scan index is still in use.".into()))?
        .into_inner()
        .map_err(|e| Error::Invalid(e.to_string()))
}

pub fn scan_live(
    root: &Path,
    options: &ScanOptions,
    cancel: &AtomicBool,
    progress: impl FnMut(Progress),
    publish: impl FnOnce(SharedIndex),
) -> Result<SharedIndex> {
    let _control_run = options
        .control
        .as_deref()
        .map(ScanControl::begin)
        .transpose()?;
    scan_live_inner(root, options, cancel, progress, publish)
}

fn scan_live_inner(
    root: &Path,
    options: &ScanOptions,
    cancel: &AtomicBool,
    mut progress: impl FnMut(Progress),
    publish: impl FnOnce(SharedIndex),
) -> Result<SharedIndex> {
    if windows::is_reparse(&std::fs::symlink_metadata(root)?) {
        return Err(Error::Invalid(
            "Choose a directory that is not a reparse point.".into(),
        ));
    }
    let root = std::fs::canonicalize(root)?;
    let metadata = std::fs::symlink_metadata(&root)?;
    if !metadata.is_dir() || windows::is_reparse(&metadata) {
        return Err(Error::Invalid(
            "Choose a directory that is not a reparse point.".into(),
        ));
    }
    let mut exclusions: Vec<_> = options
        .exclusions
        .iter()
        .map(std::fs::canonicalize)
        .collect::<std::io::Result<_>>()?;
    exclusions.sort();
    exclusions.dedup();
    let root_identity = windows::identity(&root).ok();
    if options.expected_root.is_some_and(|expected| {
        root_identity
            .as_ref()
            .is_none_or(|identity| identity.key != expected)
    }) {
        return Err(Error::Invalid("The approved scan root changed.".into()));
    }
    let shared = Arc::new(RwLock::new(Index {
        root: root.clone(),
        entries: vec![Entry {
            cloud: root_identity
                .as_ref()
                .map_or(crate::cloud::CloudState::Unknown, |identity| identity.cloud),
            file_state: root_identity.as_ref().map(|identity| crate::FileState {
                identity: identity.key,
                change_time: identity.change_time,
            }),
            id: NodeId(0),
            parent: None,
            name: root
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| root.to_string_lossy().into_owned()),
            kind: Kind::Directory,
            logical: 0,
            allocated: 0,
            allocation_known: true,
            modified: modified(&metadata),
            files: 0,
            incomplete: false,
            hard_link: false,
        }],
        issues: Vec::new(),
        error_count: 0,
        native_names: Default::default(),
        root_identity: root_identity.map(|identity| identity.key),
        exclusions: exclusions.clone(),
        snapshot_id: None,
        snapshot_allocation: None,
        captured_caches: Vec::new(),
        captured_applications: None,
        captured_libraries: None,
        observation: None,
        ntfs_checkpoint: None,
    }));
    publish(shared.clone());
    let start = Instant::now();
    let limit = options
        .max_entries
        .unwrap_or(DEFAULT_ENTRY_LIMIT)
        .clamp(1, u32::MAX as usize);
    #[cfg(windows)]
    if options.mode == crate::ScanMode::Auto
        && crate::ntfs::try_scan(&shared, limit, cancel, &mut progress, start, options)?
    {
        shared
            .write()
            .map_err(|e| Error::Invalid(e.to_string()))?
            .record_observation(cancel.load(Ordering::Relaxed));
        return Ok(shared);
    }
    directory::enumerate(
        &shared,
        &exclusions,
        limit,
        options,
        cancel,
        &mut progress,
        start,
    )?;
    shared
        .write()
        .map_err(|e| Error::Invalid(e.to_string()))?
        .record_observation(cancel.load(Ordering::Relaxed));
    Ok(shared)
}
pub(crate) fn modified(metadata: &std::fs::Metadata) -> Option<u64> {
    metadata
        .modified()
        .ok()?
        .duration_since(UNIX_EPOCH)
        .ok()
        .map(|duration| duration.as_secs())
}

pub(crate) fn issue(index: &mut Index, parent: NodeId, path: &Path, message: String) {
    index.error_count += 1;
    let mut next = Some(parent);
    while let Some(id) = next {
        let entry = &mut index.entries[id.0 as usize];
        entry.incomplete = true;
        next = entry.parent;
    }
    if index.issues.len() < 1000 {
        index.issues.push(Issue {
            path: path.to_string_lossy().into_owned(),
            message,
        });
    }
}
