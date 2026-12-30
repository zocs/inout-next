use serde::Serialize;
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AccessRecord {
    pub id: u64,
    pub time_ms: u64,
    pub peer: Option<String>,
    pub method: String,
    pub route: String,
    pub status: u16,
}

#[derive(Default)]
struct History {
    sequence: u64,
    records: VecDeque<AccessRecord>,
}

/// Local host observation. No HTTP route exposes this history to visitors.
#[derive(Clone, Default)]
pub struct AccessControl(Arc<Mutex<History>>);
impl AccessControl {
    pub fn snapshot(&self) -> Vec<AccessRecord> {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .records
            .iter()
            .cloned()
            .collect()
    }
    pub(crate) fn record(&self, peer: Option<String>, method: String, route: &str, status: u16) {
        let mut history = self.0.lock().unwrap_or_else(|e| e.into_inner());
        history.sequence = history.sequence.saturating_add(1);
        let id = history.sequence;
        history.records.push_back(AccessRecord {
            id,
            time_ms: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis()
                .try_into()
                .unwrap_or(u64::MAX),
            peer,
            method,
            route: route.to_owned(),
            status,
        });
        while history.records.len() > 200 {
            history.records.pop_front();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn access_history_is_bounded_and_retains_the_newest_requests() {
        let control = AccessControl::default();
        for _ in 0..300 {
            control.record(None, "GET".into(), "/api/v1/entries", 200);
        }
        let records = control.snapshot();
        assert_eq!(records.len(), 200);
        assert_eq!(records[0].id, 101);
        assert_eq!(records.last().unwrap().id, 300);
    }
}
