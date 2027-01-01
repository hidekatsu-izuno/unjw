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
                let mut direct = copy_input(&mut store, &array, n, true)?;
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

#[test]
fn packed_matcher_inputs() -> Result<()> {
    let engine = Engine::new(Config::new().wasm_gc(true))?;
    let mut store = Store::new(&engine, ());
    let mut linker = Linker::new(&engine);
    matcher_ops(&mut linker)?;
    let step = linker
        .get(&mut store, MODULE, Import::RegexStep.name())
        .unwrap()
        .into_func()
        .unwrap()
        .typed::<(Handle, Handle, GuestArray, i32, i32), i32>(&store)?;
    let fast = linker
        .get(&mut store, MODULE, Import::RegexFastMatch.name())
        .unwrap()
        .into_func()
        .unwrap()
        .typed::<(Handle, GuestArray, GuestArray, i32), i32>(&store)?;
    let ty = |kind| ArrayType::new(&engine, FieldType::new(Mutability::Var, kind));
    let narrow = ArrayRefPre::new(&mut store, ty(StorageType::I8));
    let wide = ArrayRefPre::new(&mut store, ty(StorageType::I16));
    let ints = ArrayRefPre::new(&mut store, ty(StorageType::ValType(wasmtime::ValType::I32)));
    let groups = ArrayRef::new(&mut store, &ints, &Val::I32(-1), 4)?;

    for (pattern, prefix, suffix, expected) in [
        ("id=([0-9]+)", b'x', &b"id=42"[..], true),
        ("(?iu)(\u{212a})", 0xff, &b"k"[..], true),
        ("(?<=\u{e9})(\u{ff})", 0xe9, &[0xff][..], true),
        ("(\u{ff})\\1", 0, &[0xff, 0xff][..], true),
        ("(\u{ff})\\1", 0, &[0xff, 0xfe][..], false),
    ] {
        let source: Vec<_> = pattern.encode_utf16().collect();
        let program =
            Arc::new(Program::compile(&source, 0, 25).unwrap_or_else(|e| panic!("{}", e.message)));
        let handle = ExternRef::new(&mut store, program.clone())?;
        for len in [32, 4096, 65535, 65536, 65537] {
            let mut bytes = vec![prefix; len - suffix.len()];
            bytes.extend_from_slice(suffix);
            let units: Vec<_> = bytes.iter().copied().map(u16::from).collect();
            let mut reference = Matcher::new(len);
            assert_eq!(
                reference.search(&program, &units, abi::FIND, 0),
                i32::from(expected)
            );
            let a = ArrayRef::new_from_i8_slice(&mut store, &narrow, &bytes)?;
            let b = ArrayRef::new_from_i16_slice(&mut store, &wide, &units)?;
            for (input, narrow) in [(a, true), (b, false)] {
                let state = ExternRef::new(&mut store, Matcher::new(len))?;
                let call = (handle, state, input, abi::STRING_INPUT | abi::FIND, 0);
                assert_eq!(step.call(&mut store, call)?, i32::from(expected));
                let current = state
                    .data_mut(&mut store)?
                    .unwrap()
                    .downcast_mut::<Matcher>()
                    .unwrap();
                current.resolve_ends();
                assert_eq!(current.groups, reference.groups);
                assert_eq!(
                    (current.ends.hit, current.ends.required),
                    (reference.ends.hit, reference.ends.required)
                );
                if len > MAX_CACHED_UNITS {
                    assert!(current.input.is_none());
                } else if narrow {
                    let cached = current.input.as_ref().unwrap();
                    assert_eq!(live(cached), (1, len));
                    assert_eq!(cached.bytes(), bytes);
                }
                assert_eq!(step.call(&mut store, call)?, 0);
            }
        }
    }
    // Warm the ASCII full-match route, then compare both representations
    // including the sentinel that asks Java matching to take over.
    let source: Vec<_> = "id=([0-9]+)".encode_utf16().collect();
    let program =
        Arc::new(Program::compile(&source, 0, 25).unwrap_or_else(|e| panic!("{}", e.message)));
    assert!(
        program
            .ascii
            .as_ref()
            .unwrap()
            .get_fast(ascii::Mode::Full, 1024)
            .is_some()
    );
    let pattern = ExternRef::new(&mut store, program)?;
    for (bytes, status) in [(&b"id=42"[..], 1), (&b"id=X"[..], 0), (&b"id=\xff"[..], -1)] {
        let units: Vec<_> = bytes.iter().copied().map(u16::from).collect();
        let a = ArrayRef::new_from_i8_slice(&mut store, &narrow, bytes)?;
        let b = ArrayRef::new_from_i16_slice(&mut store, &wide, &units)?;
        for input in [a, b] {
            assert_eq!(
                fast.call(&mut store, (pattern, input, groups, abi::MATCHES))?,
                status
            );
            if status == 1 {
                let mut got = [0; 4];
                groups.copy_i32_range_to_slice(&mut store, 0, &mut got)?;
                assert_eq!(got, [0, 5, 3, 5]);
            }
        }
    }
    assert!(copy_input(&mut store, &groups, 4, false).is_err());
    Ok(())
}

