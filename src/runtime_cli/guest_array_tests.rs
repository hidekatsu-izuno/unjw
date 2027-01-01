//! Integration with the slice kernels and the checkout's Wasmtime GC.
use unjw_host_wasmtime::{char_array, char_array_from_slice, string, units};
use wasmtime::{
    ArrayRef, ArrayRefPre, ArrayType, Collector, Config, Engine, FieldType, Mutability, Result,
    StorageType, Store,
};

#[test]
fn strided_fill_keeps_padding_and_partial_blocks() -> Result<()> {
    let engine = Engine::new(Config::new().wasm_gc(true))?;
    let mut store = Store::new(&engine, ());
    let ty = ArrayType::new(&engine, FieldType::new(Mutability::Var, StorageType::I8));
    let allocator = ArrayRefPre::new(&mut store, ty);
    for stride in [1, 2, 3, 4, 5, 6, 7, 8, 9, 16, 31, usize::MAX] {
        // Cover all tail lengths for a 16-byte vector at strides 2..=8,
        // including ranges that start at an unaligned address.
        for len in (0..=129).chain(255..=512) {
            let mut expected: [u8; 521] = std::array::from_fn(|i| i as u8);
            let array = ArrayRef::new_from_i8_slice(&mut store, &allocator, &expected)?;
            array.with_i8_range_mut(&mut store, 3, len, |bytes| {
                unjw_kernels::fill_strided(bytes, stride, 0xf0)
            })?;
            for i in 0..len {
                if i % stride == 0 {
                    expected[i + 3] = 0xf0;
                }
            }
            let mut actual = [0; 521];
            array.copy_i8_range_to_slice(&mut store, 0, &mut actual)?;
            assert_eq!(actual, expected, "stride={stride}, len={len}");
        }
    }
    Ok(())
}

#[test]
fn packed_units_preserve_code_units_and_check_ranges() -> Result<()> {
    for collector in [Collector::Auto, Collector::DeferredReferenceCounting] {
        let engine = Engine::new(Config::new().wasm_gc(true).collector(collector))?;
        let mut store = Store::new(&engine, Vec::<u16>::new());
        let allocator = |store: &mut Store<Vec<u16>>, mutability, ty| {
            let ty = ArrayType::new(&engine, FieldType::new(mutability, ty));
            ArrayRefPre::new(store, ty)
        };
        let mutable = allocator(&mut store, Mutability::Var, StorageType::I16);
        let immutable = allocator(&mut store, Mutability::Const, StorageType::I16);
        let bytes = allocator(&mut store, Mutability::Var, StorageType::I8);
        let latin = ArrayRef::new_from_i8_slice(&mut store, &bytes, &[0, 127, 128, 233, 255])?;
        assert_eq!(units(&mut store, &latin)?, [0, 127, 128, 233, 255]);
        assert_eq!(string(&mut store, &latin)?, "\0\u{7f}\u{80}éÿ");
        let input = [0, 0xd800, 0x65e5, 0xdc00, 0xd83d, 0xde00, 0xffff];
        let array = ArrayRef::new_from_i16_slice(&mut store, &mutable, &input)?;
        for (index, &value) in input.iter().enumerate() {
            assert_eq!(
                array.get(&mut store, index as u32)?.unwrap_i32() as u16,
                value
            );
        }
        let frozen = ArrayRef::new_from_i16_slice(&mut store, &immutable, &input)?;
        assert!(mutable.matches_array(&store, &array)?);
        assert!(!mutable.matches_array(&store, &frozen)?);
        assert!(!bytes.matches_array(&store, &array)?);
        assert!(
            array
                .with_i8_range_mut(&mut store, 0, 2, |_| unreachable!())
                .is_err()
        );
        let packed = ArrayRef::new_from_i8_slice(&mut store, &bytes, &[9; 9])?;
        let readonly = allocator(&mut store, Mutability::Const, StorageType::I8);
        let fixed = ArrayRef::new_from_i8_slice(&mut store, &readonly, &[9; 9])?;
        assert!(
            fixed
                .with_i8_range_mut(&mut store, 0, 8, |_| unreachable!())
                .is_err()
        );
        assert!(
            packed
                .with_i8_range_mut(&mut store, 2, 8, |_| unreachable!())
                .is_err()
        );
        packed.with_i8_range_mut(&mut store, 1, 7, |bytes| {
            unjw_kernels::fill_strided(bytes, 3, 255)
        })?;
        let mut out = [0; 9];
        packed.copy_i8_range_to_slice(&mut store, 0, &mut out)?;
        assert_eq!(out, [9, 255, 9, 9, 255, 9, 9, 255, 9]);
        assert!(
            frozen
                .copy_i16_range_from_slice(&mut store, 0, &[1])
                .is_err()
        );
        frozen.with_i16_range_and_data(&mut store, 1, 3, |slice, data| {
            data.extend_from_slice(slice);
        })?;
        assert!(
            array
                .with_i16_range_and_data(&mut store, 6, 2, |_, data| data.clear())
                .is_err()
        );
        assert!(
            packed
                .with_i16_range_and_data(&mut store, 0, 2, |_, data| data.clear())
                .is_err()
        );
        assert_eq!(store.data(), &input[1..4]);
        let copy = char_array(&mut store, &frozen, input)?;
        store.gc(None)?;
        assert_eq!(units(&mut store, &copy)?, input);
        assert_eq!(units(&mut store, &frozen)?, input);
        let mut middle = [0; 3];
        array.copy_i16_range_to_slice(&mut store, 1, &mut middle)?;
        assert_eq!(middle, input[1..4]);
        array.copy_i16_range_from_slice(&mut store, 2, &[0x1234, 0x8000])?;
        let mut expected = input;
        expected[2..4].copy_from_slice(&[0x1234, 0x8000]);
        let end = input.len() as u32;
        array.copy_i16_range_to_slice(&mut store, end, &mut [])?;
        array.copy_i16_range_from_slice(&mut store, end, &[])?;
        for start in [end - 1, end, u32::MAX] {
            assert!(
                array
                    .copy_i16_range_to_slice(&mut store, start, &mut middle)
                    .is_err()
            );
            assert!(
                array
                    .copy_i16_range_from_slice(&mut store, start, &middle)
                    .is_err()
            );
        }
        assert_eq!(units(&mut store, &array)?, expected);
        assert!(ArrayRef::new_from_i16_slice(&mut store, &bytes, &input).is_err());
        assert!(ArrayRef::new_from_i8_slice(&mut store, &mutable, &[0]).is_err());
        let wrong = ArrayRef::new_from_i8_slice(&mut store, &bytes, &[0; 8])?;
        assert!(
            wrong
                .copy_i16_range_to_slice(&mut store, 0, &mut middle)
                .is_err()
        );
        assert!(
            wrong
                .copy_i16_range_from_slice(&mut store, 0, &middle)
                .is_err()
        );
        let empty = char_array_from_slice(&mut store, &array, &[])?;
        assert!(units(&mut store, &empty)?.is_empty());
    }
    Ok(())
}

