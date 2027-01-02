//! Jiff supplies the actual transitions. Java also exposes where a zone's
//! explicit history ends and the calendar form of its recurring rules.
//! Regenerate this metadata with tools/ZoneRecurrence.java.
use std::{collections::HashMap, sync::OnceLock};

#[derive(Default)]
pub(super) struct Schedule {
    pub(super) until: i64,
    rules: Vec<[i32; 9]>,
}

pub(super) fn schedule(id: &str) -> Option<&'static Schedule> {
    static TABLE: OnceLock<(HashMap<&str, usize>, Vec<Schedule>)> = OnceLock::new();
    let (ids, schedules) = TABLE.get_or_init(|| {
        let mut ids = HashMap::new();
        let mut schedules = vec![];
        for line in include_str!("../../../../src/runtime_data/zone-recurrence.txt").lines() {
            let (data, regions) = line.split_once('|').unwrap();
            let mut parts = data.split_whitespace();
            let until = parts.next().unwrap().parse().unwrap();
            let rules = parts
                .map(|part| {
                    let mut values = part.split(',');
                    std::array::from_fn(|_| values.next().unwrap().parse().unwrap())
                })
                .collect();
            for region in regions.split_whitespace() {
                ids.insert(region, schedules.len());
            }
            schedules.push(Schedule { until, rules });
        }
        (ids, schedules)
    });
    ids.get(id).map(|&index| &schedules[index])
}

pub(super) fn rule(id: &str, index: i64, time: bool) -> (i32, i64, i32, i32) {
    let Some(
        &[
            month,
            day,
            dow,
            def,
            midnight,
            seconds,
            standard,
            before,
            after,
        ],
    ) = schedule(id).and_then(|s| s.rules.get(index as usize))
    else {
        return (0, 0, 0, 0);
    };
    if time {
        return (seconds, 0, 0, 0);
    }
    let packed = month | ((day + 32) << 4) | (dow << 10) | (def << 13) | (midnight << 15);
    (packed, standard.into(), before, after)
}
