//! Measure live input vector capacities only. The VM workspace, Arc, guest
//! array, allocator bookkeeping and Wasmtime's possible alignment copy are
//! separate costs. No process-wide allocator instrumentation is needed.
use super::*;
use std::cell::Cell;
use wasmtime::{ArrayType, Collector, Config, Engine, FieldType, Mutability, StorageType, Store};

thread_local! {
    static SWAP: Cell<usize> = const { Cell::new(0) };
}

fn wide_bytes(units: &Vec<u16>) -> usize {
    units.capacity() * size_of::<u16>()
}

fn live(input: &Input) -> (usize, usize) {
    let (wide, narrow) = match input {
        Input::Latin1(bytes) => (0, bytes.capacity()),
        Input::Utf16(units, bytes) => (wide_bytes(units), bytes.as_ref().map_or(0, Vec::capacity)),
    };
    (
        usize::from(wide > 0) + usize::from(narrow > 0),
        wide + narrow,
    )
}

pub(super) fn before_swap(units: &Vec<u16>, narrow: &Input) {
    SWAP.set(wide_bytes(units) + live(narrow).1);
}

#[test]
fn input_vector_peaks() -> Result<()> {
    for collector in [Collector::Auto, Collector::DeferredReferenceCounting] {
        let engine = Engine::new(Config::new().wasm_gc(true).collector(collector))?;
        let mut store = Store::new(&engine, ());
        let ty = ArrayType::new(&engine, FieldType::new(Mutability::Var, StorageType::I16));
        let allocator = ArrayRefPre::new(&mut store, ty);
        for n in [0usize, 32, 4096, 65535, 65536, 65537] {
            for (case, pos) in [
                ("latin", None),
                ("first", Some(0)),
                ("last", n.checked_sub(1)),
            ] {
                let mut text = vec![0xff; n];
                if let Some(pos) = pos
                    && n != 0
                {
                    text[pos] = 0x732b;
                }
                let array = ArrayRef::new_from_i16_slice(&mut store, &allocator, &text)?;
                let copy = units(&mut store, &array)?;
                assert_eq!(copy, text);
                if n > MAX_CACHED_UNITS {
                    assert_eq!(wide_bytes(&copy), n * 2);
                    println!("{case} {n} temporary={} retained=0", wide_bytes(&copy));
                    continue;
                }
                // Compare the old two-stage preparation with the actual
                // checked slice used on the first ASCII search.
                let mut staged = Input::Utf16(copy, None);
                SWAP.set(0);
                staged.prepare();
                let staged_peak = SWAP.get().max(live(&staged).1);
                let mut direct =
                    array.with_i16_range(&mut store, 0, n, |slice| Input::cached(slice, true))?;
                assert_eq!(direct.bytes(), staged.bytes());
                let (buffers, bytes) = live(&direct);
                let expected = if pos.is_none() { n } else { 3 * n };
                assert_eq!(bytes, expected);
                assert_eq!(staged_peak, 3 * n);
                assert_eq!(
                    buffers,
                    usize::from(n > 0) * (1 + usize::from(pos.is_some()))
                );
                let ptr = direct.bytes().as_ptr();
                direct.prepare();
                assert_eq!(ptr, direct.bytes().as_ptr());
                assert_eq!(live(&direct), (buffers, bytes));
                let mut output = Vec::new();
                assert!(direct.view().append_range(0..n, &mut output));
                assert_eq!(output, text);
                println!(
                    "{case} {n} staged_peak={staged_peak} direct_peak={bytes} buffers={buffers}"
                );
            }
        }
    }
    Ok(())
}

#[test]
fn compact_input_checks_both_widths_across_chunks() -> Result<()> {
    let engine = Engine::new(Config::new().wasm_gc(true))?;
    let mut store = Store::new(&engine, ());
    let pre = |kind| ArrayType::new(&engine, FieldType::new(Mutability::Var, kind));
    let narrow = ArrayRefPre::new(&mut store, pre(StorageType::I8));
    let wide = ArrayRefPre::new(&mut store, pre(StorageType::I16));
    let plan =
        abi::compact::compile(&"(?:A|AA):[0-9]+".encode_utf16().collect::<Vec<_>>()).unwrap();
    for n in [
        0,
        2,
        3,
        MATCH_CHUNK - 1,
        MATCH_CHUNK,
        MATCH_CHUNK + 1,
        MATCH_CHUNK * 2 + 1,
    ] {
        let mut bytes = b"A:".to_vec();
        bytes.resize(n, b'7');
        for last in [b'7', 0, 0x80, 0xff] {
            if n > 2 {
                bytes[n - 1] = last;
            }
            let units: Vec<_> = bytes.iter().copied().map(u16::from).collect();
            let expected = n > 2 && last == b'7';
            let a = ArrayRef::new_from_i8_slice(&mut store, &narrow, &bytes)?;
            let b = ArrayRef::new_from_i16_slice(&mut store, &wide, &units)?;
            for input in [a, b] {
                assert_eq!(compact_input(&mut store, &input, plan)?, expected);
                assert!(scan_string(&mut store, &input, n + 1, |_, _| true).is_err());
            }
        }
    }
    let mut units = vec![u16::from(b'1'); MATCH_CHUNK + 1];
    units[..2].copy_from_slice(&[65, 58]);
    units[MATCH_CHUNK] = 0xd831;
    let input = ArrayRef::new_from_i16_slice(&mut store, &wide, &units)?;
    assert!(!compact_input(&mut store, &input, plan)?);
    let other = ArrayRefPre::new(
        &mut store,
        pre(StorageType::ValType(wasmtime::ValType::I32)),
    );
    let ints = ArrayRef::new(&mut store, &other, &Val::I32(0), 3)?;
    assert!(scan_string(&mut store, &ints, 3, |_, _| true).is_err());
    assert!(input.with_i8_range(&mut store, 0, 1, |_| ()).is_err());
    let raw: Vec<_> = units.iter().flat_map(|u| u.to_le_bytes()).collect();
    let mut parts = 0;
    assert!(!scan_unaligned(&raw, |part, first| {
        parts += 1;
        let Text::Utf16(slice) = part else { panic!() };
        if first {
            abi::compact::matches(plan, slice)
        } else {
            abi::compact::matches_tail(plan[0], slice)
        }
    }));
    assert_eq!(parts, 2);
    Ok(())
}
