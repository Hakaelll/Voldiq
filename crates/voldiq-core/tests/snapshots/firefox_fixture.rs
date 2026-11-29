use std::{fs, sync::atomic::AtomicBool};
use voldiq_core::{
    ScanOptions,
    applications::{
        self, BrowserLayout, Catalog, Category, ProfileLocation, Query, Registration, Source,
    },
    scanner, snapshots,
};

pub fn account_for_default_firefox_disk_cache() {
    let fixture = tempfile::tempdir().unwrap();
    let state = tempfile::tempdir().unwrap();
    let install = fixture.path().join("Programs/Firefox");
    let profile_root = fixture.path().join("Local/Mozilla/Firefox/Profiles");
    for (path, bytes) in [
        (install.join("firefox.exe"), 9),
        (
            profile_root.join("abcd.default-release/cache2/entries/payload"),
            64,
        ),
        (
            profile_root.join("abcd.default-release/cache2-other/unknown"),
            13,
        ),
        (profile_root.join("second.profile/cache2"), 7),
        (fixture.path().join("Unrelated/cache2/entries/unclaimed"), 5),
    ] {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, vec![42; bytes]).unwrap();
    }
    let cancel = AtomicBool::new(false);
    let mut index =
        scanner::scan(fixture.path(), &ScanOptions::default(), &cancel, |_| {}).unwrap();
    let catalog = Catalog {
        started_at: 100,
        observed_at: 101,
        registrations: vec![Registration {
            source: Source::Machine64,
            key: "Mozilla Firefox 144.0 (x64 en-US)".into(),
            name: "Mozilla Firefox (x64 en-US)".into(),
            publisher: Some("Mozilla".into()),
            version: Some("144.0".into()),
            install_location: Some(install),
            profile: Some(ProfileLocation {
                path: profile_root,
                layout: BrowserLayout::FirefoxLocal,
            }),
        }],
        coverage: vec![],
    };
    let query = Query::default();
    let live = applications::query(&index, catalog.clone(), &query, &cancel).unwrap();
    assert!(live.applications[0].firefox_cache_settings);
    let installation_only = applications::query(
        &index,
        catalog.clone(),
        &Query {
            filters: voldiq_core::index::Query {
                text: "firefox.exe".into(),
                ..Default::default()
            },
            ..Default::default()
        },
        &cancel,
    )
    .unwrap();
    assert!(!installation_only.applications[0].firefox_cache_settings);
    let category_totals = |page: &applications::Page| {
        let firefox = &page.applications[0];
        assert_eq!(firefox.profile_scope, None);
        assert_eq!(firefox.exclusive.files, 4);
        assert_eq!(page.unattributed.files, 1);
        firefox
            .breakdown
            .iter()
            .map(|row| {
                (
                    row.category,
                    row.exclusive.logical_bytes.clone(),
                    row.exclusive.files,
                )
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(
        category_totals(&live),
        [
            (Category::Installation, "9".into(), 1),
            (Category::Cache, "64".into(), 1),
            (Category::Unknown, "20".into(), 2),
        ]
    );
    let mut spoofed = catalog.clone();
    spoofed.registrations[0].publisher = Some("Unrelated publisher".into());
    assert!(applications::query(&index, spoofed, &query, &cancel).is_err());

    index.captured_applications = Some(applications::capture(&index, catalog, &cancel).unwrap());
    let mut db = snapshots::Store::open(&state.path().join("snapshots.db")).unwrap();
    let capture = db.save(&index, &cancel, &[]).unwrap();
    let saved = db.load(capture, &cancel).unwrap();
    let recorded = applications::read_desktop(&saved, &query, &cancel).unwrap();
    assert_eq!(category_totals(&recorded), category_totals(&live));
    assert!(!recorded.applications[0].firefox_cache_settings);
}
