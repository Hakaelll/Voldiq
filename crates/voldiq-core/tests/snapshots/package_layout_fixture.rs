use std::{
    fs,
    path::Path,
    sync::atomic::AtomicBool,
    time::{Duration, UNIX_EPOCH},
};
use voldiq_core::{
    ScanOptions,
    developer::{CacheLocation, Category, PackageStatus, Query, query_with_protections},
    metadata, scanner, snapshots,
};

pub fn classify_install_markers_with_scoped_package_evidence() {
    let fixture = tempfile::tempdir().unwrap();
    let state = tempfile::tempdir().unwrap();
    let dated = voldiq_core::cleanup::rules::now().unwrap() - 31 * 86_400;
    let write = |relative: &str| {
        let path = fixture.path().join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, b"fixture").unwrap();
        fs::OpenOptions::new()
            .write(true)
            .open(path)
            .unwrap()
            .set_times(fs::FileTimes::new().set_modified(UNIX_EPOCH + Duration::from_secs(dated)))
            .unwrap();
    };
    for relative in [
        "npm/node_modules/.package-lock.json",
        "npm/package.json",
        "pnpm/node_modules/.modules.yaml",
        "pnpm/pnpm-workspace.yaml",
        "yarn/node_modules/.yarn-state.yml",
        "yarn/yarn.lock",
        "different-lock/node_modules/.modules.yaml",
        "different-lock/yarn.lock",
        "conflict/node_modules/.package-lock.json",
        "conflict/node_modules/.yarn-state.yml",
        "conflict/package.json",
        "name-only/node_modules/file",
        "cargo/registry/src/tool-a/lib.rs",
        "cargo/registry/cache/tool-a.crate",
        "cargo/registry/index/db",
        "cargo/registry/local-notes.txt",
        "cargo/git/checkouts/tool-b/src.rs",
        "cargo/git/db/HEAD",
        "store/v11/links/pkg",
        "unrelated/registry/src/file",
    ] {
        write(relative);
    }
    let index = scanner::scan(
        fixture.path(),
        &ScanOptions::default(),
        &AtomicBool::new(false),
        |_| {},
    )
    .unwrap();
    let mut store = metadata::Store::open(state.path()).unwrap();
    let protections = store.protections().unwrap();
    let query = Query {
        category: Some(Category::Dependencies),
        ..Query::default()
    };
    let page = query_with_protections(&index, &query, &[], Some(&protections)).unwrap();
    assert_eq!(page.total, 5);
    for (path, tool, expected) in [
        ("npm", "npm", PackageStatus::ProjectAssociated),
        ("pnpm", "pnpm", PackageStatus::ProjectAssociated),
        ("yarn", "Yarn", PackageStatus::PossibleRemnant),
        ("different-lock", "pnpm", PackageStatus::Unknown),
        ("conflict", "Node.js", PackageStatus::Unknown),
    ] {
        let relative = Path::new(path).join("node_modules");
        let item = page
            .items
            .iter()
            .find(|item| Path::new(&item.path).ends_with(&relative))
            .unwrap();
        let context = item.package_context.as_ref().unwrap();
        assert_eq!(
            (item.tool, context.status, context.rule_version),
            (tool, expected, 2)
        );
        if path == "pnpm" {
            let scoped = query_with_protections(
                &index,
                &Query {
                    scope: item.id,
                    ..Query::default()
                },
                &[],
                Some(&protections),
            )
            .unwrap();
            assert_eq!(scoped.total, 1);
            assert_eq!(
                scoped.items[0].package_context.as_ref().unwrap().status,
                PackageStatus::Unknown
            );
        }
    }
    store.protect_folder(&fixture.path().join("yarn")).unwrap();
    let protected = store.protections().unwrap();
    let page = query_with_protections(&index, &query, &[], Some(&protected)).unwrap();
    let yarn = page.items.iter().find(|item| item.tool == "Yarn").unwrap();
    assert_eq!(
        yarn.package_context.as_ref().unwrap().status,
        PackageStatus::Protected
    );

    let configured = [
        ("cargo/registry", "Cargo", Category::Cache),
        ("cargo/git", "Cargo", Category::Cache),
        ("cargo/registry/src", "Cargo", Category::Dependencies),
        ("cargo/git/checkouts", "Cargo", Category::Dependencies),
        ("cargo/registry/cache", "Cargo", Category::Cache),
        ("cargo/registry/index", "Cargo", Category::Cache),
        ("cargo/git/db", "Cargo", Category::Cache),
        ("store/v11/links", "pnpm", Category::Dependencies),
    ]
    .map(|(relative, tool, category)| CacheLocation {
        path: fixture.path().join(relative).canonicalize().unwrap(),
        tool,
        category,
    });
    let cancel = AtomicBool::new(false);
    let mut history = snapshots::Store::open(&state.path().join("history.sqlite")).unwrap();
    let legacy = history.save(&index, &cancel, &configured[..2]).unwrap();
    let saved = history.save(&index, &cancel, &configured).unwrap();
    let snapshot = history.load(saved, &cancel).unwrap();
    let legacy = history.load(legacy, &cancel).unwrap();
    let whole = Query::default();
    for (analysis, caches) in [(&index, configured.as_slice()), (&snapshot, &[][..])] {
        let page = query_with_protections(analysis, &whole, caches, None).unwrap();
        let shared: Vec<_> = page
            .items
            .iter()
            .filter(|item| {
                item.package_context
                    .as_ref()
                    .is_some_and(|context| context.status == PackageStatus::SharedStore)
            })
            .collect();
        assert_eq!(shared.len(), 3);
        for (relative, tool) in [
            ("cargo/registry/src", "Cargo"),
            ("cargo/git/checkouts", "Cargo"),
            ("store/v11/links", "pnpm"),
        ] {
            let item = shared
                .iter()
                .find(|item| Path::new(&item.path).ends_with(relative))
                .unwrap();
            assert_eq!(
                (item.tool, item.category, item.logical),
                (tool, Category::Dependencies, 7)
            );
        }
        let cargo_caches: Vec<_> = page
            .items
            .iter()
            .filter(|item| item.tool == "Cargo" && item.category == Category::Cache)
            .collect();
        assert_eq!(cargo_caches.len(), 3);
        assert!(cargo_caches.iter().all(|item| item.logical == 7));
        let archive = cargo_caches
            .iter()
            .find(|item| Path::new(&item.path).ends_with("cargo/registry/cache"))
            .unwrap();
        let scoped = query_with_protections(
            analysis,
            &Query {
                scope: archive.id,
                ..Query::default()
            },
            caches,
            None,
        )
        .unwrap();
        assert_eq!(scoped.total, 1);
        assert_eq!(scoped.items[0].category, Category::Cache);
    }
    let legacy = query_with_protections(&legacy, &whole, &configured, None).unwrap();
    let legacy_cargo: Vec<_> = legacy
        .items
        .iter()
        .filter(|item| item.tool == "Cargo")
        .collect();
    assert_eq!(legacy_cargo.len(), 2);
    assert!(
        legacy_cargo
            .iter()
            .all(|item| item.category == Category::Cache && item.package_context.is_none())
    );
}
