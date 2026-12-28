//! Rule state and host operations for java.util.TimeZone and Calendar.

use crate::runtime_cli::MutexExt;
mod simple;

use std::sync::{Arc, Mutex};

use unjw::wasm::archive_runtime::{
    Import, MODULE, legacy_time_zone as abi, zoned_date_time::region_rules,
};
use jiff::{
    Timestamp,
    tz::{Offset, TimeZone},
};
use wasmtime::{Caller, ExternRef, Linker, Result, Rooted, error::Context};

use super::{
    Runtime, calendar, date_format,
    http::{GuestArray, char_array, units},
};

pub(super) use crate::runtime_cli::archive::Handle;
pub(super) type Shared = Arc<Mutex<Rules>>;
const DAY_MILLIS: i64 = 86_400_000;
const TRANSITION_START: i64 = -2_208_988_800_000;
const FUTURE_CYCLE: i64 = 200 * 365 * DAY_MILLIS;

#[derive(Clone)]
pub(super) struct Rules {
    id: Vec<u16>,
    pub(super) zone: TimeZone,
    pub(super) adjustment: i32,
    // The profile and host may use different releases of the IANA database.
    profile_raw: Option<i32>,
    profile_id: Option<&'static str>,
    simple: Option<Box<simple::Simple>>,
}

impl Rules {
    pub(super) fn id(&self) -> &[u16] {
        &self.id
    }

    fn new(id: &str, zone: TimeZone) -> Self {
        Self {
            id: id.encode_utf16().collect(),
            zone,
            adjustment: 0,
            profile_raw: None,
            profile_id: None,
            simple: None,
        }
    }

    pub(super) fn from_date_zone(zone: date_format::DateZone) -> Self {
        let id = zone
            .fixed_name
            .as_deref()
            .or_else(|| zone.zone.iana_name())
            .map(str::to_owned)
            .unwrap_or_else(|| custom_id(zone.zone.to_offset(Timestamp::now()).seconds(), false));
        Self::new(&id, zone.zone)
    }

    pub(super) fn date_zone(&self) -> date_format::DateZone {
        let name = String::from_utf16_lossy(&self.id);
        let fixed_name = (name.starts_with("GMT+") || name.starts_with("GMT-")).then_some(name);
        let zone = if self.adjustment != 0 && self.zone.to_fixed_offset().is_ok() {
            Offset::from_seconds(self.raw_offset() / 1000)
                .map_or_else(|_| self.zone.clone(), |offset| offset.to_time_zone())
        } else {
            self.zone.clone()
        };
        date_format::DateZone { zone, fixed_name }
    }

    fn offset_info(&self, time: Timestamp) -> (i64, i64) {
        let total = i64::from(self.zone.to_offset(time).seconds()) * 1000;
        let ordinary = calendar::standard_offset(&self.zone, time);
        // Java models Irish winter time as standard time.
        let raw = if matches!(self.zone.iana_name(), Some("Europe/Dublin" | "Eire")) {
            let next = self
                .zone
                .following(time)
                .next()
                .map(|next| i64::from(next.offset().seconds()) * 1000);
            total.min(ordinary).min(next.unwrap_or(total))
        } else {
            ordinary
        };
        (raw, total - raw)
    }

    pub(super) fn raw_at(&self, instant: Timestamp) -> i64 {
        self.offset_info(instant).0 + i64::from(self.adjustment)
    }

    pub(super) fn raw_offset(&self) -> i32 {
        self.profile_raw
            .unwrap_or_else(|| self.offset_info(Timestamp::now()).0 as i32)
            .wrapping_add(self.adjustment)
    }

    pub(super) fn is_simple(&self) -> bool {
        self.simple.is_some()
    }

    pub(super) fn offsets(&self, time: i64) -> [i64; 2] {
        if let Some(simple) = &self.simple {
            let raw = self.raw_offset();
            return [i64::from(raw), simple.daylight(time, raw)];
        }
        let time = time.wrapping_sub(i64::from(self.adjustment));
        if time < TRANSITION_START {
            return [i64::from(self.raw_offset()), 0];
        }
        let (raw, dst) = self.offset_info(calendar::timestamp(time));
        [raw + i64::from(self.adjustment), dst]
    }

