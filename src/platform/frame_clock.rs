// Keep the newest display timestamp and at most one outstanding wake-up.
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};

#[derive(Default)]
pub(super) struct FrameClock {
    ready: AtomicBool,
    pending: AtomicBool,
    latest: AtomicI64,
}

impl FrameClock {
    pub(super) fn start(&self) {
        self.ready.store(true, Ordering::Release);
    }

    pub(super) fn tick(&self, ns: i64) -> bool {
        self.latest.store(ns, Ordering::Release);
        self.ready.load(Ordering::Acquire) && !self.pending.swap(true, Ordering::AcqRel)
    }

    pub(super) fn take(&self) -> i64 {
        self.pending.store(false, Ordering::Release);
        self.latest.load(Ordering::Acquire)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slow_renderer_does_not_queue_obsolete_frames() {
        let clock = FrameClock::default();
        assert!(!clock.tick(1));
        clock.start();
        assert!(clock.tick(2));
        for timestamp in 3..=120 {
            assert!(!clock.tick(timestamp));
        }
        assert_eq!(clock.take(), 120);
        assert!(clock.tick(121));
    }
}
