use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct MicToggle {
    enabled: Arc<AtomicBool>,
}

impl MicToggle {
    pub fn new(initial_enabled: bool) -> Self {
        Self {
            enabled: Arc::new(AtomicBool::new(initial_enabled)),
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled.load(Ordering::Relaxed)
    }

    pub fn set_enabled(&self, state: bool) {
        self.enabled.store(state, Ordering::Relaxed);
        println!(
            "[Voice] Micrófono {}",
            if state { "HABILITADO 🎙️" } else { "DESHABILITADO 🔇" }
        );
    }

    pub fn toggle(&self) -> bool {
        let next = !self.is_enabled();
        self.set_enabled(next);
        next
    }

    pub fn handle(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.enabled)
    }
}