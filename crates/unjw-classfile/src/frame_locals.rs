//! Immutable snapshots of JVM slots beyond the receiver and parameters.
//! Labels retain old snapshots when later stores change the current path.
use super::*;
use wasmtime::{ArrayRef, ArrayRefPre, Val, ValType};
const TOP: i32 = 0;
const SECOND: i32 = 8;
const UNKNOWN: i32 = -1;

fn slots<T>(c: &mut Caller<'_, T>, a: &Option<GuestArray>) -> Result<Vec<i32>> {
    let Some(a) = a else { return Ok(Vec::new()) };
    ensure!(
        matches!(
            a.ty(&*c)?.element_type(),
            StorageType::ValType(ValType::I32)
        ),
        "invalid local snapshot"
    );
    ensure!(a.len(&*c)? <= 65535, "invalid local count");
    Ok(a.elems(c)?.map(|v| v.unwrap_i32()).collect())
}

fn tags_array<T>(c: &mut Caller<'_, T>, template: &GuestArray, tags: &[i32]) -> Result<GuestArray> {
    let ty = template.ty(&*c)?;
    ensure!(
        matches!(ty.element_type(), StorageType::ValType(ValType::I32)),
        "invalid local template"
    );
    let allocator = ArrayRefPre::new(&mut *c, ty);
    ArrayRef::new_fixed(
        c,
        &allocator,
        &tags.iter().copied().map(Val::I32).collect::<Vec<_>>(),
    )
}

// Keep references symbolic until frame emission. Asking for a ClassEntry at
// aload time would insert unused constants and change constant pool ordering.
fn load<T>(
    mut c: Caller<'_, T>,
    old: Option<GuestArray>,
    params: GuestArray,
    initial: i32,
    index: i32,
) -> Result<i32> {
    if index < initial {
        let params = slots(&mut c, &Some(params))?;
        if let Ok(i) = params.binary_search(&index) {
            return Ok(10 + i as i32);
        }
        return Ok(if index == 0 { 9 } else { UNKNOWN });
    }
    let Some(a) = old else { return Ok(UNKNOWN) };
    let offset = index.abs_diff(initial);
    if offset >= a.len(&c)? {
        return Ok(UNKNOWN);
    }
    let tag = a.get(&mut c, offset)?.i32().unwrap_or(UNKNOWN);
    Ok(match tag {
        5 | 9.. => tag,
        _ => UNKNOWN,
    })
}

fn store<T>(
    mut c: Caller<'_, T>,
    old: Option<GuestArray>,
    index: i32,
    tag: i32,
    template: GuestArray,
) -> Result<GuestArray> {
    let mut v = slots(&mut c, &old)?;
    let wide = matches!(tag, 3 | 4);
    let i = index as usize;
    ensure!(i < 65535 - usize::from(wide), "invalid local index");
    let end = i + 1 + usize::from(wide);
    let tag = match tag {
        1..=5 | 9.. => tag,
        _ => UNKNOWN,
    };
    if v.get(i) == Some(&tag) {
        return Ok(old.unwrap());
    }
    // Overwriting either half invalidates the entire previous wide local.
    if v.get(i) == Some(&SECOND) && i > 0 {
        v[i - 1] = TOP;
    }
    if v.get(end) == Some(&SECOND) {
        v[end] = TOP;
    }
    v.resize(v.len().max(end), TOP);
    v[i] = tag;
    if wide {
        v[i + 1] = SECOND;
    }
    while v.last() == Some(&TOP) {
        v.pop();
    }
    tags_array(&mut c, &template, &v)
}

// Verification entries use one item even for two-slot long and double.
// A zero result delegates to the same_locals encoding in the guest.
fn frame<T>(
    mut c: Caller<'_, T>,
    previous: Option<GuestArray>,
    current: Option<GuestArray>,
    height: i32,
    template: GuestArray,
) -> Result<(i32, GuestArray)> {
    let mut prev = slots(&mut c, &previous)?;
    let mut next = slots(&mut c, &current)?;
    // Guest joins retain the common physical prefix, including trailing TOP.
    for snapshot in [&mut prev, &mut next] {
        while snapshot.last() == Some(&TOP) {
            snapshot.pop();
        }
    }
    if next.contains(&UNKNOWN) {
        return Ok((-1, template));
    }
    if prev == next {
        return Ok((0, template));
    }
    prev.retain(|&x| x != SECOND);
    next.retain(|&x| x != SECOND);
    let diff = next.len() as i32 - prev.len() as i32;
    let (kind, entries) = if height == 0 && (1..=3).contains(&diff) && next.starts_with(&prev) {
        (251 + diff, &next[prev.len()..])
    } else if height == 0 && (-3..0).contains(&diff) && prev.starts_with(&next) {
        return Ok((251 + diff, template));
    } else {
        (255, &next[..])
    };
    Ok((kind, tags_array(&mut c, &template, entries)?))
}

pub fn link<T: 'static>(l: &mut Linker<T>) -> Result<()> {
    l.func_wrap(MODULE, Import::ClassFileLoadLocal.name(), load::<T>)?;
    l.func_wrap(MODULE, Import::ClassFileStoreLocal.name(), store::<T>)?;
    l.func_wrap(MODULE, Import::ClassFileFrameLocals.name(), frame::<T>)?;
    Ok(())
}

#[test]
fn frame_snapshots() -> Result<()> {
    use wasmtime::{ArrayType, Config, Engine, FieldType, Mutability, Store};
    let engine = Engine::new(Config::new().wasm_gc(true))?;
    let mut linker = Linker::new(&engine);
    link(&mut linker)?;
    let mut c = Store::new(&engine, ());
    let ty = ArrayType::new(
        &engine,
        FieldType::new(Mutability::Var, StorageType::ValType(ValType::I32)),
    );
    let pre = ArrayRefPre::new(&mut c, ty);
    let template = ArrayRef::new_fixed(&mut c, &pre, &[])?;
    let store = linker
        .get(&mut c, MODULE, Import::ClassFileStoreLocal.name())
        .unwrap()
        .into_func()
        .unwrap()
        .typed::<(Option<GuestArray>, i32, i32, GuestArray), GuestArray>(&c)?;
    let frame = linker
        .get(&mut c, MODULE, Import::ClassFileFrameLocals.name())
        .unwrap()
        .into_func()
        .unwrap()
        .typed::<(Option<GuestArray>, Option<GuestArray>, i32, GuestArray), (i32, GuestArray)>(
            &c,
        )?;
    let first = store.call(&mut c, (None, 0, 4, template))?;
    let next = store.call(&mut c, (Some(first), 2, 1, template))?;
    let (kind, tags) = frame.call(&mut c, (None, Some(next), 0, template))?;
    assert_eq!(kind, 253);
    assert_eq!(
        tags.elems(&mut c)?
            .map(|v| v.unwrap_i32())
            .collect::<Vec<_>>(),
        [4, 1]
    );
    let unknown = store.call(&mut c, (Some(first), 2, -1, template))?;
    assert_eq!(
        frame.call(&mut c, (None, Some(unknown), 0, template))?.0,
        -1
    );
    Ok(())
}
