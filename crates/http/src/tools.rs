use crate::{routes::ApiError, AppState};
use axum::{extract::State, Json};
use http::HeaderMap;
use serde::{Deserialize, Serialize};
use share_domain::Error;
use std::{
    sync::{Arc, Mutex},
    time::{SystemTime, UNIX_EPOCH},
};

pub const MAX_SHARED_TEXT_BYTES: usize = 32 * 1024;
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct SharedText {
    pub text: String,
    pub revision: u64,
    pub updated_ms: u64,
}
#[derive(Default)]
struct TextState {
    value: SharedText,
    closed: bool,
}
#[derive(Clone, Default)]
pub struct ToolsControl(Arc<Mutex<TextState>>);
impl ToolsControl {
    pub fn snapshot(&self) -> SharedText {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .value
            .clone()
    }
    pub fn publish(&self, text: String, expected_revision: u64) -> Result<SharedText, Error> {
        if text.len() > MAX_SHARED_TEXT_BYTES {
            return Err(Error::TooLarge);
        }
        let mut current = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if current.closed || current.value.revision != expected_revision {
            return Err(Error::Conflict);
        }
        let revision = current
            .value
            .revision
            .checked_add(1)
            .ok_or(Error::Conflict)?;
        current.value = SharedText {
            text,
            revision,
            updated_ms: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis()
                .try_into()
                .unwrap_or(u64::MAX),
        };
        Ok(current.value.clone())
    }
    /// A control belongs to one listener; a new sharing session uses a fresh control.
    pub fn close(&self) {
        let mut state = self.0.lock().unwrap_or_else(|e| e.into_inner());
        state.closed = true;
        state.value = SharedText::default();
    }
}
pub(crate) async fn read(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<SharedText>, ApiError> {
    state
        .authorization(&state.policy.snapshot().auth)
        .authorize(&headers, false)?;
    Ok(Json(state.tools.snapshot()))
}
#[derive(Deserialize)]
pub(crate) struct Publish {
    text: String,
    expected_revision: u64,
}
pub(crate) async fn publish(
    State(state): State<AppState>,
    headers: HeaderMap,
    request: Result<Json<Publish>, axum::extract::rejection::JsonRejection>,
) -> Result<Json<SharedText>, ApiError> {
    state
        .authorization(&state.policy.snapshot().auth)
        .authorize(&headers, true)?;
    let Json(request) = request.map_err(|error| {
        if error.status() == http::StatusCode::PAYLOAD_TOO_LARGE {
            Error::TooLarge
        } else {
            Error::Conflict
        }
    })?;
    Ok(Json(
        state
            .tools
            .publish(request.text, request.expected_revision)?,
    ))
}
