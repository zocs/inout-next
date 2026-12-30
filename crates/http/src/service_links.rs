use serde::Serialize;
use std::sync::{Arc, Mutex};

#[derive(Clone, Copy, Default, Serialize)]
pub struct ServicePorts {
    pub files: Option<u16>,
    pub tools: Option<u16>,
}
#[derive(Clone, Default)]
pub struct ServiceLinks(Arc<Mutex<ServicePorts>>);
impl ServiceLinks {
    pub fn snapshot(&self) -> ServicePorts {
        *self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
    pub(crate) fn bind(&self, files: bool, port: Option<u16>) {
        let mut state = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if files {
            state.files = port;
        } else {
            state.tools = port;
        }
    }
}
