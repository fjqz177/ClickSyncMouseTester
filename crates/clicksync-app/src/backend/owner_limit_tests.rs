//! Owner-level recording-limit tests.

use super::*;

fn start_ack(generation: u64) -> CaptureAck {
    CaptureAck {
        command: CommandTag::Start,
        generation,
        cutoff: 0,
        queued: 0,
        ticks: 1_000_000,
        timestamp_frequency: 10_000_000,
        complete: true,
        overflow: 0,
        queue_high_watermark: 0,
        devices: vec![DeviceDescriptor {
            key: 1,
            ..Default::default()
        }],
        error: None,
    }
}

fn prepare(
    owner: &mut SessionOwner,
    limits: RecordingLimits,
    state: &Arc<Mutex<AppStatus>>,
    snapshot: &Arc<Mutex<Option<Arc<SessionSnapshot>>>>,
) {
    let (reply, receiver) = mpsc::sync_channel(1);
    owner
        .handle(
            IngestMessage::Prepare { limits, reply },
            state,
            snapshot,
            &AtomicU64::new(0),
        )
        .unwrap();
    drop(receiver);
}

fn start_session(
    owner: &mut SessionOwner,
    limits: RecordingLimits,
    generation: u64,
    state: &Arc<Mutex<AppStatus>>,
    snapshot: &Arc<Mutex<Option<Arc<SessionSnapshot>>>>,
) {
    prepare(owner, limits, state, snapshot);
    owner
        .handle_ack(start_ack(generation), state, snapshot)
        .unwrap();
}

#[test]
fn start_requires_prepare_and_maps_the_profile_into_the_session_config() {
    let mut owner = test_owner();
    let state = Arc::new(Mutex::new(AppStatus {
        selected_device_keys: vec![1],
        ..Default::default()
    }));
    let snapshot = Arc::new(Mutex::new(None));
    let error = owner
        .handle_ack(start_ack(1), &state, &snapshot)
        .unwrap_err();
    assert!(error.contains("prepared"), "{error}");

    let limits = RecordingLimits {
        max_total_events: 8,
        max_events_per_device: 12,
        warning_events_per_device: 4,
        max_active_ms: 60_000,
    };
    start_session(&mut owner, limits, 1, &state, &snapshot);
    let config = owner.sessions[0].1.config();
    assert_eq!(config.max_session_events, 12);
    assert_eq!(config.warning_event_threshold, 4);
    assert_eq!(config.timestamp_frequency, 10_000_000);
    assert_eq!(owner.active_limits, limits);
    assert!(owner.active_since.is_some());
    assert!(!state.lock().unwrap().limit_reached);

    // Resume reuses the configured session but must not leave a placeholder profile.
    owner.next_limits = Some(RecordingLimits::LIVE);
    owner
        .handle_ack(
            CaptureAck {
                command: CommandTag::Resume,
                ..start_ack(1)
            },
            &state,
            &snapshot,
        )
        .unwrap();
    assert!(owner.next_limits.is_none());
    assert_eq!(owner.active_limits, limits);
}

#[test]
fn start_continuation_rejects_a_changed_or_missing_profile() {
    let mut owner = test_owner();
    let state = Arc::new(Mutex::new(AppStatus {
        selected_device_keys: vec![1],
        ..Default::default()
    }));
    let snapshot = Arc::new(Mutex::new(None));
    start_session(&mut owner, RecordingLimits::LIVE, 1, &state, &snapshot);

    owner.next_limits = Some(RecordingLimits::CHART);
    let error = owner
        .handle_ack(start_ack(1), &state, &snapshot)
        .unwrap_err();
    assert!(error.contains("changed the prepared"), "{error}");
    assert!(owner.next_limits.is_none());
    let error = owner
        .handle_ack(start_ack(1), &state, &snapshot)
        .unwrap_err();
    assert!(error.contains("arrived without a prepared"), "{error}");
    assert_eq!(owner.active_limits, RecordingLimits::LIVE);
}

#[test]
fn an_abandoned_prepare_does_not_supply_a_later_start() {
    let mut owner = test_owner();
    let state = Arc::new(Mutex::new(AppStatus {
        selected_device_keys: vec![1],
        ..Default::default()
    }));
    let snapshot = Arc::new(Mutex::new(None));
    let (reply, receiver) = mpsc::sync_channel(1);
    drop(receiver);
    owner
        .handle(
            IngestMessage::Prepare {
                limits: RecordingLimits::CHART,
                reply,
            },
            &state,
            &snapshot,
            &AtomicU64::new(0),
        )
        .unwrap();
    assert!(owner.next_limits.is_none());
    assert!(!owner.prepared);
    assert!(owner.handle_ack(start_ack(1), &state, &snapshot).is_err());
}

