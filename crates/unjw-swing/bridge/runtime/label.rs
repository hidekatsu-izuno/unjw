use super::super::object::{Payload, RootedGcExt};
use super::*;
use unjw_swing::controls::LabelProperties;
use wasmtime::{EqRef, Func, TypedFunc};
type Node = Rooted<EqRef>;
type Object = Option<Node>;
struct Label<'a, T: 'static> {
    caller: Caller<'a, T>,
    label: Node,
    slot: usize,
    property: Object,
    text: TypedFunc<Object, Object>,
    units: TypedFunc<Object, Object>,
    mnemonic: TypedFunc<Object, i32>,
    index: TypedFunc<(Object, i32), ()>,
    fire_int: TypedFunc<(Object, Object, i32, i32), ()>,
    fire_object: TypedFunc<(Object, Object, Object, Object), ()>,
    validate: TypedFunc<Object, ()>,
    repaint: TypedFunc<Object, ()>,
    read: Option<TypedFunc<Object, Object>>,
    notify: Option<TypedFunc<(Object, Object), ()>>,
    target: TypedFunc<(Object, Object, Object), ()>,
}
impl<T: 'static> LabelProperties for Label<'_, T> {
    type Object = Node;
    type Error = wasmtime::Error;
    fn text(&mut self) -> Result<Object> {
        self.text.call(&mut self.caller, Some(self.label))
    }
    fn text_units(&mut self, text: Node) -> Result<Vec<u16>> {
        let array = self
            .units
            .call(&mut self.caller, Some(text))?
            .ok_or_else(|| wasmtime::Error::msg("missing label text"))?
            .unwrap_rooted_array(&mut self.caller)?;
        super::super::http::units(&mut self.caller, &array)
    }
    fn mnemonic(&mut self) -> Result<i32> {
        self.mnemonic.call(&mut self.caller, Some(self.label))
    }
    fn store_int(&mut self, value: i32) -> Result<i32> {
        let obj = self.label.unwrap_rooted_struct(&mut self.caller)?;
        let old = obj.payload_field(&mut self.caller, self.slot)?.unwrap_i32();
        obj.set_payload_field(&mut self.caller, self.slot, Val::I32(value))?;
        Ok(old)
    }
    fn store_object(&mut self, value: Object) -> Result<Object> {
        let obj = self.label.unwrap_rooted_struct(&mut self.caller)?;
        let old = match obj
            .payload_field(&mut self.caller, self.slot)?
            .anyref()
            .flatten()
        {
            Some(v) => v.rooted_eqref(&mut self.caller)?,
            None => None,
        };
        obj.set_payload_field(
            &mut self.caller,
            self.slot,
            Val::AnyRef(value.map(|v| v.to_anyref().into())),
        )?;
        Ok(old)
    }
    fn fire_int(&mut self, old: i32, value: i32) -> Result<()> {
        self.fire_int.call(
            &mut self.caller,
            (Some(self.label), self.property, old, value),
        )
    }
    fn fire_object(&mut self, old: Object, value: Object) -> Result<()> {
        self.fire_object.call(
            &mut self.caller,
            (Some(self.label), self.property, old, value),
        )
    }
    fn accessible_name(&mut self) -> Result<Object> {
        self.read
            .as_ref()
            .ok_or_else(|| wasmtime::Error::msg("missing label name callback"))?
            .call(&mut self.caller, Some(self.label))
    }
    fn notify_accessible_name(&mut self, old: Object) -> Result<()> {
        self.notify
            .as_ref()
            .ok_or_else(|| wasmtime::Error::msg("missing label name callback"))?
            .call(&mut self.caller, (Some(self.label), old))
    }
    fn set_index(&mut self, index: i32) -> Result<()> {
        self.index.call(&mut self.caller, (Some(self.label), index))
    }
    fn refresh(&mut self) -> Result<()> {
        self.validate.call(&mut self.caller, Some(self.label))?;
        self.repaint.call(&mut self.caller, Some(self.label))
    }
    fn notify_object_change(&mut self, old: Object, next: Object) -> Result<()> {
        self.target
            .call(&mut self.caller, (Some(self.label), old, next))
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn change<T: 'static>(
    caller: Caller<'_, T>,
    label: Object,
    op: i32,
    slot: i32,
    property: Object,
    value: Object,
    number: i32,
    text: Option<Func>,
    units: Option<Func>,
    mnemonic: Option<Func>,
    index: Option<Func>,
    fire_int: Option<Func>,
    fire_object: Option<Func>,
    validate: Option<Func>,
    repaint: Option<Func>,
    target: Option<Func>,
    read: Option<Func>,
    notify: Option<Func>,
) -> Result<i32> {
    let label = label.ok_or_else(|| wasmtime::Error::msg("missing label"))?;
    let required =
        |f: Option<Func>| f.ok_or_else(|| wasmtime::Error::msg("missing label callback"));
    let mut host = Label {
        label,
        slot: slot as usize,
        property,
        text: required(text)?.typed(&caller)?,
        units: required(units)?.typed(&caller)?,
        mnemonic: required(mnemonic)?.typed(&caller)?,
        index: required(index)?.typed(&caller)?,
        fire_int: required(fire_int)?.typed(&caller)?,
        fire_object: required(fire_object)?.typed(&caller)?,
        validate: required(validate)?.typed(&caller)?,
        repaint: required(repaint)?.typed(&caller)?,
        target: required(target)?.typed(&caller)?,
        read: read.map(|f| f.typed(&caller)).transpose()?,
        notify: notify.map(|f| f.typed(&caller)).transpose()?,
        caller,
    };
    match op {
        0 => host.change_text(value)?,
        1 => host.change_mnemonic(number)?,
        2 => return Ok(i32::from(host.change_index(number)?)),
        4 => host.change_button_text(value)?,
        5 => host.sync_button_mnemonic(number)?,
        _ => host.change_target(value)?,
    }
    Ok(1)
}

use unjw_swing::controls::LabelIcons;
struct Icons<'a, T: 'static> {
    caller: Caller<'a, T>,
    label: Node,
    slots: [usize; 2],
    explicit: usize,
    name: Object,
    disabled: TypedFunc<(Object, Object), Object>,
    fire: TypedFunc<(Object, Object, Object, Object), ()>,
    accessible: TypedFunc<(Object, Object, Object), ()>,
    width: TypedFunc<Object, i32>,
    height: TypedFunc<Object, i32>,
    enabled: TypedFunc<Object, i32>,
    validate: TypedFunc<Object, ()>,
    paint: TypedFunc<Object, ()>,
}
impl<T: 'static> LabelIcons for Icons<'_, T> {
    type Icon = Node;
    type Error = wasmtime::Error;
    fn icon(&mut self, disabled: bool) -> Result<Object> {
        let object = self.label.unwrap_rooted_struct(&mut self.caller)?;
        match object
            .payload_field(&mut self.caller, self.slots[usize::from(disabled)])?
            .anyref()
            .flatten()
        {
            Some(icon) => icon.rooted_eqref(&mut self.caller),
            None => Ok(None),
        }
    }
    fn assign(&mut self, disabled: bool, icon: Object) -> Result<()> {
        let object = self.label.unwrap_rooted_struct(&mut self.caller)?;
        object.set_payload_field(
            &mut self.caller,
            self.slots[usize::from(disabled)],
            Val::AnyRef(icon.map(|v| v.to_anyref().into())),
        )
    }
    fn explicit(&mut self) -> Result<bool> {
        let object = self.label.unwrap_rooted_struct(&mut self.caller)?;
        Ok(object
            .payload_field(&mut self.caller, self.explicit)?
            .unwrap_i32()
            != 0)
    }
    fn mark_explicit(&mut self, v: bool) -> Result<()> {
        let object = self.label.unwrap_rooted_struct(&mut self.caller)?;
        object.set_payload_field(&mut self.caller, self.explicit, Val::I32(i32::from(v)))
    }
    fn same(&mut self, a: Object, b: Object) -> Result<bool> {
        match (a, b) {
            (Some(a), Some(b)) => Rooted::ref_eq(&self.caller, &a, &b),
            _ => Ok(a.is_none() && b.is_none()),
        }
    }
    fn generate(&mut self, icon: Node) -> Result<Object> {
        self.disabled
            .call(&mut self.caller, (Some(self.label), Some(icon)))
    }
    fn fire(&mut self, old: Object, new: Object) -> Result<()> {
        self.fire
            .call(&mut self.caller, (Some(self.label), self.name, old, new))
    }
    fn accessible(&mut self, old: Object, new: Object) -> Result<()> {
        self.accessible
            .call(&mut self.caller, (Some(self.label), old, new))
    }
    fn width(&mut self, icon: Node) -> Result<i32> {
        self.width.call(&mut self.caller, Some(icon))
    }
    fn height(&mut self, icon: Node) -> Result<i32> {
        self.height.call(&mut self.caller, Some(icon))
    }
    fn enabled(&mut self) -> Result<bool> {
        Ok(self.enabled.call(&mut self.caller, Some(self.label))? != 0)
    }
    fn validate(&mut self) -> Result<()> {
        self.validate.call(&mut self.caller, Some(self.label))
    }
    fn paint(&mut self) -> Result<()> {
        self.paint.call(&mut self.caller, Some(self.label))
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn icons<T: 'static>(
    caller: Caller<'_, T>,
    label: Object,
    op: i32,
    value: Object,
    name: Object,
    normal: i32,
    disabled_slot: i32,
    explicit: i32,
    disabled: Option<Func>,
    fire: Option<Func>,
    accessible: Option<Func>,
    width: Option<Func>,
    height: Option<Func>,
    enabled: Option<Func>,
    validate: Option<Func>,
    paint: Option<Func>,
) -> Result<Object> {
    let required =
        |f: Option<Func>| f.ok_or_else(|| wasmtime::Error::msg("missing label icon callback"));
    let mut host = Icons {
        label: label.ok_or_else(|| wasmtime::Error::msg("missing label"))?,
        slots: [normal as usize, disabled_slot as usize],
        explicit: explicit as usize,
        name,
        disabled: required(disabled)?.typed(&caller)?,
        fire: required(fire)?.typed(&caller)?,
        accessible: required(accessible)?.typed(&caller)?,
        width: required(width)?.typed(&caller)?,
        height: required(height)?.typed(&caller)?,
        enabled: required(enabled)?.typed(&caller)?,
        validate: required(validate)?.typed(&caller)?,
        paint: required(paint)?.typed(&caller)?,
        caller,
    };
    if op == 2 {
        host.disabled()
    } else {
        host.change(op == 1, value)?;
        Ok(None)
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn placement<T: 'static>(
    mut caller: Caller<'_, T>,
    source: Object,
    op: i32,
    slot: i32,
    name: Object,
    value: i32,
    check: Option<Func>,
    notify: Option<Func>,
    validate: Option<Func>,
    repaint: Option<Func>,
) -> Result<()> {
    use unjw_swing::controls::LabelPlacementProperty::*;
    let required =
        |f: Option<Func>| f.ok_or_else(|| wasmtime::Error::msg("missing label placement callback"));
    let property = match op {
        0 => Alignment,
        1 => VerticalText,
        2 => HorizontalText,
        _ => Gap,
    };
    let label = source
        .ok_or_else(|| wasmtime::Error::msg("missing label"))?
        .unwrap_rooted_struct(&mut caller)?;
    let old = label
        .payload_field(&mut caller, slot as usize)?
        .unwrap_i32();
    let check = required(check)?.typed::<(Object, i32, Object), i32>(&caller)?;
    let notify = required(notify)?.typed::<(Object, Object, i32, i32), ()>(&caller)?;
    let validate = required(validate)?.typed::<Object, ()>(&caller)?;
    let repaint = required(repaint)?.typed::<Object, ()>(&caller)?;
    property.update(
        &mut caller,
        old,
        value,
        |caller, n| check.call(caller, (source, n, name)),
        |caller, n| label.set_payload_field(caller, slot as usize, Val::I32(n)),
        |caller, a, b| notify.call(caller, (source, name, a, b)),
        |caller| validate.call(caller, source),
        |caller| repaint.call(caller, source),
    )
}
