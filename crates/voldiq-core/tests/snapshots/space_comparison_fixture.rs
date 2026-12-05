use voldiq_core::{
    index::Observation as IndexObservation,
    space::{
        Accounting, Allocation, AllocationUnits, Bytes, ComparisonBasis, ComparisonScope,
        ComparisonTime, Coverage, Indexed, Measurement, Observation, Report, Residual,
        ResidualReason, VolumeContext, VolumeIdentity,
    },
};

pub fn preserve_space_comparison_scope_and_dates() {
    let mut index = Indexed {
        root: "C:/fixture".into(),
        snapshot: None,
        observation: Some(IndexObservation {
            completed_at: 100,
            complete: true,
            engine_version: "fixture".into(),
            accounting_version: 1,
        }),
        coverage: Coverage::Complete,
        accounting: Accounting::Known,
        exclusions: 0,
        starts_at_volume_root: false,
        volume_serial: Some("volume".into()),
        logical_paths: Bytes(75),
        recorded_allocation: Bytes(80),
        allocation: Allocation::Measured {
            known: Bytes(80),
            complete: true,
            known_file_records: 1,
            unknown_file_records: 0,
        },
        below_logical: None,
        file_paths: 1,
        errors: 0,
        hardlink_paths: 0,
        cloud_file_paths: 0,
        cloud_logical_paths: Bytes(0),
        recall_required_file_paths: 0,
        opaque_reparse_records: 0,
    };
    let mut volume = Measurement::from_units(
        VolumeIdentity {
            guid_root: "fixture".into(),
            serial: "volume".into(),
        },
        Some(120),
        1,
        AllocationUnits {
            total: 200,
            used: 160,
            free: 40,
            caller_available: 30,
            caller_total: 190,
            reserved: 0,
            storage_reserve: 0,
            pool_unavailable: 0,
        },
    )
    .unwrap();
    let current = |measurement: &Measurement| VolumeContext::Observed {
        observation: Observation::Measured {
            measurement: measurement.clone(),
        },
    };
    let complete_comparison = |input: &Indexed, measurement: &Measurement, scope, time| {
        let report = Report::compare(input.clone(), current(measurement));
        assert!(
            serde_json::to_value(&report)
                .unwrap()
                .get("recycle_bin")
                .is_none()
        );
        assert!(matches!(
            report.residual,
            Residual::Compared { ref bytes, against_complete_scope: true, basis } if
                bytes == "80" && basis == ComparisonBasis { scope, time }
        ));
    };
    complete_comparison(
        &index,
        &volume,
        ComparisonScope::FolderIndex,
        ComparisonTime::BothDated,
    );
    index.starts_at_volume_root = true;
    complete_comparison(
        &index,
        &volume,
        ComparisonScope::FullVolumeIndex,
        ComparisonTime::BothDated,
    );
    index.exclusions = 1;
    index.snapshot = Some(4);
    complete_comparison(
        &index,
        &volume,
        ComparisonScope::PartialVolumeIndex,
        ComparisonTime::BothDated,
    );
    volume.observed_at = None;
    complete_comparison(
        &index,
        &volume,
        ComparisonScope::PartialVolumeIndex,
        ComparisonTime::VolumeDateUnavailable,
    );
    index.observation = None;
    complete_comparison(
        &index,
        &volume,
        ComparisonScope::PartialVolumeIndex,
        ComparisonTime::DatesUnavailable,
    );
    volume.observed_at = Some(120);
    complete_comparison(
        &index,
        &volume,
        ComparisonScope::PartialVolumeIndex,
        ComparisonTime::IndexDateUnavailable,
    );
    volume.volume.serial = "another-volume".into();
    assert!(matches!(
        Report::compare(index, current(&volume)).residual,
        Residual::Unavailable {
            reason: ResidualReason::VolumeMismatch
        }
    ));
}

#[cfg(windows)]
pub(super) fn observe_owned_sparse_file() {
    use std::{fs, os::windows::io::AsRawHandle, ptr::null_mut, sync::atomic::AtomicBool};
    use voldiq_core::{
        inspection::{Inspection, Request, inspect},
        snapshots::Store,
    };
    use windows_sys::Win32::System::{IO::DeviceIoControl, Ioctl::FSCTL_SET_SPARSE};

    let fixture = tempfile::tempdir().unwrap();
    let folder = fixture.path().join("files");
    fs::create_dir(&folder).unwrap();
    let path = folder.join("sparse.bin");
    let file = fs::File::create(&path).unwrap();
    let mut returned = 0;
    // The control is issued only on the newly created fixture file.
    assert_ne!(
        unsafe {
            DeviceIoControl(
                file.as_raw_handle(),
                FSCTL_SET_SPARSE,
                std::ptr::null(),
                0,
                null_mut(),
                0,
                &mut returned,
                null_mut(),
            )
        },
        0,
        "{}",
        std::io::Error::last_os_error()
    );
    let logical = 4 * 1024 * 1024;
    file.set_len(logical).unwrap();
    drop(file);

    let cancel = AtomicBool::new(false);
    let index = super::capture(&folder);
    let file = index
        .entries
        .iter()
        .find(|entry| entry.name == "sparse.bin")
        .unwrap();
    assert!(
        matches!(inspect(&index, file.id, Request::StorageAttributes, &cancel).unwrap(),
        Some(Inspection::StorageAttributes { sparse: true, observed_at, .. }) if observed_at > 0)
    );
    let expected = logical - voldiq_core::windows::identity(&path).unwrap().allocated;
    assert!(expected > 0);
    let assert_gap = |index| {
        let report = voldiq_core::space::summarize(index, &cancel)
            .unwrap()
            .unwrap();
        let sample = report.below_logical.unwrap();
        assert_eq!(
            (sample.compared_files, sample.files, sample.bytes.0),
            (1, 1, expected)
        );
    };
    assert_gap(&index);
    let mut store = Store::open(&fixture.path().join("storage.sqlite")).unwrap();
    let snapshot = store.save(&index, &cancel, &[]).unwrap();
    let reopened = store.load(snapshot, &cancel).unwrap();
    assert_gap(&reopened);
    assert!(inspect(&reopened, file.id, Request::StorageAttributes, &cancel).is_err());
}
