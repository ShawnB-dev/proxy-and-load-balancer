use std::sync::atomic::{AtomicUsize, Ordering};
use crate::backend::Backend;

pub struct LoadBalancer {
    pub backends: Vec<Backend>,
    pub current: AtomicUsize,
    pub total_connections: AtomicUsize,
}

impl LoadBalancer {
    pub fn new(addrs: Vec<String>) -> Self {
        let backends = addrs.into_iter().map(Backend::new).collect();
        Self {
            backends,
            current: AtomicUsize::new(0),
            total_connections: AtomicUsize::new(0),
        }
    }

    pub fn next_backend(&self) -> Option<&Backend> {
        let n = self.backends.len();
        for _ in 0..n {
            let index = self.current.fetch_add(1, Ordering::SeqCst) % n;
            if self.backends[index].is_alive.load(Ordering::SeqCst) {
                return Some(&self.backends[index]);
            }
        }
        None
    }
}