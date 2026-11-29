use std::{fs, sync::atomic::AtomicBool};
use voldiq_core::{
    ScanMode, ScanOptions,
    index::Index,
    libraries::{self, Query, media},
    scanner,
    snapshots::Store,
};

const DARKTABLE: &[u8] = br#"<x:xmpmeta xmlns:x="adobe:ns:meta/" xmlns:r="http://www.w3.org/1999/02/22-rdf-syntax-ns#" xmlns:dt="http://darktable.sf.net/"><r:RDF><r:Description dt:xmp_version="5"/></r:RDF></x:xmpmeta>"#;

pub(super) fn verify() {
    let fixture = tempfile::tempdir().unwrap();
    let database = tempfile::tempdir().unwrap();
    let album = fixture.path().join("Album");
    let outside = fixture.path().join("Outside");
    fs::create_dir(&album).unwrap();
    fs::create_dir(&outside).unwrap();
    for (name, bytes) in [
        ("Panorama.DNG", 35),
        ("Portrait.jpg", 12),
        ("Conflicting.dng", 21),
        ("Conflicting_01.dng", 23),
        ("Foreign.dng", 17),
    ] {
        fs::write(album.join(name), vec![42; bytes]).unwrap();
    }
    for name in [
        "Panorama.DNG.xmp",
        "Panorama_01.DNG.XMP",
        "Portrait.jpg.xmp",
        "Conflicting_01.dng.xmp",
    ] {
        fs::write(album.join(name), DARKTABLE).unwrap();
    }
    fs::write(album.join("Foreign.dng.xmp"), br#"<r:Description xmlns:r="http://www.w3.org/1999/02/22-rdf-syntax-ns#" xmlns:dt="https://example.invalid/" dt:xmp_version="5"/>"#).unwrap();
    fs::write(outside.join("Outside.dng"), [0; 51]).unwrap();
    fs::write(outside.join("Outside.dng.xmp"), DARKTABLE).unwrap();

    let cancel = AtomicBool::new(false);
    let index = scanner::scan(
        fixture.path(),
        &ScanOptions {
            mode: ScanMode::Directory,
            ..Default::default()
        },
        &cancel,
        |_| {},
    )
    .unwrap();
    let scope = index
        .entries
        .iter()
        .find(|entry| entry.name == "Album")
        .unwrap()
        .id;
    let query = Query {
        scope,
        offset: 0,
        limit: 10,
        manual: vec![],
    };
    let read = |index: &Index, query: &Query, profiles: usize, source: &str, omitted| {
        let media::Report::Available {
            items,
            total,
            omitted_signatures,
            ..
        } = media::query(index, query, &cancel).unwrap().unwrap()
        else {
            panic!("Expected an available media report")
        };
        assert_eq!(total, 1);
        assert_eq!(omitted_signatures, omitted);
        assert_eq!(items[0].name, "Album");
        assert_eq!(items[0].provider, media::Provider::Darktable);
        assert_eq!(
            items[0]
                .sizes
                .iter()
                .map(|size| (size.category, size.logical_bytes.as_str()))
                .collect::<Vec<_>>(),
            [
                (media::Category::SourceImages, source),
                (
                    media::Category::EditProfiles,
                    (DARKTABLE.len() * profiles).to_string().as_str()
                )
            ]
        );
    };
    read(&index, &query, 3, "47", 2);
    let denied = index
        .entries
        .iter()
        .find(|entry| entry.name == "Portrait.jpg.xmp")
        .unwrap()
        .id;
    let evidence = libraries::capture(&index, &cancel, |id| id != denied)
        .unwrap()
        .unwrap();
    let mut store = Store::open(&database.path().join("snapshots.db")).unwrap();
    let saved = store
        .save_with_libraries(&index, &cancel, &[], Some(&evidence))
        .unwrap();
    fs::remove_file(album.join("Panorama.DNG.xmp")).unwrap();
    let reopened = store.load(saved, &cancel).unwrap();
    let recorded_scope = reopened
        .entries
        .iter()
        .find(|entry| entry.name == "Album")
        .unwrap()
        .id;
    read(
        &reopened,
        &Query {
            scope: recorded_scope,
            ..query
        },
        2,
        "35",
        3,
    );
}
