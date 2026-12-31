//! Fields required by java.util.Formatter date/time conversions.
pub const YEAR: usize = 0;
pub const MONTH: usize = 1;
pub const DAY: usize = 2;
pub const WEEKDAY: usize = 3;
pub const ORDINAL: usize = 4;
pub const HOUR: usize = 5;
pub const MINUTE: usize = 6;
pub const SECOND: usize = 7;
pub const MILLI: usize = 8;
pub const NANO: usize = 9;
pub const AM_PM: usize = 10;
pub const CLOCK: usize = 11;
pub const OFFSET: usize = 12;
pub const EPOCH: usize = 13;
pub const ZONE: usize = 14;
pub const ISO_YEAR: usize = 15;
pub type Fields = [i64; ISO_YEAR + 1];

pub fn request(conversion: u8, release: i32) -> i32 {
    let time = (1 << HOUR) | (1 << MINUTE) | (1 << SECOND);
    let date = (1 << YEAR) | (1 << MONTH) | (1 << DAY);
    let fields = match conversion {
        b'Y' | b'y' | b'C' => 1 << YEAR,
        b'B' | b'b' | b'h' | b'm' => 1 << MONTH,
        b'A' | b'a' => 1 << WEEKDAY,
        b'j' => 1 << ORDINAL,
        b'd' | b'e' => 1 << DAY,
        b'F' if release >= 25 => (1 << ISO_YEAR) | (1 << MONTH) | (1 << DAY),
        b'F' | b'D' => date,
        b'H' | b'k' => 1 << HOUR,
        b'I' | b'l' => 1 << CLOCK,
        b'M' => 1 << MINUTE,
        b'S' => 1 << SECOND,
        b'L' => 1 << MILLI,
        // Java 8 asks TemporalAccessor for milliseconds even if nanos exist.
        b'N' if release == 8 => 1 << MILLI,
        b'N' => 1 << NANO,
        b'p' => 1 << AM_PM,
        b'R' => (1 << HOUR) | (1 << MINUTE),
        b'T' => time,
        b'r' => (1 << CLOCK) | (1 << MINUTE) | (1 << SECOND) | (1 << AM_PM),
        b'z' => 1 << OFFSET,
        b'Z' => 1 << ZONE,
        b'c' => date | time | (1 << WEEKDAY) | (1 << ZONE),
        b's' => 1 << EPOCH,
        b'Q' => (1 << EPOCH) | (1 << MILLI),
        _ => unreachable!("validated date conversion"),
    };
    super::DATE_TIME | fields
}
