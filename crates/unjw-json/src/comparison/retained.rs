//! Ordered structural equality with Java comparisons for retained numbers.

use unjw::wasm::archive_runtime::document as doc;
use wasmtime::{Caller, EqRef, ExternRef, Result, Rooted, Val};

use super::super::{pointer::retained::View};
use unjw_host_wasmtime::object::PayloadAllocator;

fn number<T>(
    caller: &mut Caller<'_, T>,
    layout: &PayloadAllocator,
    value: View,
) -> Result<Rooted<EqRef>> {
    if let Some(alias) = value.alias(caller)? {
        return Ok(alias);
    }
    let value = ExternRef::new(&mut *caller, unjw_host_wasmtime::document(value.native))?;
    let wrapper = PayloadAllocator::allocate(
        caller,
        layout,
        &[
            Val::ExternRef(Some(value.into())),
            Val::AnyRef(None),
            Val::AnyRef(None),
            Val::I32(0),
        ],
    )?;
    Ok(wrapper.to_eqref())
}

pub(crate) fn equal<T>(
    caller: &mut Caller<'_, T>,
    expected: View,
    actual: View,
    ignore_scale: bool,
    layout: &PayloadAllocator,
    mut compare: impl FnMut(&mut Caller<'_, T>, Rooted<EqRef>, Rooted<EqRef>) -> Result<bool>,
) -> Result<bool> {
    let mut pending = vec![Some((expected, actual))];
    while let Some(next) = pending.pop() {
        let Some((expected, actual)) = next else {
            return Ok(false);
        };
        let kind = expected.native.kind();
        if kind != actual.native.kind() {
            return Ok(false);
        }
        if expected.cells.is_none() && actual.cells.is_none() {
            if !super::equal(&expected.native, &actual.native, ignore_scale) {
                return Ok(false);
            }
            continue;
        }
        if let (Some(expected), Some(actual)) = (expected.alias(caller)?, actual.alias(caller)?)
            && Rooted::ref_eq(&*caller, &expected, &actual)?
        {
            continue;
        }
        match kind {
            doc::NUMBER => {
                let expected = number(caller, layout, expected)?;
                let actual = number(caller, layout, actual)?;
                if !compare(caller, expected, actual)? {
                    return Ok(false);
                }
            }
            doc::OBJECT => {
                let expected = expected.container(caller)?;
                let actual = actual.container(caller)?;
                if expected.native.size() != actual.native.size() {
                    return Ok(false);
                }
                for (name, value) in expected.native.object_members().into_iter().rev() {
                    pending.push(
                        actual
                            .native
                            .member(&name)
                            .map(|other| (expected.child(value), actual.child(other))),
                    );
                }
            }
            doc::ARRAY => {
                let expected = expected.container(caller)?;
                let actual = actual.container(caller)?;
                let (left, right) = (expected.native.size(), actual.native.size());
                if left != right {
                    pending.push(None);
                }
                for index in (0..left.min(right)).rev() {
                    let value = expected.native.item(index).expect("JSON array item");
                    let other = actual.native.item(index).expect("JSON array item");
                    pending.push(Some((expected.child(value), actual.child(other))));
                }
            }
            _ => {
                if !super::equal(&expected.native, &actual.native, ignore_scale) {
                    return Ok(false);
                }
            }
        }
    }
    Ok(true)
}