#[test]
fn packed_quote_keeps_width() -> Result<()> {
    let engine = Engine::new(Config::new().wasm_gc(true))?;
    let mut store = Store::new(&engine, ());
    let mut linker = Linker::new(&engine);
    quote_op(&mut linker)?;
    let quote = linker
        .get(&mut store, MODULE, Import::RegexQuote.name())
        .unwrap()
        .into_func()
        .unwrap()
        .typed::<(GuestArray, i32), GuestArray>(&store)?;
    let ty = ArrayType::new(&engine, FieldType::new(Mutability::Var, StorageType::I8));
    let narrow = ArrayRefPre::new(&mut store, ty);
    for (op, text, expected) in [
        (
            abi::QUOTE,
            &b"\xff\\E\x80"[..],
            &b"\\Q\xff\\E\\\\E\\Q\x80\\E"[..],
        ),
        (
            abi::QUOTE_REPLACEMENT,
            b"\0\x80$\\\xff",
            b"\0\x80\\$\\\\\xff",
        ),
        (abi::QUOTE_REPLACEMENT, b"\0\x80\xff", b"\0\x80\xff"),
    ] {
        let input = ArrayRef::new_from_i8_slice(&mut store, &narrow, text)?;
        let result = quote.call(&mut store, (input, op))?;
        let mut bytes = vec![0; result.len(&store)? as usize];
        result.copy_to_i8_slice(&mut store, &mut bytes)?;
        assert_eq!(bytes, expected);
        assert_eq!(quote_units(text, op).is_none(), text == expected);
    }
    Ok(())
}

#[test]
fn packed_replacement_inputs() -> Result<()> {
    let engine = Engine::new(Config::new().wasm_gc(true))?;
    let mut store = Store::new(&engine, ());
    let mut linker = Linker::new(&engine);
    matcher_ops(&mut linker)?;
    replace_ops(&mut linker)?;
    let step = linker
        .get(&mut store, MODULE, Import::RegexStep.name())
        .unwrap()
        .into_func()
        .unwrap()
        .typed::<(Handle, Handle, GuestArray, i32, i32), i32>(&store)?;
    let replace = linker
        .get(&mut store, MODULE, Import::RegexReplace.name())
        .unwrap()
        .into_func()
        .unwrap()
        .typed::<(Handle, Handle, GuestArray, Option<GuestArray>, i32), (Option<GuestArray>, i32)>(
            &store,
        )?;
    let ty = |kind| ArrayType::new(&engine, FieldType::new(Mutability::Var, kind));
    let narrow = ArrayRefPre::new(&mut store, ty(StorageType::I8));
    let wide = ArrayRefPre::new(&mut store, ty(StorageType::I16));
    let source: Vec<_> = "(ÿ)".encode_utf16().collect();
    let program =
        Arc::new(Program::compile(&source, 0, 25).unwrap_or_else(|e| panic!("{}", e.message)));
    let handle = ExternRef::new(&mut store, program)?;
    let template: Vec<_> = "猫$1".encode_utf16().collect();
    let replacement = ArrayRef::new_from_i16_slice(&mut store, &wide, &template)?;
    for n in [0, 32, 1024, 4096, 65537] {
        let pad = "é".repeat(n);
        let text = format!("{pad}ÿ\0\u{80}ÿ{pad}");
        let bytes: Vec<_> = text.chars().map(|ch| ch as u8).collect();
        let utf16: Vec<_> = text.encode_utf16().collect();
        let a = ArrayRef::new_from_i8_slice(&mut store, &narrow, &bytes)?;
        let b = ArrayRef::new_from_i16_slice(&mut store, &wide, &utf16)?;
        for input in [a, b] {
            for (op, expected) in [
                (abi::REPLACE_FIRST, format!("{pad}猫ÿ\0\u{80}ÿ{pad}")),
                (abi::REPLACE_ALL, format!("{pad}猫ÿ\0\u{80}猫ÿ{pad}")),
                (abi::APPEND_REPLACEMENT, format!("{pad}猫ÿ")),
            ] {
                for cached in [false, true] {
                    let state = ExternRef::new(&mut store, Matcher::new(utf16.len()))?;
                    if cached || op == abi::APPEND_REPLACEMENT {
                        let mode = if cached { abi::STRING_INPUT } else { 0 };
                        assert_eq!(
                            step.call(&mut store, (handle, state, input, abi::FIND | mode, 0))?,
                            1
                        );
                    }
                    let (out, status) =
                        replace.call(&mut store, (handle, state, input, Some(replacement), op))?;
                    assert_eq!(status, 0);
                    assert_eq!(
                        units(&mut store, &out.unwrap())?,
                        expected.encode_utf16().collect::<Vec<_>>()
                    );
                }
            }
        }
    }
    Ok(())
}

