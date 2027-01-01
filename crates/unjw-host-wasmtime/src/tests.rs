use super::*;
use std::borrow::Cow;
use wasmtime::{
    ArrayRef, ArrayRefPre, ArrayType, Config, Engine, FieldType, Mutability, Result, StorageType,
    Store,
};

#[test]
fn short_text_uses_local_storage_without_truncating_unicode() {
    for text in ["", "abc", "日本", "a😀", "éééé", "more than eight"] {
        let mut scratch = [0xffff; 8];
        let value = utf16_text(text, &mut scratch);
        assert_eq!(value.as_ref(), text.encode_utf16().collect::<Vec<_>>());
        assert_eq!(matches!(value, Cow::Borrowed(_)), text.len() <= 8);
    }
}

#[test]
fn guest_byte_array_fill_preserves_packed_values_across_gc() -> Result<()> {
    use wasmtime::{Collector, Val};

    for collector in [Collector::Auto, Collector::DeferredReferenceCounting] {
        let engine = Engine::new(Config::new().wasm_gc(true).collector(collector))?;
        let mut store = Store::new(&engine, ());
        for mutability in [Mutability::Var, Mutability::Const] {
            let ty = ArrayType::new(&engine, FieldType::new(mutability, StorageType::I8));
            let pre = ArrayRefPre::new(&mut store, ty);
            for (len, value) in [(0, 0), (1, -1), (513, 0x1ab), (262_145, 0)] {
                let array = ArrayRef::new(&mut store, &pre, &Val::I32(value), len)?;
                store.gc(None)?;
                let mut bytes = vec![42; len as usize];
                array.copy_to_i8_slice(&mut store, &mut bytes)?;
                assert!(bytes.iter().all(|&byte| byte == value as u8));
                if len != 0 {
                    let write = array.copy_i8_range_from_slice(&mut store, len - 1, &[7]);
                    assert_eq!(write.is_ok(), mutability == Mutability::Var);
                }
            }
            assert!(ArrayRef::new(&mut store, &pre, &Val::I64(0), 1).is_err());
        }
        let ty = ArrayType::new(&engine, FieldType::new(Mutability::Var, StorageType::I16));
        let pre = ArrayRefPre::new(&mut store, ty);
        let words = ArrayRef::new(&mut store, &pre, &Val::I32(0x1234), 3)?;
        assert_eq!(words.get(&mut store, 2)?.unwrap_i32(), 0x1234);
    }
    Ok(())
}

#[test]
fn guest_transfers_respect_the_slice_and_array_mutability() -> Result<()> {
    let engine = Engine::new(Config::new().wasm_gc(true))?;
    let mut store = Store::new(&engine, ());
    let array = |store: &mut Store<()>, mutability| {
        let ty = ArrayType::new(&engine, FieldType::new(mutability, StorageType::I8));
        let allocator = ArrayRefPre::new(&mut *store, ty);
        ArrayRef::new_from_i8_slice(store, &allocator, &[1, 2, 3, 4, 5])
    };
    let mutable = array(&mut store, Mutability::Var)?;
    let range = GuestBytes::new(&store, &mutable, 1, 3)?;
    range.copy_from(&mut store, 1, &[254, 255])?;
    let mut bytes = [0; 2];
    range.copy_to(&mut store, 1, &mut bytes)?;
    assert_eq!(bytes, [254, 255]);
    assert_eq!(
        range.with_range(&mut store, 1, 2, |bytes| [bytes[0], bytes[1]])?,
        bytes
    );
    assert!(
        range
            .with_range(&mut store, 2, 2, |_| unreachable!())
            .is_err()
    );
    assert!(range.copy_from(&mut store, 2, &[7, 8]).is_err());
    let mut all = [0; 5];
    mutable.copy_to_i8_slice(&mut store, &mut all)?;
    assert_eq!(all, [1, 2, 254, 255, 5]);

    let immutable = array(&mut store, Mutability::Const)?;
    for array in [&mutable, &immutable] {
        assert_eq!(array.with_i8_range(&mut store, 1, 1, |bytes| bytes[0])?, 2);
        assert!(array.with_i8_range(&mut store, 5, 0, |bytes| bytes.is_empty())?);
        assert!(
            array
                .with_i8_range(&mut store, 5, 1, |_| unreachable!())
                .is_err()
        );
        assert!(
            array
                .with_i8_range(&mut store, u32::MAX, 0, |_| unreachable!())
                .is_err()
        );
    }
    let range = GuestBytes::new(&store, &immutable, 0, 1)?;
    assert!(range.copy_from(&mut store, 0, &[9]).is_err());
    range.copy_to(&mut store, 0, &mut bytes[..1])?;
    assert_eq!(bytes[0], 1);
    Ok(())
}

#[test]
fn guest_bytes_check_ranges_and_survive_gc() -> Result<()> {
    let engine = Engine::new(Config::new().wasm_gc(true))?;
    let mut store = Store::new(&engine, ());
    let ty = ArrayType::new(&engine, FieldType::new(Mutability::Var, StorageType::I8));
    let pre = ArrayRefPre::new(&mut store, ty);
    let template = ArrayRef::new_from_i8_slice(&mut store, &pre, &[])?;
    let bytes = bytes_array(&mut store, &template, &[0, 128, 255])?;
    assert!(pre.matches_array(&store, &bytes)?);
    assert_eq!(string(&mut store, &bytes)?, "\0\u{80}ÿ");
    for (start, len) in [(-1, 0), (0, -1), (4, 0), (2, 2), (1, i32::MAX)] {
        assert!(GuestBytes::new(&store, &bytes, start, len).is_err());
    }
    let empty = GuestBytes::new(&store, &bytes, 3, 0)?;
    assert!(empty.is_empty());
    empty.copy_to(&mut store, 0, &mut [])?;
    let range = GuestBytes::new(&store, &bytes, 1, 2)?;
    store.gc(None)?;
    assert_eq!(
        range.with_range(&mut store, 0, 2, |b| b.to_vec())?,
        [128, 255]
    );
    assert!(range.copy_to(&mut store, usize::MAX, &mut []).is_err());
    assert!(char_array_from_slice(&mut store, &template, &[]).is_err());
    Ok(())
}

#[test]
fn char_arrays_keep_utf16_units_and_template_type() -> Result<()> {
    let engine = Engine::new(Config::new().wasm_gc(true))?;
    let mut store = Store::new(&engine, ());
    let ty = ArrayType::new(&engine, FieldType::new(Mutability::Const, StorageType::I16));
    let pre = ArrayRefPre::new(&mut store, ty);
    let template = ArrayRef::new_from_i16_slice(&mut store, &pre, &[])?;
    let input = [0xd800, 0x65e5, 0xd83d, 0xde00];
    let chars = char_array(&mut store, &template, input)?;
    assert!(pre.matches_array(&store, &chars)?);
    assert_eq!(units(&mut store, &chars)?, input);
    assert_eq!(string(&mut store, &chars)?, "�日😀");
    assert!(GuestBytes::new(&store, &chars, 0, 0).is_err());
    assert!(bytes_array(&mut store, &chars, &[1]).is_err());
    Ok(())
}
