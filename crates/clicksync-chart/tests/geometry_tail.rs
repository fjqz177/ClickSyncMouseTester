//! An append that continues the active tail must write only the new sample.
mod common;

use clicksync_chart::{Axis, ChartEngine, DatasetId, FixedPrefix, Metric, TimeBasis};
use std::sync::Arc;

#[test]
fn appending_one_sample_writes_only_that_sample_and_keeps_sealed_blocks_shared() {
    let mut session = common::session(64, "active-tail");
    session.begin_collecting(1_000, true, false).unwrap();
    for index in 0..8_201 {
        session
            .append(common::record(index, 1_000 + index as u64 * 1_000))
            .unwrap();
    }
    let snapshot = session.snapshot().unwrap();
    let mut engine = ChartEngine::new(
        common::parameters(Metric::Count(Axis::X), TimeBasis::RawCapture),
        8192,
    )
    .unwrap();
    engine
        .advance(
            FixedPrefix::new(DatasetId(1), &snapshot)
                .with_end(8_192)
                .unwrap(),
        )
        .unwrap();
    // The next partial prefix grows the engine's sample caches; the measured
    // append below must not pay for that growth again.
    engine
        .advance(
            FixedPrefix::new(DatasetId(1), &snapshot)
                .with_end(8_200)
                .unwrap(),
        )
        .unwrap();
    // A full block seals at capacity; the remaining eight samples stay active.
    let sealed = engine.geometry().sealed_blocks().to_vec();
    assert_eq!(sealed.len(), 1);
    let tail = engine.geometry().blocks().last().unwrap();
    assert_eq!(tail.source_range, 8192..8200);
    let samples_pointer = tail.samples.as_ptr();
    let points_pointer = tail.relative_points.as_ptr();
    let points = tail.relative_points.clone();
    let tail_len = tail.samples.len();

    let mut delta = None;
    let allocations = allocation_counter::measure(|| {
        delta = Some(
            engine
                .advance(
                    FixedPrefix::new(DatasetId(1), &snapshot)
                        .with_end(8_201)
                        .unwrap(),
                )
                .unwrap(),
        );
    });
    let delta = delta.unwrap();
    assert_eq!(delta.work.new_record_reads, 1);
    assert_eq!(delta.work.geometry_samples_written, 1, "{:?}", delta.work);
    assert_eq!(delta.changed_blocks, 1..2);
    assert_eq!(engine.geometry().blocks().len(), 2);
    assert_eq!(
        engine.geometry().sealed_blocks().len(),
        sealed.len(),
        "appending must not seal the active tail"
    );
    assert!(Arc::ptr_eq(
        &sealed[0],
        &engine.geometry().sealed_blocks()[0]
    ));
    let after = engine.geometry().blocks().last().unwrap();
    assert_eq!(after.samples.len(), tail_len + 1);
    assert_eq!(after.source_range, 8192..8201);
    // The tail grows in place: its prefix was neither rebuilt nor reallocated.
    assert_eq!(after.samples.as_ptr(), samples_pointer);
    assert_eq!(after.relative_points.as_ptr(), points_pointer);
    assert_eq!(&after.relative_points[..tail_len], &points[..]);
    assert!(
        allocations.bytes_total <= 4096,
        "append allocated {} bytes",
        allocations.bytes_total
    );
    assert!(
        allocations.count_total <= 8,
        "append made {} allocations",
        allocations.count_total
    );
}
