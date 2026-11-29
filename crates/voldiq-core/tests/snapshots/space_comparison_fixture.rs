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
