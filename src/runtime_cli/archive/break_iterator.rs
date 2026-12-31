//! Text boundaries are calculated over UTF-16 with the archive's JDK rules.

mod dictionary;
pub(super) use unjw::java::grapheme;
pub(super) mod rules;
mod window;

use unjw::wasm::archive_runtime::{Import, MODULE, break_iterator as abi};
use wasmtime::{
    Caller, ExternRef, Linker, Result, Rooted, StructRef, bail, ensure, error::Context,
};

use super::{
    http::{GuestArray, char_array, units},
    locale,
    string_case::{point_at, release_index},
};
use dictionary::Dictionary;
use grapheme::Grapheme;
use rules::Rules;

use crate::runtime_cli::archive::Handle;

struct Boundaries {
    positions: Vec<i32>,
    grapheme: bool,
    checksum: i64,
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(MODULE, Import::BreakWindow.name(), window::navigate::<T>)?;
    linker.func_wrap(MODULE, Import::BreakScan.name(), scan::<T>)?;
    linker.func_wrap(
        MODULE,
        Import::BreakMove.name(),
        |caller: Caller<'_, T>, handle: Handle, operation: i32, current: i32, input: i32| {
            boundaries(&caller, &handle)?.navigate(operation, current, input)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::BreakChecksum.name(),
        |caller: Caller<'_, T>, handle: Handle| Ok(boundaries(&caller, &handle)?.checksum),
    )?;
    linker.func_wrap(
        MODULE,
        Import::BreakDescription.name(),
        |mut caller: Caller<'_, T>, handle: Handle, template: GuestArray| {
            let checksum = boundaries(&caller, &handle)?.checksum;
            let text: Vec<_> = format!("[checksum=0x{checksum:x}]")
                .encode_utf16()
                .collect();
            char_array(&mut caller, &template, text)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::BreakEqual.name(),
        |caller: Caller<'_, T>, left: Handle, right: Handle| {
            let left = boundaries(&caller, &left)?;
            let right = boundaries(&caller, &right)?;
            Ok(i32::from(
                left.grapheme == right.grapheme
                    && left.checksum == right.checksum
                    && (!left.grapheme || left.positions == right.positions),
            ))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::BreakLocales.name(),
        locale::break_locales::<T>,
    )?;
    Ok(())
}

fn boundaries<'a, T>(caller: &'a Caller<'_, T>, handle: &'a Handle) -> Result<&'a Boundaries> {
    crate::runtime_cli::archive::host_ref(caller, &handle, "invalid break iterator state")
}

fn scan<T>(
    mut caller: Caller<'_, T>,
    chars: GuestArray,
    locale: Rooted<StructRef>,
    kind: i32,
    release: i32,
    from: i32,
    end: i32,
    offset: i32,
) -> Result<Handle> {
    ensure!(
        (abi::CHARACTER..=abi::SENTENCE).contains(&kind),
        "unknown break iterator kind"
    );
    let text = units(&mut caller, &chars)?;
    let selected = text
        .get(from as usize..end as usize)
        .context("invalid break iterator UTF-16 range")?;
    let thai =
        matches!(kind, abi::WORD | abi::LINE) && locale::language(&mut caller, &locale)? == "th"
            && dictionary::available();
    let data = Boundaries::new(selected, kind, release, offset, thai)?;
    ExternRef::new(&mut caller, data)
}

impl Boundaries {
    fn new(text: &[u16], kind: i32, release: i32, offset: i32, thai: bool) -> Result<Self> {
        Self::segment(text, kind, release, offset, thai, true)
    }

    fn segment(
        text: &[u16],
        kind: i32,
        release: i32,
        offset: i32,
        thai: bool,
        complete: bool,
    ) -> Result<Self> {
        let version = release_index(release)?;
        let grapheme = kind == abi::CHARACTER && release >= 21;
        // All offsets are indices into a Java char array. Store them at Java
        // width throughout segmentation, including the dictionary backtracking path.
        let mut positions = vec![0_i32];
        let checksum = if grapheme {
            let rules = Grapheme::new(release);
            positions.extend(rules.boundaries(text).map(|i| i as i32));
            i64::from(positions.iter().fold(1_i32, |hash, &position| {
                hash.wrapping_mul(31).wrapping_add(offset + position)
            }))
        } else {
            let rules = Rules::load(version, kind, thai);
            let mut dictionary = thai.then(Dictionary::load);
            let mut start = 0;
            while start < text.len() {
                let (end, words, stopped) = rules.scan(text, start, kind == abi::LINE);
                if !complete && !stopped {
                    break;
                }
                if let Some(dictionary) = &mut dictionary
                    && words > 1
                    && end - start > 1
                {
                    dictionary.subdivide(&rules, text, start, end, &mut positions);
                } else {
                    positions.push(end as i32);
                }
                start = end;
            }
            rules.checksum
        };
        positions.dedup();
        if offset != 0 {
            for position in &mut positions {
                *position += offset;
            }
        }
        positions.shrink_to_fit();
        Ok(Self {
            positions,
            grapheme,
            checksum,
        })
    }

    fn navigate(&self, operation: i32, current: i32, input: i32) -> Result<(i32, i32)> {
        let begin = self.positions[0];
        let end = *self.positions.last().unwrap();
        if matches!(operation, abi::FOLLOWING | abi::PRECEDING | abi::BOUNDARY)
            && !(begin..=end).contains(&input)
        {
            return Ok((abi::INVALID, current));
        }
        let index = match operation {
            abi::FIRST => 0,
            abi::LAST => self.positions.len() as i64 - 1,
            abi::STEP => {
                let before =
                    self.positions
                        .partition_point(|&position| position < current) as i64;
                if self.grapheme {
                    return Ok(self.at(i64::from((before as i32).wrapping_add(input))));
                }
                let located = self.positions.get(before as usize) == Some(&current);
                before + i64::from(input) - i64::from(input > 0 && !located)
            }
            // Unlike stepping past an endpoint, an unsuccessful offset
            // lookup leaves the previous boundary selected.
            abi::FOLLOWING if input == end => return Ok((abi::DONE, current)),
            abi::PRECEDING if input == begin => return Ok((abi::DONE, current)),
            abi::FOLLOWING => {
                self.positions
                    .partition_point(|&position| position <= input) as i64
            }
            abi::PRECEDING => {
                self.positions.partition_point(|&position| position < input) as i64 - 1
            }
            abi::BOUNDARY => {
                let found = self.positions.binary_search(&input);
                let yes = i32::from(found.is_ok());
                if self.grapheme || input == begin {
                    return Ok((yes, current));
                }
                let index = found.unwrap_or_else(|nearest| nearest);
                return Ok((yes, self.positions[index]));
            }
            abi::RANK => {
                let index = self
                    .positions
                    .partition_point(|&position| position < current);
                return Ok((index as i32, current));
            }
            _ => bail!("unknown boundary navigation operation {operation}"),
        };
        Ok(self.at(index))
    }

    fn at(&self, index: i64) -> (i32, i32) {
        if index < 0 {
            (abi::DONE, self.positions[0])
        } else if let Some(offset) = self.positions.get(index as usize) {
            (*offset, *offset)
        } else {
            (abi::DONE, *self.positions.last().unwrap())
        }
    }
}
