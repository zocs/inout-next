use share_native_slint::diagnostics::{
    buffer_from_index, connections_from_index, ActivationTracker,
};
use std::time::{Duration, Instant};

#[test]
fn five_activations_use_a_rolling_inclusive_window_and_reset() {
    let start = Instant::now();
    let mut tracker = ActivationTracker::default();
    for ms in [0, 100, 200, 300] {
        assert!(!tracker.activate(start + Duration::from_millis(ms)));
    }
    assert!(tracker.activate(start + Duration::from_secs(5)));
    assert!(!tracker.activate(start + Duration::from_secs(5)));
    let mut tracker = ActivationTracker::default();
    for ms in [0, 1000, 2000, 3000] {
        assert!(!tracker.activate(start + Duration::from_millis(ms)));
    }
    assert!(!tracker.activate(start + Duration::from_millis(5001)));
    assert!(tracker.activate(start + Duration::from_millis(6000)));
}

#[test]
fn settings_indices_validate_all_offered_values_without_clamping() {
    for (i, expected) in [16, 32, 48, 64, 80, 96, 112, 128].into_iter().enumerate() {
        assert_eq!(buffer_from_index(i as i32), Some(expected));
    }
    for (i, expected) in [1, 2, 4, 8].into_iter().enumerate() {
        assert_eq!(connections_from_index(i as i32), Some(expected));
    }
    for i in [-1, 8, i32::MAX] {
        assert_eq!(buffer_from_index(i), None);
    }
    for i in [-1, 4, i32::MAX] {
        assert_eq!(connections_from_index(i), None);
    }
}
