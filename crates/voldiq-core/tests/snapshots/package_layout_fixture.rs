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

    #[cfg(windows)]
    verify_go_storage(fixture.path(), state.path());
}

#[cfg(windows)]
fn verify_go_storage(root: &Path, state: &Path) {
    use voldiq_core::developer::go_cache_locations;

    for (relative, bytes) in [
        ("go/pkg/mod/example.org/mod@v1.0.0/source.go", 11),
        ("local/go-build/binary", 23),
        ("first/pkg/mod/module.go", 13),
        ("second/pkg/mod/module.go", 17),
        ("configured/modules/library.go", 19),
        ("unrelated/go/pkg/mod/module.go", 29),
    ] {
        let path = root.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, vec![0; bytes]).unwrap();
    }
    let local = root.join("local");
    let roaming = state.join("roaming");
    let defaults = || go_cache_locations(Some(root), Some(&local), Some(&roaming), |_| None);
    let locations = defaults();
    assert_eq!(locations.len(), 2);
    assert!(locations[0].path.ends_with("go/pkg/mod"));
    assert!(locations[1].path.ends_with("local/go-build"));
    let index = scanner::scan(
        root,
        &ScanOptions::default(),
        &AtomicBool::new(false),
        |_| {},
    )
    .unwrap();
    let cancel = AtomicBool::new(false);
    let mut history = snapshots::Store::open(&state.join("go-history.sqlite")).unwrap();
    let saved = history.save(&index, &cancel, &locations).unwrap();
    let reopened = history.load(saved, &cancel).unwrap();
    for (analysis, caches) in [(&index, locations.as_slice()), (&reopened, &[][..])] {
        let page = query_with_protections(analysis, &Query::default(), caches, None).unwrap();
        let mut go = page.items.iter().filter(|item| item.tool == "Go");
        let cache = go.next().unwrap();
        let modules = go.next().unwrap();
        assert!(go.next().is_none());
        assert_eq!((cache.category, cache.logical), (Category::Cache, 23));
        assert_eq!(
            (modules.category, modules.logical),
            (Category::Dependencies, 11)
        );
        assert_eq!(
            modules.package_context.as_ref().unwrap().status,
            PackageStatus::SharedStore
        );
    }
    let go_env = roaming.join("go/env");
    fs::create_dir_all(go_env.parent().unwrap()).unwrap();
    fs::write(
        &go_env,
        format!(
            "GOPATH={};{}\nGOCACHE=off\n",
            root.join("first").display(),
            root.join("second").display()
        ),
    )
    .unwrap();
    let persisted = defaults();
    assert_eq!(persisted.len(), 1);
    assert!(persisted[0].path.ends_with("first/pkg/mod"));
    let overridden =
        go_cache_locations(Some(root), Some(&local), Some(&roaming), |key| match key {
            "GOENV" => Some(go_env.clone().into_os_string()),
            "GOMODCACHE" => Some(root.join("configured/modules").into_os_string()),
            _ => None,
        });
    assert_eq!(overridden.len(), 1);
    assert!(overridden[0].path.ends_with("configured/modules"));

    fs::write(&go_env, vec![b'x'; 65_537]).unwrap();
    assert!(defaults().is_empty());
    assert_eq!(
        go_cache_locations(Some(root), Some(&local), Some(&roaming), |key| {
            (key == "GOENV").then(|| "off".into())
        })
        .len(),
        2
    );
    assert!(
        go_cache_locations(Some(root), Some(&local), Some(&roaming), |key| match key {
            "GOENV" => Some("off".into()),
            "GOCACHE" => Some(root.join("go").into_os_string()),
            _ => None,
        })
        .is_empty()
    );
}