    pub(super) fn savings(&self) -> i32 {
        if let Some(simple) = &self.simple {
            return simple.savings();
        }
        let time = calendar::timestamp(Timestamp::now().as_millisecond() + FUTURE_CYCLE);
        self.zone
            .following(time)
            .take(4)
            .map(|transition| self.offset_info(transition.timestamp()).1.abs())
            .max()
            .unwrap_or(0) as i32
    }

    // Parsing an explicit daylight name may require a zone's last
    // historical saving even if its current rules no longer use DST.
    pub(super) fn named_daylight_savings(&self) -> Option<i64> {
        let savings = self.savings();
        if savings != 0 {
            return Some(i64::from(savings));
        }
        self.zone.preceding(Timestamp::now())
            .filter(|transition| transition.dst().is_dst())
            .map(|transition| self.offset_info(transition.timestamp()).1)
            .find(|&offset| offset != 0)
    }

    fn observes(&self) -> bool {
        let now = Timestamp::now().as_millisecond();
        let effective = calendar::timestamp(now.wrapping_sub(i64::from(self.adjustment)));
        self.savings() != 0
            || self.offset_info(effective).1 != 0
            || self
                .zone
                .following(effective)
                .take(64)
                .any(|transition| self.offset_info(transition.timestamp()).1 != 0)
    }

    pub(super) fn same_rules(&self, other: &Self) -> bool {
        if self.raw_offset() != other.raw_offset() {
            return false;
        }
        if let Some(simple) = &self.simple {
            return other.simple.as_ref().is_some_and(|rhs| simple.same(rhs));
        }
        if other.is_simple() {
            return self.savings() == 0 && other.savings() == 0;
        }
        if self.zone == other.zone {
            return true;
        }
        let start = calendar::timestamp(TRANSITION_START);
        self.offset_info(start) == other.offset_info(start)
            && self
                .zone
                .following(start)
                .take(500)
                .map(|transition| {
                    (
                        transition.timestamp(),
                        self.offset_info(transition.timestamp()),
                    )
                })
                .eq(other.zone.following(start).take(500).map(|transition| {
                    (
                        transition.timestamp(),
                        other.offset_info(transition.timestamp()),
                    )
                }))
    }

    pub(super) fn same_zone(&self, other: &Self) -> bool {
        self.id == other.id && self.same_rules(other)
    }
}

pub(super) fn shared(zone: date_format::DateZone) -> Shared {
    Arc::new(Mutex::new(Rules::from_date_zone(zone)))
}

pub(super) fn state<T>(caller: &Caller<'_, T>, handle: &Handle) -> Result<Shared> {
    crate::runtime_cli::archive::host_ref_opt::<Shared, _>(caller, &handle)?
        .cloned()
        .context("invalid Java time zone handle")
}

pub(super) fn lookup(id: &str) -> Rules {
    if let Some(offset) = date_format::fixed_offset(id) {
        let normalized = custom_id(offset.seconds(), id.starts_with("GMT-"));
        return Rules::new(&normalized, offset.to_time_zone());
    }
    let zone = match id {
        "EST" => Offset::from_seconds(-5 * 3600)
            .ok()
            .map(Offset::to_time_zone),
        "MST" => Offset::from_seconds(-7 * 3600)
            .ok()
            .map(Offset::to_time_zone),
        "HST" => Offset::from_seconds(-10 * 3600)
            .ok()
            .map(Offset::to_time_zone),
        _ => region_rules(short_id(id).unwrap_or(id)),
    };
    zone.map_or_else(
        || Rules::new("GMT", TimeZone::UTC),
        |zone| Rules::new(id, zone),
    )
}

fn custom_id(seconds: i32, negative_zero: bool) -> String {
    let sign = if seconds < 0 || negative_zero {
        '-'
    } else {
        '+'
    };
    let minutes = seconds.unsigned_abs() / 60;
    format!("GMT{sign}{:02}:{:02}", minutes / 60, minutes % 60)
}