#[test]
fn aggregate_limits_use_every_dataset_and_effective_recording_time() {
    let mut owner = test_owner();
    let limits = RecordingLimits {
        max_total_events: 6,
        max_events_per_device: 16,
        warning_events_per_device: 4,
        max_active_ms: 60_000,
    };
    for key in [1, 2] {
        let mut session = Session::new(
            SessionConfig {
                max_session_events: 16,
                warning_event_threshold: 4,
                chunk_capacity: 4,
                ..SessionConfig::default()
            },
            Arc::clone(&owner.budget),
            Default::default(),
        )
        .unwrap();
        session.begin_collecting(1_000_000, true, true).unwrap();
        for index in 0..3 {
            session
                .append(clicksync_core::protocol::replay_record(index, 1, key).record)
                .unwrap();
        }
        owner.sessions.push((key, session));
    }
    assert!(owner.total_at_limit(limits));
    assert!(!owner.total_at_limit(RecordingLimits::CHART));
    assert!(!owner.total_at_limit(RecordingLimits::LIVE));

    let now = Instant::now();
    owner.active_elapsed = Duration::from_millis(59_999);
    assert!(!owner.active_time_at_limit(limits, now));
    owner.active_elapsed = Duration::from_millis(60_000);
    assert!(owner.active_time_at_limit(limits, now));
    owner.active_elapsed = Duration::ZERO;
    owner.active_since = Some(now - Duration::from_millis(1));
    assert!(!owner.active_time_at_limit(limits, now));
    owner.active_since = Some(now - Duration::from_millis(60_001));
    assert!(owner.active_time_at_limit(limits, now));
    // The live profile has no time limit.
    assert!(!owner.active_time_at_limit(RecordingLimits::LIVE, now));
}

#[test]
fn limit_pause_is_armed_once_and_rearmed_by_reset_and_start() {
    let limits = RecordingLimits {
        max_total_events: 2,
        max_events_per_device: 8,
        warning_events_per_device: 1,
        max_active_ms: 0,
    };
    let state = Arc::new(Mutex::new(AppStatus {
        selected_device_keys: vec![1],
        ..Default::default()
    }));
    let snapshot = Arc::new(Mutex::new(None));
    let (requests, receiver) = mpsc::sync_channel(4);
    let mut owner = test_owner();
    start_session(&mut owner, limits, 1, &state, &snapshot);
    let first: Vec<_> = (0..2)
        .map(|index| clicksync_core::protocol::replay_record(index, 1, 1))
        .collect();
    owner
        .append_records(1, &first, &state, &snapshot, &AtomicU64::new(0))
        .unwrap();
    owner.enforce_limits(&state, &requests);
    assert!(matches!(
        receiver.try_recv(),
        Ok(DriverRequest::Command {
            command: ControlCommand::Pause,
            ..
        })
    ));
    assert!(state.lock().unwrap().limit_reached);
    assert!(owner.limit_pause_requested);
    // A duplicate pass must not queue a second Pause for the same capture.
    owner.enforce_limits(&state, &requests);
    assert!(receiver.try_recv().is_err());

    owner
        .handle_ack(
            CaptureAck {
                command: CommandTag::Pause,
                generation: 1,
                cutoff: 2,
                queued: 2,
                ticks: 2_000_000,
                timestamp_frequency: 10_000_000,
                complete: true,
                overflow: 0,
                queue_high_watermark: 2,
                devices: Vec::new(),
                error: None,
            },
            &state,
            &snapshot,
        )
        .unwrap();
    assert_eq!(state.lock().unwrap().phase, CapturePhase::Paused);

    owner
        .handle(
            IngestMessage::Reset(CaptureAck {
                command: CommandTag::Reset,
                generation: 2,
                cutoff: 0,
                queued: 0,
                ..start_ack(1)
            }),
            &state,
            &snapshot,
            &AtomicU64::new(0),
        )
        .unwrap();
    assert!(!state.lock().unwrap().limit_reached);
    assert!(!owner.limit_pause_requested);
    assert_eq!(owner.active_elapsed, Duration::ZERO);

    // A second recording must reach the limit again after Reset/Start.
    start_session(&mut owner, limits, 3, &state, &snapshot);
    let second: Vec<_> = (0..2)
        .map(|index| clicksync_core::protocol::replay_record(index, 3, 1))
        .collect();
    owner
        .append_records(3, &second, &state, &snapshot, &AtomicU64::new(0))
        .unwrap();
    owner.enforce_limits(&state, &requests);
    assert!(matches!(
        receiver.try_recv(),
        Ok(DriverRequest::Command {
            command: ControlCommand::Pause,
            ..
        })
    ));
    assert!(state.lock().unwrap().limit_reached);
}

