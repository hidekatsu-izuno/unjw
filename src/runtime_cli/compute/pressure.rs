//! Linux cgroup v2 feedback for the host compute pool only.
use super::super::container_metrics::unified_paths;
use std::{fs, path::PathBuf};

#[derive(Default)]
pub(super) struct Pressure {
    previous: Vec<Counters>,
    ceiling: Option<usize>,
    clean: u8,
}

pub(super) struct Counters {
    path: PathBuf,
    throttled: Option<u64>,
    memory: Option<u64>,
}

fn counter(text: &str, name: &str) -> Option<u64> {
    text.lines().find_map(|line| {
        let mut fields = line.split_ascii_whitespace();
        (fields.next()? == name).then_some(())?;
        fields.next()?.parse().ok()
    })
}

pub(super) fn sample() -> Option<Vec<Counters>> {
    let paths = unified_paths(
        &fs::read_to_string("/proc/self/cgroup").ok()?,
        &fs::read_to_string("/proc/self/mountinfo").ok()?,
    )?;
    Some(
        paths
            .into_iter()
            .map(|path| {
                let throttled = fs::read_to_string(path.join("cpu.stat"))
                    .ok()
                    .and_then(|text| counter(&text, "nr_throttled"));
                // Hierarchical memory.events also includes unrelated siblings.
                let memory = fs::read_to_string(path.join("memory.events.local"))
                    .ok()
                    .and_then(|text| {
                        counter(&text, "high")?
                            .checked_add(counter(&text, "max")?)?
                            .checked_add(counter(&text, "oom")?)
                    });
                Counters {
                    path,
                    throttled,
                    memory,
                }
            })
            .collect(),
    )
}

impl Pressure {
    pub(super) fn update(&mut self, limit: usize, active: usize, current: Vec<Counters>) -> usize {
        let previous = std::mem::replace(&mut self.previous, current);
        if previous.is_empty()
            || !previous
                .iter()
                .map(|c| &c.path)
                .eq(self.previous.iter().map(|c| &c.path))
        {
            self.ceiling = None;
            self.clean = 0;
            return limit;
        }
        let increased =
            |old: Option<u64>, new: Option<u64>| matches!((old, new), (Some(a), Some(b)) if b > a);
        let mut cpu = false;
        let mut memory = false;
        for (old, new) in previous.iter().zip(&self.previous) {
            cpu |= increased(old.throttled, new.throttled);
            memory |= increased(old.memory, new.memory);
        }
        if *super::TRACE && (memory || cpu) {
            eprintln!("unjw cgroup cpu_throttled={cpu} memory_pressure={memory}");
        }
        if memory || cpu {
            let current = self.ceiling.unwrap_or(limit).min(limit).min(active);
            self.ceiling = Some(if memory {
                1
            } else {
                current.saturating_sub(1).max(1)
            });
            self.clean = 0;
        } else if let Some(cap) = self.ceiling {
            self.clean += 1;
            if self.clean == 4 {
                self.clean = 0;
                self.ceiling = (cap + 1 < limit).then_some(cap + 1);
            }
        }
        self.ceiling.unwrap_or(limit).min(limit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn readings(cpu: u64, memory: u64) -> Vec<Counters> {
        vec![
            Counters {
                path: "/cg/app".into(),
                throttled: None,
                memory: Some(memory),
            },
            Counters {
                path: "/cg".into(),
                throttled: Some(cpu),
                memory: None,
            },
        ]
    }

    #[test]
    fn throttle_and_memory_back_off_then_recover() {
        let mut p = Pressure::default();
        assert_eq!(p.update(4, 4, readings(21, 3)), 4);
        assert_eq!(p.update(4, 4, readings(22, 3)), 3);
        assert_eq!(p.update(4, 4, readings(23, 3)), 2);
        assert_eq!(p.update(4, 4, readings(23, 4)), 1);
        for lanes in 1..4 {
            for _ in 0..3 {
                assert_eq!(p.update(4, 4, readings(23, 4)), lanes);
            }
            assert_eq!(p.update(4, 4, readings(23, 4)), lanes + 1);
        }
        assert_eq!(p.update(2, 2, readings(23, 4)), 2);
    }

    #[test]
    fn throttle_reduces_actual_lanes_even_on_a_large_host() {
        let mut p = Pressure::default();
        assert_eq!(p.update(64, 1, readings(0, 0)), 64);
        assert_eq!(p.update(64, 3, readings(1, 0)), 2);
        assert_eq!(p.update(64, 2, readings(2, 0)), 1);
        assert_eq!(p.update(64, 1, readings(3, 0)), 1);
    }

    #[test]
    fn changed_or_missing_cgroup_starts_a_new_baseline() {
        let mut p = Pressure::default();
        p.update(4, 4, readings(21, 3));
        assert_eq!(p.update(4, 4, readings(0, 0)), 4);
        assert_eq!(p.update(4, 4, readings(1, 1)), 1);
        let mut moved = readings(100, 100);
        moved[0].path = "/cg/other".into();
        assert_eq!(p.update(4, 4, moved), 4);
        assert_eq!(p.update(4, 4, vec![]), 4);
        assert_eq!(
            counter("nr_periods 17\nnr_throttled 9\n", "nr_throttled"),
            Some(9)
        );
        assert_eq!(counter("nr_throttled bad", "nr_throttled"), None);
        assert_eq!(
            unified_paths("0::/jobs/app", "1 2 0:3 /jobs /cg rw - cgroup2 none rw").unwrap(),
            [PathBuf::from("/cg/app"), PathBuf::from("/cg")]
        );
    }
}
