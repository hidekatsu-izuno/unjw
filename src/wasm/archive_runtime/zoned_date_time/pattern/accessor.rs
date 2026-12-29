//! Composite formatter nodes can request several independent accessor fields.
use super::*;

impl Part {
    pub(super) fn requests(&self) -> &'static [(ChronoField, bool)] {
        use ChronoField::*;
        match self {
            Self::IsoTime => &[
                (HourOfDay, false),
                (MinuteOfHour, false),
                (SecondOfMinute, true),
                (NanoOfSecond, true),
            ],
            Self::Instant(_) => &[(InstantSeconds, false), (NanoOfSecond, true)],
            Self::Rfc1123 => &[
                (DayOfWeek, true),
                (DayOfMonth, false),
                (MonthOfYear, false),
                (Year, false),
                (HourOfDay, false),
                (MinuteOfHour, false),
                (SecondOfMinute, true),
                (OffsetSeconds, false),
            ],
            _ => &[],
        }
    }

    pub(super) fn render_accessor(
        &self,
        output: &mut Vec<u16>,
        values: &[Option<i64>],
    ) -> Result<(), (String, bool)> {
        let mut text = String::new();
        for (&(field, optional), &val) in self.requests().iter().zip(values) {
            if !optional && val.is_none() {
                return Err((format!("Unsupported field: {}", field.label()), true));
            }
        }
        match self {
            Self::IsoTime => {
                text.push_str(&format!(
                    "{:02}:{:02}",
                    values[0].unwrap(),
                    values[1].unwrap()
                ));
                if let Some(second) = values[2] {
                    text.push_str(&format!(":{second:02}"));
                    if let Some(nanos) = values[3]
                        && nanos != 0
                    {
                        if !(0..1_000_000_000).contains(&nanos) {
                            return Err(("Invalid value for NanoOfSecond".into(), false));
                        }
                        text.push_str(format!(".{nanos:09}").trim_end_matches('0'));
                    }
                }
            }
            Self::Instant(precision) => {
                let nanos = values[1].unwrap_or_default();
                if !(0..1_000_000_000).contains(&nanos) {
                    return Err(("Invalid value for NanoOfSecond".into(), false));
                }
                let instant = crate::wasm::archive_runtime::instant::Instant {
                    seconds: values[0].unwrap(),
                    nanos: nanos as i32,
                };
                text = instant.format_precision(*precision);
            }
            Self::Rfc1123 => {
                if let Some(day) = values[0] {
                    let label = WEEKDAYS
                        .get(day.wrapping_sub(1) as usize)
                        .ok_or_else(|| ("Invalid day of week".into(), false))?;
                    text.push_str(label);
                    text.push_str(", ");
                }
                let month = MONTHS
                    .get(values[2].unwrap().wrapping_sub(1) as usize)
                    .ok_or_else(|| ("Invalid month".into(), false))?;
                let year = values[3].unwrap();
                check_four_digit_year(year).map_err(|e| (e, false))?;
                text.push_str(&format!(
                    "{} {month} {year:04} {:02}:{:02}",
                    values[1].unwrap(),
                    values[4].unwrap(),
                    values[5].unwrap()
                ));
                if let Some(second) = values[6] {
                    text.push_str(&format!(":{second:02}"));
                }
                let offset = values[7].unwrap();
                let abs = offset.unsigned_abs();
                if abs < 60 {
                    text.push_str(" GMT");
                } else {
                    text.push_str(&format!(
                        " {}{:02}{:02}",
                        if offset < 0 { '-' } else { '+' },
                        abs / 3600,
                        abs / 60 % 60
                    ));
                }
            }
            _ => unreachable!(),
        }
        output.extend(text.encode_utf16());
        Ok(())
    }
}