fn short_id(id: &str) -> Option<&'static str> {
    Some(match id {
        "ACT" => "Australia/Darwin",
        "AET" => "Australia/Sydney",
        "AGT" => "America/Argentina/Buenos_Aires",
        "ART" => "Africa/Cairo",
        "AST" => "America/Anchorage",
        "BET" => "America/Sao_Paulo",
        "BST" => "Asia/Dhaka",
        "CAT" => "Africa/Harare",
        "CNT" => "America/St_Johns",
        "CST" => "America/Chicago",
        "CTT" => "Asia/Shanghai",
        "EAT" => "Africa/Addis_Ababa",
        "ECT" => "Europe/Paris",
        "IET" => "America/Indiana/Indianapolis",
        "IST" => "Asia/Kolkata",
        "JST" => "Asia/Tokyo",
        "MIT" => "Pacific/Apia",
        "NET" => "Asia/Yerevan",
        "NST" => "Pacific/Auckland",
        "PLT" => "Asia/Karachi",
        "PNT" => "America/Phoenix",
        "PRT" => "America/Puerto_Rico",
        "PST" => "America/Los_Angeles",
        "SST" => "Pacific/Guadalcanal",
        "VST" => "Asia/Ho_Chi_Minh",
        _ => return None,
    })
}

fn get_default(runtime: &mut Runtime) -> Rules {
    if let Some(default) = &runtime.legacy_time_zone_default {
        return default.lock_unpoisoned().clone();
    }
    let configured = runtime
        .properties
        .get("user.timezone")
        .or_else(|| runtime.environment.get("TZ"));
    let date_zone = date_format::system_zone(runtime);
    let mut rules = Rules::from_date_zone(date_zone);
    if let Some(configured) = configured {
        let named = lookup(configured);
        if named.id != [b'G' as u16, b'M' as u16, b'T' as u16] || configured == "GMT" {
            rules = named;
        }
    }
    runtime.legacy_time_zone_default = Some(Arc::new(Mutex::new(rules.clone())));
    rules
}

// tools/zone-ids.py records the legacy raw offset separately from the
// region's offset at a particular instant. The latter can include DST.
struct ZoneEntry {
    id: &'static str,
    alias: bool,
    raw: i32,
}

fn profile(release: i32) -> &'static [ZoneEntry] {
    use std::sync::OnceLock;
    static PROFILES: [OnceLock<Vec<ZoneEntry>>; 5] = [const { OnceLock::new() }; 5];
    let Some(index) = [8, 11, 17, 21, 25].iter().position(|v| *v == release) else {
        return &[];
    };
    PROFILES[index].get_or_init(|| {
        let release = release.to_string();
        let mut entries = Vec::new();
        for row in include_str!("../../runtime_data/zone-ids.txt").lines() {
            let mut fields = row.split_ascii_whitespace();
            let alias = fields.next() == Some("alias");
            let raw = fields.next().unwrap().parse().expect("zone offset");
            if fields.next().unwrap().split(',').any(|v| v == release) {
                entries.extend(fields.map(|id| ZoneEntry { id, alias, raw }));
            }
        }
        entries.sort_unstable_by_key(|entry| entry.id);
        entries
    })
}

// Resolve guest TimeZone IDs against the selected JDK's display-name table.
// Custom IDs do not participate in SimpleDateFormat's named-zone search.
pub(super) fn named_id(id: &[u16], release: i32) -> Option<&'static str> {
    let zones = profile(release);
    let index = zones
        .binary_search_by(|entry| entry.id.encode_utf16().cmp(id.iter().copied()))
        .ok()?;
    Some(zones[index].id)
}

pub(super) fn default_id(runtime: &mut Runtime, release: i32) -> Option<&'static str> {
    named_id(get_default(runtime).id(), release)
}

