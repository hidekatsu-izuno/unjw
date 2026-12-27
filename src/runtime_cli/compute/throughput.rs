//! Compare direct execution with handing off independent work. Time equal
//! windows of real traffic, including queueing and result delivery. Never
//! replay input. A single request's latency cannot measure overlap.
use super::{Duration, Instant, Trial};

pub(in crate::runtime_cli) struct Throughput {
    trial: Trial,
    last: Instant,
    start: Instant,
    seen: usize,
    offered: usize,
    submitted: usize,
}

const WARM: usize = 8;
const WINDOW: usize = 64;

impl Throughput {
    pub(in crate::runtime_cli) fn new(now: Instant) -> Self {
        Self {
            trial: Trial::new(2),
            last: now,
            start: now,
            seen: 0,
            offered: 0,
            submitted: 0,
        }
    }

    pub(in crate::runtime_cli) fn submitted(&mut self) {
        self.submitted += 1;
    }

    pub(in crate::runtime_cli) fn parallel(&mut self, now: Instant, offered: bool) -> bool {
        if now.duration_since(self.last) > Duration::from_millis(10) {
            // Do not compare bursts separated by idle time or initialization.
            *self = Self::new(now);
        }
        self.last = now;
        if self.seen == WARM + WINDOW {
            let parallel = self.trial.lanes() == 2;
            // At low load inter-arrival time dominates. A busy CPU budget
            // can also prevent admission even when callers offer enough work.
            if self.offered >= WINDOW / 4 && (!parallel || self.submitted >= WINDOW / 8) {
                let elapsed = now.duration_since(self.start);
                let comparing = self.trial.cooldown == 0;
                self.trial.record(elapsed, 1);
                if comparing && self.trial.cooldown > 0 {
                    // Amortize probes across sustained traffic.
                    self.trial.cooldown = 48;
                }
                if *super::TRACE {
                    eprintln!(
                        "unjw throughput parallel={parallel} submitted={} elapsed_us={} next={}",
                        self.submitted,
                        elapsed.as_micros(),
                        self.trial.lanes()
                    );
                }
            }
            self.seen = 0;
        }
        if self.seen == WARM {
            self.start = now;
            self.offered = 0;
            self.submitted = 0;
        }
        self.seen += 1;
        self.offered += usize::from(offered);
        self.trial.lanes() == 2
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adapts_to_real_work_and_recovers_after_idle() {
        let mut now = Instant::now();
        let mut tuning = Throughput::new(now);
        for parallel_cost in [100, 40, 140] {
            for _ in 0..(WARM + WINDOW) * 65 {
                let parallel = tuning.parallel(now, true);
                if parallel {
                    tuning.submitted();
                }
                now += Duration::from_micros(if parallel { parallel_cost } else { 100 });
            }
            assert_eq!(tuning.trial.best, if parallel_cost < 100 { 2 } else { 1 });
        }
        now += Duration::from_secs(1);
        assert!(tuning.parallel(now, true));
    }

    #[test]
    fn capacity_denial_and_sparse_traffic_are_not_timing_samples() {
        let mut now = Instant::now();
        let mut tuning = Throughput::new(now);
        for offered in [false, true] {
            for _ in 0..(WARM + WINDOW) * 8 {
                assert!(tuning.parallel(now, offered));
                now += Duration::from_micros(25);
            }
        }
        assert_eq!(tuning.trial.count, 0);
    }
}