#[cfg(feature = "compiler")]
#[test]
fn string_storage_uses_guest_types_when_width_changes() -> anyhow::Result<()> {
    use unjw_host_wasmtime::{GuestArray, string_storage, utf16_storage};
    use wasmtime::{Caller, Linker, Module};

    let engine = super::engine(false)?;
    let wasm = wat::parse_str(
        r#"
        (module
          (type $bytes (array i8))
          (type $chars (array i16))
          (import "test" "convert" (func $convert (param (ref array) i32) (result (ref array))))
          (import "test" "widen" (func $widen (param (ref array)) (result (ref array))))
          (global (export "unjw-string-bytes") (ref null $bytes) (ref.null $bytes))
          (global (export "unjw-string-chars") (ref null $chars) (ref.null $chars))
          (func (export "roundtrip") (result i32 i32 i32)
            (array.get_u $chars
              (ref.cast (ref $chars)
                (call $widen (array.new_fixed $bytes 1 (i32.const 233))))
              (i32.const 0))
            (array.get_u $chars
              (ref.cast (ref $chars)
                (call $convert (array.new_fixed $bytes 0) (i32.const 26085)))
              (i32.const 0))
            (array.get_u $bytes
              (ref.cast (ref $bytes)
                (call $convert (array.new_fixed $chars 0) (i32.const 255)))
              (i32.const 0))))
    "#,
    )?;
    let module = Module::new(&engine, wasm)?;
    let mut linker = Linker::new(&engine);
    linker.func_wrap(
        "test",
        "convert",
        |mut caller: Caller<'_, ()>, template: GuestArray, unit: i32| {
            string_storage(&mut caller, &template, [unit as u16])
        },
    )?;
    let mut store = Store::new(&engine, ());
    linker.func_wrap(
        "test",
        "widen",
        |mut caller: Caller<'_, ()>, text: GuestArray| utf16_storage(&mut caller, text),
    )?;
    let instance = linker.instantiate(&mut store, &module)?;
    let convert = instance.get_typed_func::<(), (i32, i32, i32)>(&mut store, "roundtrip")?;
    assert_eq!(
        convert.call(&mut store, ())?,
        ('é' as i32, '日' as i32, 255)
    );
    Ok(())
}