#[test]
fn packed_split_offsets() -> Result<()> {
    let engine = Engine::new(Config::new().wasm_gc(true))?;
    let mut store = Store::new(&engine, ());
    let mut linker = Linker::new(&engine);
    split_op(&mut linker)?;
    let split = linker
        .get(&mut store, MODULE, Import::RegexSplitOffsets.name())
        .unwrap()
        .into_func()
        .unwrap()
        .typed::<(Handle, GuestArray, i32, i32, GuestArray), Option<GuestArray>>(&store)?;
    let ty = |kind| ArrayType::new(&engine, FieldType::new(Mutability::Var, kind));
    let narrow = ArrayRefPre::new(&mut store, ty(StorageType::I8));
    let wide = ArrayRefPre::new(&mut store, ty(StorageType::I16));
    let ints = ArrayRefPre::new(&mut store, ty(StorageType::ValType(wasmtime::ValType::I32)));
    let template = ArrayRef::new(&mut store, &ints, &Val::I32(0), 0)?;
    for (expr, input, limit, delimiters, expected) in [
        (",", "é,ÿ,", 0, 0, Some(&[0, 1, 2, 3][..])),
        (
            "[,:]+",
            "é,:ÿ,",
            -1,
            1,
            Some(&[0, 1, 1, 3, 3, 4, 4, 5, 5, 5][..]),
        ),
        ("(?<=é),", "é,ÿ,", 2, 0, Some(&[0, 1, 2, 4][..])),
        ("ÿ", "éÿ,", -1, 0, Some(&[0, 1, 2, 3][..])),
        ("(é)ÿ+", "aéÿÿb", -1, 1, Some(&[0, 1, 1, 4, 4, 5][..])),
        ("(ÿ)é", "aÿéb", 2, 0, Some(&[0, 1, 3, 4][..])),
        (",", ",,", 0, 0, Some(&[][..])),
        (",", "é,ÿ", 1, 0, None),
        ("猫", "éÿ", 0, 0, None),
    ] {
        let source: Vec<_> = expr.encode_utf16().collect();
        let program =
            Arc::new(Program::compile(&source, 0, 25).unwrap_or_else(|e| panic!("{}", e.message)));
        let handle = ExternRef::new(&mut store, program)?;
        let units: Vec<_> = input.encode_utf16().collect();
        let bytes: Vec<_> = units.iter().map(|&u| u8::try_from(u).unwrap()).collect();
        let a = ArrayRef::new_from_i8_slice(&mut store, &narrow, &bytes)?;
        let b = ArrayRef::new_from_i16_slice(&mut store, &wide, &units)?;
        for array in [a, b] {
            let result = split.call(&mut store, (handle, array, limit, delimiters, template))?;
            let got = if let Some(array) = result {
                let mut buf = vec![0; array.len(&store)? as usize];
                array.copy_i32_range_to_slice(&mut store, 0, &mut buf)?;
                Some(buf)
            } else {
                None
            };
            assert_eq!(got.as_deref(), expected, "{expr} on {input}");
        }
    }
    Ok(())
}

/// Run separately from correctness tests. Compare the former i16-only
/// preparation and packed copies on identical code units in one Store.
#[test]
#[ignore = "relative timings depend on host load"]
fn packed_input_timing() -> Result<()> {
    use std::{hint::black_box, time::Instant};
    let engine = Engine::new(Config::new().wasm_gc(true))?;
    let mut store = Store::new(&engine, ());
    let ty = |kind| ArrayType::new(&engine, FieldType::new(Mutability::Var, kind));
    let narrow = ArrayRefPre::new(&mut store, ty(StorageType::I8));
    let wide = ArrayRefPre::new(&mut store, ty(StorageType::I16));
    for n in [32usize, 4096, 65536] {
        for ch in ['a', 'é', '猫'] {
            let units = vec![ch as u16; n];
            let b = ArrayRef::new_from_i16_slice(&mut store, &wide, &units)?;
            let a = if let Ok(byte) = u8::try_from(ch) {
                Some(ArrayRef::new_from_i8_slice(
                    &mut store,
                    &narrow,
                    &vec![byte; n],
                )?)
            } else {
                None
            };
            let rounds = (262144 / n).max(10);
            let mut timings = [vec![], vec![], vec![]];
            for trial in 0..12 {
                for i in 0..3 {
                    let mode = (trial + i) % 3;
                    if mode == 2 && a.is_none() {
                        continue;
                    }
                    let start = Instant::now();
                    for _ in 0..rounds {
                        let input = match mode {
                            0 => b.with_i16_range(&mut store, 0, n, |s| Input::cached(s, true))?,
                            1 => copy_input(&mut store, &b, n, true)?,
                            _ => copy_input(&mut store, &a.unwrap(), n, true)?,
                        };
                        black_box(input);
                    }
                    if trial >= 3 {
                        timings[mode].push(start.elapsed().as_nanos() / rounds as u128);
                    }
                }
            }
            let median = timings.map(|mut t| {
                t.sort_unstable();
                t.get(4).copied()
            });
            println!("prepare ns {ch} {n} old/i16/i8 {median:?}");
        }
    }
    Ok(())
}
