//! The shortest applicable period wins, including exact midnight and noon.
//! Keep the original order for equal lengths (notably overlapping AM/PM).
use super::*;
use std::sync::OnceLock;

pub struct DayPeriods {
    source: &'static str,
    rules: OnceLock<Vec<(Interval, [&'static str; 3])>>,
}

#[derive(Clone, Copy)]
pub(super) struct Interval {
    start: i64,
    end: i64,
}

impl Interval {
    pub(super) fn includes(self, minute: i64) -> bool {
        match self.start.cmp(&self.end) {
            std::cmp::Ordering::Equal => {
                minute == self.start || (self.start == 0 && minute == 1440)
            }
            std::cmp::Ordering::Less => (self.start..self.end).contains(&minute),
            std::cmp::Ordering::Greater => minute >= self.start || minute < self.end,
        }
    }

    fn midpoint(self) -> i64 {
        let length = self.end - self.start;
        let length = if length < 0 { length + 1440 } else { length };
        (self.start + length / 2) % 1440
    }
}

impl std::fmt::Display for Interval {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "DayPeriod({:02}:{:02}", self.start / 60, self.start % 60)?;
        if self.start != self.end {
            write!(f, "-{:02}:{:02}", self.end / 60, self.end % 60)?;
        }
        write!(f, ")")
    }
}

impl DayPeriods {
    pub fn new(source: &'static str) -> Self {
        Self {
            source,
            rules: OnceLock::new(),
        }
    }

    fn labels(&self, width: usize) -> impl Iterator<Item = (Interval, &'static str)> + '_ {
        let style = match width {
            1 => 0,
            4 => 1,
            _ => 2,
        };
        let rules = self.rules.get_or_init(|| {
            let mut fields = self.source.split('\t').skip(1);
            let mut rules = Vec::new();
            while let Some(start) = fields.next() {
                let start = start.parse().unwrap();
                let end = fields.next().unwrap().parse().unwrap();
                let labels = std::array::from_fn(|_| fields.next().unwrap());
                rules.push((Interval { start, end }, labels));
            }
            rules
        });
        rules
            .iter()
            .map(move |(interval, labels)| (*interval, labels[style]))
    }

    // Calendar.AM_PM exposes additional display names at indices 2..=11.
    // Most are already present among the short day-period labels.
    pub(super) fn calendar_name(&self, index: usize) -> Option<&'static str> {
        let (names, _) = self.source.split_once('\t')?;
        let mut parts = names.split('|');
        let key = *parts.next()?.as_bytes().get(index.checked_sub(2)?)?;
        match key {
            b'.' => Some(""),
            b'a'..=b'z' => self.labels(1).nth(usize::from(key - b'a'))
                .map(|(_, text)| text.strip_prefix('~').unwrap_or(text)),
            b'A'..=b'Z' => parts.nth(usize::from(key - b'A')),
            _ => None,
        }
    }

    pub(super) fn format(&self, width: usize, minute: i64) -> Option<&'static str> {
        self.labels(width)
            .find(|(rule, _)| rule.includes(minute))
            .map(|(_, text)| text.strip_prefix('~').unwrap_or(text))
    }

    pub(super) fn parse(
        &self,
        parser: &mut Parser<'_>,
        width: usize,
        insensitive: bool,
    ) -> Result<Interval, ParseError> {
        let input = &parser.text[parser.position..];
        let (period, len) = self
            .labels(width)
            .filter(|(_, text)| !text.starts_with('~'))
            .filter_map(|(interval, text)| Some((interval, match_label(input, text, insensitive)?)))
            .max_by_key(|(_, len)| *len)
            .ok_or_else(|| ParseError::syntax(parser.position))?;
        parser.position += len;
        Ok(period)
    }
}

impl Parsed {
    pub(super) fn resolve_period(&mut self, resolver: Resolver) -> Result<(), ParseError> {
        let Some(period) = self.period else {
            return Ok(());
        };
        let minute = self.minute.unwrap_or(0);
        if let Some(hour) = self.hour_half.take() {
            let pm = (hour.rem_euclid(12) + 12) * 60 + minute.rem_euclid(60);
            let hour = if period.includes(pm) {
                hour.checked_add(12).ok_or_else(ParseError::overflow)?
            } else {
                hour
            };
            resolved::set_hour(&mut self.hour, hour, "HourOfDay", "HourOfAmPm")?;
        } else if let Some(hour) = self.hour {
            // A complete clock resolves before period matching. A partial clock
            // with a gap stays in the field map without defaulting any units.
            if self.clock_has_gap() || self.nanos.is_some() {
                return Ok(());
            }
            // Parsed checks the period with Java long arithmetic before validating the time.
            if resolver != Resolver::Lenient
                && !period.includes(hour.wrapping_mul(60).wrapping_add(minute))
            {
                return Err(ParseError::invalid(format!(
                    "Conflict found: Resolved time {hour:02}:{minute:02} conflicts with {period}"
                )));
            }
        } else if resolver != Resolver::Strict
            && self.minute.is_none()
            && self.second.is_none()
            && self.nanos.is_none()
        {
            let mid = period.midpoint();
            self.hour = Some(mid / 60);
            self.minute = Some(mid % 60);
        }
        Ok(())
    }
}