pub(super) fn available_ids(release: i32, mode: i32, offset: i32) -> Vec<Vec<u16>> {
    let entries = profile(release);
    let mut ids: Vec<_> = entries
        .iter()
        .filter(|entry| match mode {
            abi::REGION_IDS => !entry.alias,
            abi::BY_RAW_OFFSET => entry.raw == offset,
            _ => !entry.alias,
        })
        .collect();
    // The unfiltered legacy array appends short IDs after the regions.
    // Offset queries instead sort aliases and regions together.
    if mode == abi::ALL_IDS {
        ids.extend(entries.iter().filter(|entry| entry.alias));
    }
    ids.into_iter()
        .map(|entry| entry.id.encode_utf16().collect())
        .collect()
}

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    simple::link(linker)?;
    linker.func_wrap(
        MODULE,
        Import::ZoneInfoText.name(),
        |mut caller: Caller<'_, T>, handle: Handle, release: i32, chars: GuestArray| {
            let zone = state(&caller, &handle)?;
            let zone = zone.lock_unpoisoned();
            let id = String::from_utf16_lossy(&zone.id);
            let raw = zone.raw_offset();
            let key = format!("zone/{}", zone.profile_id.unwrap_or(&id));
            let details = super::locale::description_data(release, [""; 4], &key)?
                .unwrap_or("dstSavings=0,useDaylight=false,transitions=0,lastRule=null]")
                .replace("{offset}", &raw.to_string()).replace("{id}", &id);
            let text = format!("sun.util.calendar.ZoneInfo[id=\"{id}\",offset={raw},{details}");
            char_array(&mut caller, &chars, text.encode_utf16())
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::LegacyZoneOffsetName.name(),
        |mut caller: Caller<'_, T>, chars: GuestArray, offset: i32| {
            let name = custom_id(offset / 60_000 * 60, false);
            char_array(&mut caller, &chars, name.encode_utf16())
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::LegacyZoneIds.name(),
        |mut caller: Caller<'_, T>,
         release: i32,
         mode: i32,
         offset: i32,
         chars: GuestArray,
         array: GuestArray,
         string: Rooted<wasmtime::StructRef>| {
            super::command_line::strings(
                &mut caller,
                chars,
                array,
                string,
                available_ids(release, mode, offset),
            )
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::LegacyZoneNew.name(),
        move |mut caller: Caller<'_, T>,
              input: GuestArray,
              mode: i32|
              -> Result<(GuestArray, Handle)> {
            let entries = profile(mode >> abi::RELEASE_SHIFT);
            let mode = mode & 0xff;
            let mut value = if mode == abi::DEFAULT {
                get_default(runtime(caller.data_mut()))
            } else {
                let mut text = String::from_utf16_lossy(&units(&mut caller, &input)?);
                if mode == abi::FROM_ZONE_ID {
                    if text == "Z" {
                        text = "UTC".into();
                    } else if text.starts_with(['+', '-']) {
                        text.insert_str(0, "GMT");
                    }
                }
                lookup(&text)
            };
            if !value.is_simple() && value.profile_raw.is_none() && !entries.is_empty() {
                let id = String::from_utf16_lossy(&value.id);
                if let Ok(i) = entries.binary_search_by_key(&id.as_str(), |e| e.id) {
                    value.profile_raw = Some(entries[i].raw);
                    value.profile_id = Some(entries[i].id);
                }
            }
            let id = char_array(&mut caller, &input, value.id.iter().copied())?;
            let handle = ExternRef::new(&mut caller, Arc::new(Mutex::new(value)))?;
            Ok((id, handle))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::LegacyZoneCopy.name(),
        |mut caller: Caller<'_, T>, handle: Handle| {
            let copy = state(&caller, &handle)?.lock_unpoisoned().clone();
            ExternRef::new(&mut caller, Arc::new(Mutex::new(copy)))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::LegacyZoneSetDefault.name(),
        move |mut caller: Caller<'_, T>, handle: Option<Handle>, release: i32| -> Result<()> {
            let value = handle
                .map(|handle| -> Result<_> {
                    let zone = state(&caller, &handle)?;
                    Ok(if release == 8 {
                        zone
                    } else {
                        let copy = zone.lock_unpoisoned().clone();
                        Arc::new(Mutex::new(copy))
                    })
                })
                .transpose()?;
            runtime(caller.data_mut()).legacy_time_zone_default = value;
            Ok(())
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::LegacyZoneOp.name(),
        |caller: Caller<'_, T>, handle: Handle, operation: i32, value: i64| -> Result<i32> {
            let zone = state(&caller, &handle)?;
            let mut zone = zone.lock_unpoisoned();
            Ok(match operation {
                abi::IS_SIMPLE => i32::from(zone.is_simple()),
                abi::SIMPLE_HASH => zone.simple.as_ref().context("expected SimpleTimeZone")?.hash(&zone, value),
                abi::RAW => zone.raw_offset(),
                abi::SET_RAW => {
                    let raw = zone.raw_offset().wrapping_sub(zone.adjustment);
                    zone.adjustment = (value as i32).wrapping_sub(raw);
                    0
                }
                abi::OFFSET => {
                    let [raw, dst] = zone.offsets(value);
                    (raw + dst) as i32
                }
                abi::USES_DAYLIGHT => i32::from(zone.savings() != 0),
                abi::OBSERVES_DAYLIGHT => i32::from(zone.observes()),
                abi::IN_DAYLIGHT => i32::from(zone.offsets(value)[1] != 0),
                abi::SAVINGS => zone.savings(),
                _ => 0,
            })
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::LegacyZoneId.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         input: GuestArray,
         convert: i32|
         -> Result<GuestArray> {
            let zone = state(&caller, &handle)?;
            let mut zone = zone.lock_unpoisoned();
            if convert != 0 {
                let id = String::from_utf16_lossy(&zone.id);
                let id = match id.as_str() {
                    "EST" => "-05:00",
                    "MST" => "-07:00",
                    "HST" => "-10:00",
                    _ => short_id(&id).unwrap_or(&id),
                };
                char_array(&mut caller, &input, id.encode_utf16())
            } else {
                zone.id = units(&mut caller, &input)?;
                Ok(input)
            }
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::LegacyZoneCompare.name(),
        |caller: Caller<'_, T>, first: Handle, second: Handle, compare_id: i32| -> Result<i32> {
            let first = state(&caller, &first)?.lock_unpoisoned().clone();
            let second = state(&caller, &second)?.lock_unpoisoned().clone();
            Ok(i32::from(
                (compare_id == 0 || first.id == second.id) && first.same_rules(&second),
            ))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::LegacyZoneLocalOffset.name(),
        |caller: Caller<'_, T>,
         handle: Handle,
         era: i32,
         year: i32,
         month: i32,
         day: i32,
         weekday: i32,
         millis: i32|
         -> Result<(i32, i32)> {
            let year = match era {
                0 => i64::from(1_i32.wrapping_sub(year)),
                1 => i64::from(year),
                _ => return Ok((0, 1)),
            };
            let zone = state(&caller, &handle)?;
            let zone = zone.lock_unpoisoned();
            let raw = if zone.is_simple() {
                zone.raw_offset()
            } else {
                zone.raw_offset().wrapping_sub(zone.adjustment)
            };
            let year = match year {
                y if zone.is_simple() && y >= 292278994 => 2800 + y % 2800,
                y if zone.is_simple() && y <= -292269054 => y.rem_euclid(28),
                y => y,
            };
            if !(0..12).contains(&month)
                || !(1..=7).contains(&weekday)
                || !(0..DAY_MILLIS as i32).contains(&millis)
            {
                return Ok((0, 1));
            }
            let month = i64::from(month + 1);
            let instant = |gregorian| {
                calendar::civil::on_calendar(year, month, i64::from(day), gregorian)
                    .wrapping_mul(DAY_MILLIS)
                    .wrapping_add(i64::from(millis))
                    .wrapping_sub(i64::from(raw))
            };
            let gregorian = !zone.is_simple() || instant(true) >= calendar::civil::CUTOVER * DAY_MILLIS;
            if !(1..=calendar::civil::month_length(year, month, gregorian) as i32).contains(&day) {
                return Ok((0, 1));
            }
            if era == 0 && zone.is_simple() {
                return Ok((raw, 0));
            }
            let instant = instant(gregorian);
            let [raw, dst] = zone.offsets(instant);
            Ok(((raw + dst) as i32, 0))
        },
    )?;
    Ok(())
}
