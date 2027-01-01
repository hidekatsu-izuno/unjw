//! Keep values and application-defined formatters rooted while calling
//! back into the application's document and formatter methods.
use super::super::object::RootedGcExt;
use super::*;
mod mask_edit;
use wasmtime::{EqRef, Func};
type Object = Option<Rooted<EqRef>>;
fn callback(f: Option<Func>) -> Result<Func> {
    f.ok_or_else(|| wasmtime::Error::msg("missing Swing formatter callback"))
}
pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(abi::MODULE, Import::SwingMask.name(), mask::<T>)?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingMaskEdit.name(),
        mask_edit::apply::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingReadFormat.name(),
        parse_value::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingFocusBehavior.name(),
        unjw_swing::text::formatter::valid_focus_behavior,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingFormatterChoice.name(),
        choice::<T>,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingFormatValue.name(),
        format_value::<T>,
    )?;
    linker.func_wrap(abi::MODULE, Import::SwingRefreshFormat.name(), refresh::<T>)?;
    linker.func_wrap(abi::MODULE, Import::SwingCommitFormat.name(), commit::<T>)?;
    linker.func_wrap(abi::MODULE, Import::SwingSetFormat.name(), set::<T>)?;
    Ok(())
}
#[allow(clippy::too_many_arguments)]
fn choice<T: 'static>(
    mut caller: Caller<'_, T>,
    factory: Object,
    field: Object,
    get_value: Option<Func>,
    has_focus: Option<Func>,
    default: Option<Func>,
    display: Option<Func>,
    edit: Option<Func>,
    null: Option<Func>,
) -> Result<Object> {
    if field.is_none() {
        return Ok(None);
    }
    let value = callback(get_value)?
        .typed::<Object, Object>(&caller)?
        .call(&mut caller, field)?;
    let focus = callback(has_focus)?.typed::<Object, i32>(&caller)?;
    let getters = [default, display, edit, null];
    let caller = std::cell::RefCell::new(caller);
    unjw_swing::text::formatter::choose_formatter(
        value.is_none(),
        || Ok(focus.call(&mut *caller.borrow_mut(), field)? != 0),
        |i| {
            let mut caller = caller.borrow_mut();
            callback(getters[i])?
                .typed::<Object, Object>(&*caller)?
                .call(&mut *caller, factory)
        },
    )
}
fn refresh<T: 'static>(
    mut caller: Caller<'_, T>,
    field: Object,
    factory: Object,
    get: Option<Func>,
    set: Option<Func>,
) -> Result<()> {
    let formatter = if factory.is_some() {
        callback(get)?
            .typed::<(Object, Object), Object>(&caller)?
            .call(&mut caller, (factory, field))?
    } else {
        None
    };
    callback(set)?
        .typed::<(Object, Object), ()>(&caller)?
        .call(&mut caller, (field, formatter))
}
fn set<T: 'static>(
    mut caller: Caller<'_, T>,
    field: Object,
    previous: Object,
    next: Object,
    slot: i32,
    valid: i32,
    uninstall: Option<Func>,
    install: Option<Func>,
) -> Result<()> {
    use super::super::object::Payload;
    let target = field
        .ok_or_else(|| wasmtime::Error::msg("missing formatted field"))?
        .unwrap_rooted_struct(&mut caller)?;
    if previous.is_some() {
        callback(uninstall)?
            .typed::<Object, ()>(&caller)?
            .call(&mut caller, previous)?;
    }
    target.set_payload_field(&mut caller, valid as usize, Val::I32(1))?;
    target.set_payload_field(
        &mut caller,
        slot as usize,
        Val::AnyRef(next.map(|v| v.to_anyref().into())),
    )?;
    if next.is_some() {
        callback(install)?
            .typed::<(Object, Object), ()>(&caller)?
            .call(&mut caller, (next, field))?;
    }
    Ok(())
}
#[allow(clippy::too_many_arguments)]
fn format_value<T: 'static>(
    mut caller: Caller<'_, T>,
    formatter: Object,
    field: Object,
    value: Option<Func>,
    display: Option<Func>,
    get: Option<Func>,
    equals: Option<Func>,
    set: Option<Func>,
) -> Result<()> {
    if field.is_none() {
        return Ok(());
    }
    let value = callback(value)?
        .typed::<Object, Object>(&caller)?
        .call(&mut caller, field)?;
    let text = callback(display)?
        .typed::<(Object, Object), Object>(&caller)?
        .call(&mut caller, (formatter, value))?;
    let current = callback(get)?
        .typed::<Object, Object>(&caller)?
        .call(&mut caller, field)?;
    if callback(equals)?
        .typed::<(Object, Object), i32>(&caller)?
        .call(&mut caller, (current, text))?
        == 0
    {
        callback(set)?
            .typed::<(Object, Object), ()>(&caller)?
            .call(&mut caller, (field, text))?;
    }
    Ok(())
}
fn commit<T: 'static>(
    mut caller: Caller<'_, T>,
    field: Object,
    formatter: Object,
    slot: i32,
    valid: i32,
    get: Option<Func>,
    parse: Option<Func>,
) -> Result<()> {
    use super::super::object::Payload;
    if formatter.is_none() {
        return Ok(());
    }
    let text = callback(get)?
        .typed::<Object, Object>(&caller)?
        .call(&mut caller, field)?;
    let parsed = callback(parse)?
        .typed::<(Object, Object), Object>(&caller)?
        .call(&mut caller, (formatter, text))?;
    let target = field
        .ok_or_else(|| wasmtime::Error::msg("missing formatted field"))?
        .unwrap_rooted_struct(&mut caller)?;
    target.set_payload_field(
        &mut caller,
        slot as usize,
        Val::AnyRef(parsed.map(|v| v.to_anyref().into())),
    )?;
    target.set_payload_field(&mut caller, valid as usize, Val::I32(1))
}
#[allow(clippy::too_many_arguments)]
fn parse_value<T: 'static>(
    mut caller: Caller<'_, T>,
    editor: Object,
    text: Object,
    format: Object,
    parse: Option<Func>,
    convert: Option<Func>,
    get_min: Option<Func>,
    get_max: Option<Func>,
    compare: Option<Func>,
) -> Result<(Object, i32)> {
    let parsed = if format.is_some() {
        callback(parse)?
            .typed::<(Object, Object), Object>(&caller)?
            .call(&mut caller, (format, text))?
    } else {
        text
    };
    let value = callback(convert)?
        .typed::<(Object, Object), Object>(&caller)?
        .call(&mut caller, (editor, parsed))?;
    let compare = callback(compare)?.typed::<(Object, Object), i32>(&caller)?;
    let valid = unjw_swing::text::formatter::check_formatter_bounds(|lower| {
        let get =
            callback(if lower { get_min } else { get_max })?.typed::<Object, Object>(&caller)?;
        let bound = get.call(&mut caller, editor)?;
        if bound.is_some() {
            compare.call(&mut caller, (bound, value)).map(Some)
        } else {
            Ok(None)
        }
    })?;
    Ok((value, i32::from(valid)))
}
#[allow(clippy::too_many_arguments)]
fn mask<T: 'static>(
    mut caller: Caller<'_, T>,
    action: i32,
    chars: Rooted<ArrayRef>,
    mask: Option<Rooted<ArrayRef>>,
    valid: Option<Rooted<ArrayRef>>,
    invalid: Option<Rooted<ArrayRef>>,
    placeholder: Option<Rooted<ArrayRef>>,
    fill: i32,
    literals: i32,
) -> Result<(Rooted<ArrayRef>, i32)> {
    use super::super::http::{char_array, units};
    use unjw_swing::text::formatter::{AbstractFormatter, MaskFormatter, ParseException};
    let text = units(&mut caller, &chars)?;
    let mut read =
        |value: Option<Rooted<ArrayRef>>| value.map(|array| units(&mut caller, &array)).transpose();
    let mut formatter = MaskFormatter::new(&read(mask)?.unwrap_or_default());
    formatter.valid_characters = read(valid)?;
    formatter.invalid_characters = read(invalid)?;
    formatter.placeholder = read(placeholder)?.unwrap_or_default();
    formatter.placeholder_character = fill as u16;
    formatter.value_contains_literal_characters = literals != 0;
    let output = if action == 0 {
        formatter.string_to_value(&text)
    } else {
        formatter.value_to_string(Some(&text))
    };
    match output {
        Ok(result) => Ok((char_array(&mut caller, &chars, result)?, -1)),
        Err(ParseException(offset)) => {
            let mut message: Vec<u16> = if action == 0 {
                "stringToValue passed invalid value"
            } else {
                "Invalid character: "
            }
            .encode_utf16()
            .collect();
            if action != 0 {
                message.extend(text.get(offset).copied())
            }
            Ok((char_array(&mut caller, &chars, message)?, offset as i32))
        }
    }
}
