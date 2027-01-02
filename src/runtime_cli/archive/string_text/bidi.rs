//! Resolve UTF-16 once per paragraph. Java exposes runs in logical order.
use super::*;
use std::fmt::Write;
use unicode_bidi::{BidiClass::*, Level, bidi_class, utf16::ParagraphBidiInfo};
use unjw::wasm::archive_runtime::bidi as op;
use wasmtime::ExternRef;

use crate::runtime_cli::archive::Handle;

use unjw::java::bidi::{apply_embeddings, base_level, line_levels, resolve};

struct Layout {
    text: Vec<u16>,
    levels: Vec<u8>,
    starts: Vec<usize>,
    base: u8,
    direction: i32,
}

impl Layout {
    fn paragraph(text: Vec<u16>, flags: i32, embeddings: Option<Vec<u8>>) -> Self {
        let base = base_level(&text, flags);
        let mut levels = resolve(&text, base);
        if let Some(embeddings) = embeddings {
            apply_embeddings(&text, base, &embeddings, &mut levels);
        }
        Self::new(text, levels, base)
    }
    fn new(text: Vec<u16>, levels: Vec<u8>, base: u8) -> Self {
        let direction = if levels.iter().all(|&n| n == base) {
            i32::from(base & 1)
        } else {
            2
        };
        let mut starts = if text.is_empty() { vec![] } else { vec![0] };
        starts.extend(
            levels
                .windows(2)
                .enumerate()
                .filter_map(|(i, p)| (p[0] != p[1]).then_some(i + 1)),
        );
        Self {
            text,
            levels,
            starts,
            base,
            direction,
        }
    }
    fn line(&self, start: i32, end: i32) -> Option<Self> {
        let range = start as usize..end as usize;
        if range.is_empty() {
            return None;
        }
        let text = self.text.get(range.clone())?.to_vec();
        let mut levels = self.levels[range].to_vec();
        let base = line_levels(&text, &mut levels, self.base);
        Some(Self::new(text, levels, base))
    }
    fn query(&self, op: i32, index: i32) -> i32 {
        let i = index as usize;
        let len = self.text.len() as i32;
        let runs = self.starts.len();
        let level = |i| self.levels.get(i).copied().unwrap_or(self.base) as i32;
        match op {
            op::LENGTH => len,
            op::BASE => self.base as i32,
            op::DIRECTION => self.direction,
            op::LEVEL => level(i),
            op::RUNS => runs as i32,
            op::RUN_START if runs == 1 => 0,
            op::RUN_START if i == runs => len,
            op::RUN_START => self.starts.get(i).map_or(-1, |&n| n as i32),
            op::RUN_LIMIT if runs == 1 || i.checked_add(1) == Some(runs) => len,
            op::RUN_LIMIT if i < runs => self.starts[i + 1] as i32,
            op::RUN_LEVEL => self.starts.get(i).map_or(self.base as i32, |&i| level(i)),
            _ => -1,
        }
    }
    fn display(&self) -> Vec<u16> {
        let mut s = format!(
            "jdk.internal.icu.text.BidiBase[dir: {} baselevel: {} length: {} runs: [",
            self.direction,
            self.base,
            self.text.len()
        );
        for (i, n) in self.levels.iter().enumerate() {
            if i > 0 {
                s.push(' ');
            }
            write!(s, "{n}").unwrap();
        }
        s.push_str("] text: [");
        for (i, c) in self.text.iter().enumerate() {
            if i > 0 {
                s.push(' ');
            }
            write!(s, "0x{c:x}").unwrap();
        }
        s.push_str("]]");
        s.encode_utf16().collect()
    }
}
fn layout<'a, T>(caller: &'a Caller<'_, T>, handle: &'a Handle) -> Result<&'a Layout> {
    crate::runtime_cli::archive::host_ref(caller, &handle, "invalid Bidi handle")
}
pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::BidiCreate.name(),
        |mut caller: Caller<'_, T>,
         input: GuestArray,
         start: i32,
         emb: Option<GuestArray>,
         offset: i32,
         len: i32,
         flags: i32|
         -> Result<Option<Handle>> {
            if start < 0 || len < 0 || start as u32 + len as u32 > input.len(&caller)? {
                return Ok(None);
            }
            let embeddings = if let Some(array) = emb {
                if offset < 0 || offset as u32 + len as u32 > array.len(&caller)? {
                    return Ok(None);
                }
                let mut bytes = vec![0; len as usize];
                array.copy_i8_range_to_slice(&mut caller, offset as u32, &mut bytes)?;
                Some(bytes)
            } else {
                None
            };
            let mut text = vec![0; len as usize];
            input.copy_i16_range_to_slice(&mut caller, start as u32, &mut text)?;
            Ok(Some(ExternRef::new(
                &mut caller,
                Layout::paragraph(text, flags, embeddings),
            )?))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::BidiLine.name(),
        |mut caller: Caller<'_, T>, handle: Handle, start: i32, end: i32| {
            layout(&caller, &handle)?
                .line(start, end)
                .map(|line| ExternRef::new(&mut caller, line))
                .transpose()
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::BidiQuery.name(),
        |caller: Caller<'_, T>, handle: Handle, op: i32, index: i32| -> Result<i32> {
            Ok(layout(&caller, &handle)?.query(op, index))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::BidiText.name(),
        |mut caller: Caller<'_, T>, handle: Handle, template: GuestArray| {
            let text = layout(&caller, &handle)?.display();
            char_array(&mut caller, &template, text)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::BidiRequires.name(),
        |mut caller: Caller<'_, T>, input: GuestArray, start: i32, end: i32| -> Result<i32> {
            if start < 0 || end < start || end as u32 > input.len(&caller)? {
                return Ok(-1);
            }
            let mut text = vec![0; (end - start) as usize];
            input.copy_i16_range_to_slice(&mut caller, start as u32, &mut text)?;
            Ok(char::decode_utf16(text)
                .flatten()
                .any(|c| matches!(bidi_class(c), R | AL | RLE | RLO | AN)) as i32)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::BidiReorder.name(),
        |mut caller: Caller<'_, T>,
         levels: GuestArray,
         start: u32,
         objects: GuestArray,
         offset: u32,
         count: i32|
         -> Result<i32> {
            let size = objects.len(&caller)?;
            if start >= levels.len(&caller)?
                || offset >= size
                || count < 0
                || count as u32 > size - offset
            {
                return Ok(1);
            }
            if count as u32 > levels.len(&caller)? - start {
                return Ok(2);
            }
            if count == 0 {
                return Ok(0);
            }
            let mut bytes = vec![0; count as usize];
            levels.copy_i8_range_to_slice(&mut caller, start, &mut bytes)?;
            let Ok(levels) = bytes
                .into_iter()
                .map(Level::new)
                .collect::<Result<Vec<_>, _>>()
            else {
                return Ok(1);
            };
            let order = ParagraphBidiInfo::reorder_visual(&levels);
            let mut values = (0..count as u32)
                .map(|i| objects.get(&caller, offset + i))
                .collect::<Result<Vec<_>>>()?;
            wasmtime::Val::ensure_all_rooted(&mut caller, &mut values)?;
            for (i, index) in order.into_iter().enumerate() {
                objects.set(&mut caller, offset + i as u32, values[index])?;
            }
            Ok(0)
        },
    )?;
    Ok(())
}
