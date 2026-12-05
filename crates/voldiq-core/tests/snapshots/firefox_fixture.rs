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
    let roaming_root = fixture.path().join("Roaming/Mozilla/Firefox/Profiles");
    let brave_install = fixture.path().join("Programs/Brave");
    let brave_profile = fixture
        .path()
        .join("Local/BraveSoftware/Brave-Browser/User Data");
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
        (roaming_root.join("abcd.default-release/prefs.js"), 29),
        (
            roaming_root.join("abcd.default-release/cache2/site-data"),
            17,
        ),
        (fixture.path().join("Unrelated/cache2/entries/unclaimed"), 5),
        (
            fixture
                .path()
                .join("Other/Mozilla/Firefox/Profiles/abcd.default-release/prefs.js"),
            8,
        ),
        (brave_install.join("brave.exe"), 3),
        (brave_profile.join("Default/Cache/Cache_Data/data_0"), 11),
        (brave_profile.join("Profile 2/Cache/Cache_Data/data_1"), 5),
        (brave_profile.join("Profile 3/Cache"), 2),
        (brave_profile.join("Default/Preferences"), 7),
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
        registrations: vec![
            Registration {
                source: Source::Machine64,
                key: "Mozilla Firefox 144.0 (x64 en-US)".into(),
                name: "Mozilla Firefox (x64 en-US)".into(),
                publisher: Some("Mozilla".into()),
                version: Some("144.0".into()),
                install_location: Some(install),
                profiles: vec![
                    ProfileLocation {
                        path: profile_root,
                        layout: BrowserLayout::FirefoxLocal,
                    },
                    ProfileLocation {
                        path: roaming_root,
                        layout: BrowserLayout::FirefoxRoaming,
                    },
                ],
            },
            Registration {
                source: Source::CurrentUser64,
                key: "BraveSoftware Brave-Browser".into(),
                name: "Brave".into(),
                publisher: Some("Brave Software Inc".into()),
                version: None,
                install_location: Some(brave_install),
                profiles: vec![ProfileLocation {
                    path: brave_profile,
                    layout: BrowserLayout::BraveStable,
                }],
            },
        ],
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
        assert_eq!(firefox.exclusive.files, 6);
        assert_eq!(page.unattributed.files, 2);
        assert_eq!(page.unattributed.logical_bytes, "13");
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
            (Category::Data, "46".into(), 2),
            (Category::Cache, "64".into(), 1),
            (Category::Unknown, "20".into(), 2),
        ]
    );
    let mut spoofed = catalog.clone();
    spoofed.registrations[0].publisher = Some("Unrelated publisher".into());
    assert!(applications::query(&index, spoofed, &query, &cancel).is_err());
    let mut aliased = catalog.clone();
    let profiles = &mut aliased.registrations[0].profiles;
    profiles[1].path = profiles[0].path.clone();
    let ambiguous = applications::query(&index, aliased, &query, &cancel).unwrap();
    let firefox = &ambiguous.applications[0];
    assert!(!firefox.firefox_cache_settings);
    assert_eq!(firefox.exclusive.files, 4);
    assert_eq!(firefox.breakdown[1].category, Category::Unknown);
    assert_eq!(firefox.breakdown[1].exclusive.logical_bytes, "84");
    let mut preview_channel = catalog.clone();
    preview_channel.registrations[1].key = "BraveSoftware Brave-Browser-Beta".into();
    assert!(applications::query(&index, preview_channel, &query, &cancel).is_err());

    let brave_totals = |page: &applications::Page| {
        let brave = page
            .applications
            .iter()
            .find(|item| item.name == "Brave")
            .unwrap();
        assert_eq!(brave.profile_scope, None);
        assert!(!brave.firefox_cache_settings);
        brave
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
        brave_totals(&live),
        [
            (Category::Installation, "3".into(), 1),
            (Category::Data, "9".into(), 2),
            (Category::Cache, "16".into(), 2),
        ]
    );

    index.captured_applications = Some(applications::capture(&index, catalog, &cancel).unwrap());
    let mut db = snapshots::Store::open(&state.path().join("snapshots.db")).unwrap();
    let capture = db.save(&index, &cancel, &[]).unwrap();
    let saved = db.load(capture, &cancel).unwrap();
    let recorded = applications::read_desktop(&saved, &query, &cancel).unwrap();
    assert_eq!(category_totals(&recorded), category_totals(&live));
    assert_eq!(brave_totals(&recorded), brave_totals(&live));
    assert!(!recorded.applications[0].firefox_cache_settings);
}
