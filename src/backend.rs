use std::sync::atomic::AtomicBool;

pub struct Backend {
    pub addr: String,
    pub is_alive: AtomicBool,
}

impl Backend {
    pub fn new(addr: String) -> Self {
        Self {
            addr,
            is_alive: AtomicBool::new(true),
        }
    }
}