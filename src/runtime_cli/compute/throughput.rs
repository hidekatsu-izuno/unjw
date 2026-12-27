//! Compare widths using equal windows of real traffic, including queueing
//! and result delivery. Never replay input to measure overlap.
use super::{Duration, Instant, Trial};

pub(in crate::runtime_cli) struct Throughput {
    trial: Trial,
    incumbent: usize,
    last: Instant,
    start: Instant,
    seen: usize,
    offered: usize,
    submitted: usize,
}

const WARM: usize = 8;
const WINDOW: usize = 64;

impl Throughput {
    pub(in crate::runtime_cli) fn new(now: Instant, ceiling: usize) -> Self {
        let mut trial = Trial::new(ceiling.max(1));
        // First compare full width with direct execution. Then challenge
        // the winner with each remaining width before entering cooldown.
        trial.candidate = 1;
        Self {
            incumbent: trial.best,
            trial,
            last: now,
            start: now,
            seen: 0,
            offered: 0,
            submitted: 0,
        }
    }

    // Do not split a handoff across warm-up or measurement boundaries.
    pub(in crate::runtime_cli) fn can_group(&self) -> bool {
        self.group_budget() > 0
    }

    pub(in crate::runtime_cli) fn group_budget(&self) -> usize {
        if self.seen <= WARM {
            WARM - self.seen
        } else {
            WARM + WINDOW - self.seen
        }
    }

    pub(in crate::runtime_cli) fn active_width(&self) -> usize {
        self.trial.lanes()
    }

    pub(in crate::runtime_cli) fn grouped(&mut self) {
        debug_assert!(self.can_group());
        self.seen += 1;
        self.offered += 1;
        self.submitted += 1;
    }

    pub(in crate::runtime_cli) fn submitted(&mut self) {
        self.submitted += 1;
    }

    fn record(&mut self, elapsed: Duration) {
        let trial = &mut self.trial;
        let challenger = trial.candidate;
        let comparing = trial.cooldown == 0;
        trial.record(elapsed, 1);
        if comparing && trial.cooldown > 0 {
            // The initial full-width incumbent has already been tested.
            // On the next sweep start with whichever width won this one.
            let mut next = challenger + 1;
            if next == self.incumbent {
                next += 1;
            }
            if next > trial.ceiling {
                self.incumbent = trial.best;
                trial.cooldown = 48;
                trial.candidate = if trial.best == 1 { 2 } else { 1 };
            } else {
                trial.cooldown = 0;
                trial.candidate = next;
            }
        }
    }

    pub(in crate::runtime_cli) fn lanes(
        &mut self,
        now: Instant,
        offered: bool,
        available: impl FnOnce() -> Option<usize>,
    ) -> usize {
        let idle = now.duration_since(self.last) > Duration::from_millis(10);
        if idle || self.seen == WARM + WINDOW {
            let ceiling = available().unwrap_or(self.trial.ceiling);
            if idle || ceiling != self.trial.ceiling {
                *self = Self::new(now, ceiling);
            }
        }
        self.last = now;
        if self.seen == WARM + WINDOW {
            let lanes = self.trial.lanes();
            // At low load inter-arrival time dominates. A busy CPU budget
            // can also prevent admission even when callers offer enough work.
            if self.trial.ceiling > 1
                && self.offered >= WINDOW / 4
                && (lanes == 1 || self.submitted >= WINDOW / 8)
            {
                let elapsed = now.duration_since(self.start);
                self.record(elapsed);
                if *super::TRACE {
                    eprintln!(
                        "unjw throughput lanes={lanes} submitted={} elapsed_us={} next={} best={}",
                        self.submitted,
                        elapsed.as_micros(),
                        self.trial.lanes(),
                        self.trial.best,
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
        self.trial.lanes()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grouped_work_preserves_measurement_boundaries() {
        let mut now = Instant::now();
        let mut tuning = Throughput::new(now, 3);
        for _ in 0..(WARM + WINDOW) / 2 {
            assert_eq!(tuning.lanes(now, true, || Some(3)), 3);
            tuning.submitted();
            assert!(tuning.can_group());
            tuning.grouped();
            now += Duration::from_micros(20);
        }
        assert!(!tuning.can_group());
        assert_eq!(tuning.submitted, WINDOW);
        assert_eq!(tuning.lanes(now, true, || Some(3)), 1);
        assert_eq!(tuning.trial.samples[0], Duration::from_micros(10 * WINDOW as u64));
    }

    #[test]
    fn adapts_to_real_work_and_recovers_after_idle() {
        let mut now = Instant::now();
        let mut tuning = Throughput::new(now, 2);
        for parallel_cost in [100, 40, 140] {
            for _ in 0..(WARM + WINDOW) * 65 {
                let parallel = tuning.lanes(now, true, || Some(2)) > 1;
                if parallel {
                    tuning.submitted();
                }
                now += Duration::from_micros(if parallel { parallel_cost } else { 100 });
            }
            assert_eq!(tuning.trial.best, if parallel_cost < 100 { 2 } else { 1 });
        }
        now += Duration::from_secs(1);
        assert_eq!(tuning.lanes(now, true, || Some(2)), 2);
    }

    #[test]
    fn capacity_denial_and_sparse_traffic_are_not_timing_samples() {
        let mut now = Instant::now();
        let mut tuning = Throughput::new(now, 2);
        for offered in [false, true] {
            for _ in 0..(WARM + WINDOW) * 8 {
                assert_eq!(tuning.lanes(now, offered, || Some(2)), 2);
                now += Duration::from_micros(25);
            }
        }
        assert_eq!(tuning.trial.count, 0);
    }

    #[test]
    fn each_sweep_tests_every_width_and_can_change_winner() {
        let mut tuning = Throughput::new(Instant::now(), 4);
        for optimum in [2, 3, 4, 1, 3] {
            let mut seen = [false; 4];
            for _ in 0..18 {
                let lanes = tuning.trial.lanes();
                seen[lanes - 1] = true;
                tuning.record(Duration::from_micros(if lanes == optimum {
                    60
                } else {
                    100
                }));
            }
            assert_eq!(seen, [true; 4]);
            assert_eq!(tuning.trial.best, optimum);
            for _ in 0..48 {
                assert_eq!(tuning.trial.lanes(), optimum);
                tuning.record(Duration::from_micros(100));
            }
        }
    }

    #[test]
    fn capacity_change_discards_incomparable_windows() {
        let mut now = Instant::now();
        let mut tuning = Throughput::new(now, 4);
        for limit in [4, 1, 3] {
            for _ in 0..WARM + WINDOW {
                let lanes = tuning.lanes(now, true, || Some(limit));
                assert_eq!(lanes, limit);
                if lanes > 1 {
                    tuning.submitted();
                }
                now += Duration::from_micros(10);
            }
            assert_eq!(tuning.trial.count, 0);
        }
    }
}
