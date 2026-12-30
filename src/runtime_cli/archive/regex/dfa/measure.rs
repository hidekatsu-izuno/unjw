//! Isolate guest array access from startup and Wasm call overhead. Both
//! implementations run the same matching logic, including end-of-input.
use super::*;
use std::{hint::black_box, time::Instant};
use wasmtime::{ArrayType, Config, Engine, FieldType, Mutability, StorageType, Store};

fn copied_compact(store: &mut Store<Tables>, input: &GuestArray, words: [i64; 3]) -> Result<bool> {
    let len = input.len(&*store)? as usize;
    if len > abi::compact::LIMIT && !abi::compact::variable(words[0]) {
        return Ok(false);
    }
    let mut buffer = [0; abi::compact::LIMIT];
    for start in (0..len).step_by(buffer.len()) {
        let size = (len - start).min(buffer.len());
        let chunk = &mut buffer[..size];
        input.copy_i16_range_to_slice(&mut *store, start as u32, chunk)?;
        let pass = if start == 0 {
            abi::compact::matches(words, chunk)
        } else {
            abi::compact::matches_tail(words[0], chunk)
        };
        if !pass {
            return Ok(false);
        }
    }
    Ok(len != 0)
}

fn copied_dfa(store: &mut Store<Tables>, input: &GuestArray, source: &GuestArray) -> Result<i32> {
    let n = source.len(&*store)? as usize;
    if n > MAX_LEN {
        return Ok(-1);
    }
    let mut key = [0; MAX_LEN];
    source.copy_i16_range_to_slice(&mut *store, 0, &mut key[..n])?;
    let Some(table) = store
        .data()
        .by_release
        .get(&25)
        .and_then(|m| m.get(&key[..n]))
        .cloned()
    else {
        return Ok(-1);
    };
    let Ok(mut state) = table.start_state_forward(&Input::new(b"")) else {
        return Ok(-1);
    };
    let len = input.len(&*store)? as usize;
    let mut buffer = [0; 512];
    for start in (0..len).step_by(buffer.len()) {
        let size = (len - start).min(buffer.len());
        let chunk = &mut buffer[..size];
        input.copy_i16_range_to_slice(&mut *store, start as u32, chunk)?;
        if !advance(&table, &mut state, chunk) {
            return Ok(0);
        }
    }
    Ok(i32::from(table.is_match_state(table.next_eoi_state(state))))
}

#[test]
#[ignore = "timing comparison; run alone with --include-ignored --nocapture"]
fn guest_full_match_cost() -> Result<()> {
    let engine = Engine::new(Config::new().wasm_gc(true))?;
    let expr = "(?:INFO|WARN):[0-9]+";
    let pattern: Vec<_> = expr.encode_utf16().collect();
    let plan = abi::compact::compile(&pattern).unwrap();
    let mut candidates = abi::dfa::Candidates::default();
    assert!(candidates.add(&pattern, 25));
    let mut tables = Tables::default();
    tables.add(&candidates.encode(25).unwrap());
    let mut store = Store::new(&engine, tables);
    let ty = |kind| ArrayType::new(&engine, FieldType::new(Mutability::Var, kind));
    let wide = ArrayRefPre::new(&mut store, ty(StorageType::I16));
    let narrow = ArrayRefPre::new(&mut store, ty(StorageType::I8));
    let wide_key = ArrayRef::new_from_i16_slice(&mut store, &wide, &pattern)?;
    let byte_key = ArrayRef::new_from_i8_slice(&mut store, &narrow, expr.as_bytes())?;
    for (n, last) in [
        (8, '1'),
        (32, '1'),
        (4096, '1'),
        (65537, '1'),
        (32, '日'),
        (4096, 'ÿ'),
        (65537, '日'),
    ] {
        let text = format!("INFO:{}{}", "7".repeat(n - 6), last);
        let units: Vec<_> = text.encode_utf16().collect();
        let wide_text = ArrayRef::new_from_i16_slice(&mut store, &wide, &units)?;
        let latin = units
            .iter()
            .copied()
            .map(u8::try_from)
            .collect::<std::result::Result<Vec<_>, _>>()
            .ok();
        let byte_text = latin
            .as_ref()
            .map(|s| ArrayRef::new_from_i8_slice(&mut store, &narrow, s))
            .transpose()?;
        let modes = if byte_text.is_some() { 3 } else { 2 };
        for dfa in [false, true] {
            let mut run = |mode| -> Result<i32> {
                let (input, key) = if mode == 2 {
                    (byte_text.as_ref().unwrap(), &byte_key)
                } else {
                    (&wide_text, &wide_key)
                };
                match (dfa, mode) {
                    (true, 0) => copied_dfa(&mut store, input, key),
                    (true, _) => match_input(&mut store, input, key, 25, |t| t),
                    (false, 0) => copied_compact(&mut store, input, plan).map(i32::from),
                    (false, _) => compact_input(&mut store, input, plan).map(i32::from),
                }
            };
            let loops = (262144 / n).clamp(8, 10000);
            let mut samples = vec![Vec::new(); modes];
            for round in 0..12 {
                for k in 0..modes {
                    let mode = (k + round) % modes;
                    assert_eq!(run(mode)?, i32::from(last == '1'));
                    let start = Instant::now();
                    for _ in 0..loops {
                        black_box(run(black_box(mode))?);
                    }
                    if round >= 3 {
                        samples[mode].push(start.elapsed().as_nanos() / loops as u128);
                    }
                }
            }
            let kind = if dfa { "dfa" } else { "compact" };
            print!("{kind} len={n} last={last} ns");
            for (sample, name) in samples.iter_mut().zip(["copy", "i16", "i8"]) {
                sample.sort_unstable();
                print!(" {name}={} [{}..{}]", sample[4], sample[1], sample[7]);
            }
            println!();
        }
    }
    Ok(())
}