#[test]
fn per_device_protection_pauses_without_claiming_the_product_limit() {
    let limits = RecordingLimits {
        max_total_events: 100,
        max_events_per_device: 2,
        warning_events_per_device: 1,
        max_active_ms: 0,
    };
    let state = Arc::new(Mutex::new(AppStatus {
        selected_device_keys: vec![1],
        ..Default::default()
    }));
    let snapshot = Arc::new(Mutex::new(None));
    let (requests, receiver) = mpsc::sync_channel(2);
    let mut owner = test_owner();
    start_session(&mut owner, limits, 1, &state, &snapshot);
    let records: Vec<_> = (0..3)
        .map(|index| clicksync_core::protocol::replay_record(index, 1, 1))
        .collect();
    owner
        .append_records(1, &records, &state, &snapshot, &AtomicU64::new(0))
        .unwrap();
    assert_eq!(owner.sessions[0].1.event_count(), 2);
    owner.enforce_limits(&state, &requests);
    assert!(matches!(
        receiver.try_recv(),
        Ok(DriverRequest::Command {
            command: ControlCommand::Pause,
            ..
        })
    ));
    assert!(!state.lock().unwrap().limit_reached);
}

#[test]
fn sealing_deadline_faults_an_undelivered_prefix_once_work_stops() {
    let state = Arc::new(Mutex::new(AppStatus {
        selected_device_keys: vec![1],
        ..Default::default()
    }));
    let snapshot = Arc::new(Mutex::new(None));
    let mut owner = test_owner();
    start_session(&mut owner, RecordingLimits::LIVE, 1, &state, &snapshot);
    let records: Vec<_> = (0..3)
        .map(|index| clicksync_core::protocol::replay_record(index, 1, 1))
        .collect();
    owner
        .append_records(1, &records, &state, &snapshot, &AtomicU64::new(0))
        .unwrap();
    owner
        .handle_ack(
            CaptureAck {
                command: CommandTag::Stop,
                generation: 1,
                cutoff: 5,
                queued: 5,
                ticks: 2_000_000,
                timestamp_frequency: 10_000_000,
                complete: true,
                overflow: 0,
                queue_high_watermark: 5,
                devices: Vec::new(),
                error: None,
            },
            &state,
            &snapshot,
        )
        .unwrap();
    assert!(owner.seal.is_some());
    owner.seal_started = Some(Instant::now() - Duration::from_secs(3));
    owner.expire_seal(&state, &snapshot, true).unwrap();
    assert!(owner.seal.is_some());
    owner.expire_seal(&state, &snapshot, false).unwrap();
    assert!(owner.seal.is_none());
    let status = state.lock().unwrap();
    assert_eq!(status.phase, CapturePhase::Faulted);
    assert_eq!(status.capture_fault, Some(CaptureFault::Incomplete));
    assert!(!status.complete);
    assert!(
        status
            .error
            .as_deref()
            .unwrap_or_default()
            .contains("sealing deadline")
    );
}

#[test]
fn aggregate_boundary_is_exactly_five_hundred_thousand_events() {
    let mut owner = test_owner();
    let limits = RecordingLimits::CHART;
    let mut session = Session::new(
        SessionConfig::for_limits(limits, 10_000_000),
        Arc::clone(&owner.budget),
        Default::default(),
    )
    .unwrap();
    session.begin_collecting(1_000_000, true, false).unwrap();
    for index in 0..limits.max_total_events - 1 {
        session
            .append(clicksync_core::protocol::replay_record(index as u64, 1, 1).record)
            .unwrap();
    }
    owner.sessions.push((1, session));
    assert_eq!(owner.sessions[0].1.event_count(), 499_999);
    assert!(!owner.total_at_limit(limits));
    owner.sessions[0]
        .1
        .append(clicksync_core::protocol::replay_record(499_999, 1, 1).record)
        .unwrap();
    assert!(owner.total_at_limit(limits));
}
