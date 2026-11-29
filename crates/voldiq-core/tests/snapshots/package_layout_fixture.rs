use std::{
    fs,
    path::Path,
    sync::atomic::AtomicBool,
    time::{Duration, UNIX_EPOCH},
};
use voldiq_core::{
    ScanOptions,
    developer::{Category, PackageStatus, Query, query_with_protections},
    metadata, scanner,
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
}
