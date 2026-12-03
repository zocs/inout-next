//! Window-local diagnostic entry and safe presentation. No settings persist.
use crate::presentation::{text, Locale, TextKey};
use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};

#[derive(Default)]
pub struct ActivationTracker {
    activations: VecDeque<Instant>,
}
impl ActivationTracker {
    pub fn activate(&mut self, now: Instant) -> bool {
        while self
            .activations
            .front()
            .is_some_and(|then| now.saturating_duration_since(*then) > Duration::from_secs(5))
        {
            self.activations.pop_front();
        }
        self.activations.push_back(now);
        if self.activations.len() == 5 {
            self.activations.clear();
            true
        } else {
            false
        }
    }
}
pub fn buffer_from_index(index: i32) -> Option<usize> {
    usize::try_from(index)
        .ok()
        .and_then(|i| [16, 32, 48, 64, 80, 96, 112, 128].get(i).copied())
}
pub fn connections_from_index(index: i32) -> Option<usize> {
    usize::try_from(index)
        .ok()
        .and_then(|i| [1, 2, 4, 8].get(i).copied())
}
pub fn buffer_index(kib: usize) -> i32 {
    [16, 32, 48, 64, 80, 96, 112, 128]
        .iter()
        .position(|value| *value == kib)
        .unwrap_or(7) as i32
}
/// Only recognized safe descriptors are rendered. Raw service details never
/// become native UI text, including unexpected paths or credentials.
pub fn problem(locale: Locale, detail: &str) -> &'static str {
    text(
        locale,
        match detail {
            "Local test canceled" => TextKey::DiagnosticCanceled,
            "Enter a valid relative shared-file path" => TextKey::DiagnosticPathError,
            "Choose 1, 2, 4 or 8 connections" => TextKey::DiagnosticConnectionsError,
            "Enable local diagnostics first" => TextKey::DiagnosticEnableAdvice,
            "Wait for the test or cancel it before changing settings"
            | "A local test is already running" => TextKey::DiagnosticWait,
            "Local test timed out after 30 seconds" => TextKey::DiagnosticTimeout,
            "Choose a nonempty file with at least one byte per connection" => {
                TextKey::DiagnosticEmpty
            }
            "The shared file is unavailable or access is denied" => TextKey::DiagnosticFileError,
            _ => TextKey::DiagnosticFailure,
        },
    )
}
