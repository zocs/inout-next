/// Generation and readiness are published together, before/after native FGS startup.
#[derive(Default)]
pub(super) struct ServiceEpoch {
    generation: u64,
    active: bool,
    stopped: bool,
}
impl ServiceEpoch {
    pub fn begin(&mut self) -> Result<u64, String> {
        self.generation = self
            .generation
            .checked_add(1)
            .ok_or("The sharing session cannot restart")?;
        self.active = false;
        self.stopped = false;
        Ok(self.generation)
    }
    pub fn confirm(&mut self, generation: u64) -> Result<(), String> {
        if self.generation != generation || self.stopped {
            return Err("Android background sharing stopped during startup".into());
        }
        self.active = true;
        Ok(())
    }
    pub fn end(&mut self, generation: u64) -> bool {
        if self.generation != generation {
            return false;
        }
        self.active = false;
        self.stopped = true;
        true
    }
    pub fn matches(&self, generation: u64) -> bool {
        self.generation == generation
    }
    pub fn active(&self) -> bool {
        self.active
    }
    #[cfg(target_os = "android")]
    pub fn deactivate(&mut self) {
        self.active = false;
        self.stopped = true;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn delayed_stop_does_not_tear_down_the_next_ready_session() {
        let mut state = ServiceEpoch::default();
        let old = state.begin().unwrap();
        state.confirm(old).unwrap();
        state.end(old);
        let current = state.begin().unwrap();
        state.confirm(current).unwrap();
        assert!(!state.end(old));
        assert!(state.active());
        assert!(state.matches(current));
        assert!(state.end(current));
        assert!(!state.active());
    }
    #[test]
    fn a_service_stopped_before_its_ready_reply_cannot_claim_background_ownership() {
        let mut state = ServiceEpoch::default();
        let current = state.begin().unwrap();
        state.end(current);
        assert!(state.confirm(current).is_err());
        assert!(!state.active());
    }
}
