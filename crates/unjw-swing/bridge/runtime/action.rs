//! Keep property values in the Java heap, including across clone().
use super::super::object::RootedGcExt;
use super::*;
use unjw_swing::action::ArrayTable;
use wasmtime::{EqRef, Func};
type Object = Option<Rooted<EqRef>>;

pub(super) fn properties<T: 'static>(
    mut caller: Caller<'_, T>,
    op: i32,
    entries: Option<Rooted<ArrayRef>>,
    empty: Rooted<ArrayRef>,
    key: Object,
    value: Object,
    equals: Option<Func>,
) -> Result<(Object, Object)> {
    // allKeys supplies local and inherited key snapshots via virtual calls.
    if op == 3 {
        let Some(local) = entries else {
            return Ok((key, None));
        };
        let Some(parent) = key else {
            return Ok((Some(local.to_eqref()), None));
        };
        let parent = parent.to_anyref().unwrap_rooted_array(&mut caller)?;
        let mut read = |array: Rooted<ArrayRef>| -> Result<Vec<Object>> {
            (0..array.len(&caller)?)
                .map(|i| match array.get(&mut caller, i)?.anyref().flatten() {
                    None => Ok(None),
                    Some(v) => v.rooted_eqref(&mut caller),
                })
                .collect()
        };
        let local = read(local)?;
        let inherited = read(parent)?;
        let equals = equals
            .ok_or_else(|| wasmtime::Error::msg("missing map equality"))?
            .typed::<(Object, Object), i32>(&caller)?;
        let merged = unjw_swing::action::merge_map_keys(local, inherited, |a, b| {
            equals.call(&mut caller, (*a, *b)).map(|v| v != 0)
        })?;
        let elements: Vec<_> = merged
            .into_iter()
            .map(|v| Val::AnyRef(v.map(|r| r.to_anyref().into())))
            .collect();
        let ty = empty.ty(&caller)?;
        let pre = ArrayRefPre::new(&mut caller, ty);
        return Ok((
            Some(ArrayRef::new_fixed(&mut caller, &pre, &elements)?.to_eqref()),
            None,
        ));
    }
    // ActionMap.keys returns null once its last entry is removed.
    let removing_action = op == 4;
    let op = if removing_action { 1 } else { op };
    let mut pairs = Vec::new();
    if let Some(entries) = entries {
        let length = entries.len(&caller)?;
        let mut element = |i| -> Result<Object> {
            match entries.get(&mut caller, i)?.anyref().flatten() {
                None => Ok(None),
                Some(v) => v.rooted_eqref(&mut caller),
            }
        };
        for i in (0..length).step_by(2) {
            pairs.push((element(i)?, element(i + 1)?));
        }
    } else if op != 1 {
        return Ok((None, None));
    }
    let mut table = ArrayTable::from_unique_pairs(pairs);
    let mut old = None;
    if op != 2 {
        let equals = equals
            .ok_or_else(|| wasmtime::Error::msg("missing property equality"))?
            .typed::<(Object, Object), i32>(&caller)?;
        let found = table.try_index(&key, |a, b| {
            equals.call(&mut caller, (*a, *b)).map(|x| x != 0)
        })?;
        if op == 0 {
            return Ok((None, found.and_then(|i| table.pairs().nth(i)?.1)));
        }
        old = table.update_at(found, key, value.map(Some)).flatten();
    }
    if removing_action && table.pairs().next().is_none() {
        return Ok((None, old));
    }
    let mut elements = vec![];
    for &(name, value) in table.pairs() {
        elements.push(Val::AnyRef(name.map(|r| r.to_anyref().into())));
        if op == 1 {
            elements.push(Val::AnyRef(value.map(|r| r.to_anyref().into())));
        }
    }
    let ty = empty.ty(&caller)?;
    let pre = ArrayRefPre::new(&mut caller, ty);
    let result = ArrayRef::new_fixed(&mut caller, &pre, &elements)?;
    Ok((Some(result.to_eqref()), old))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn bindings<T: 'static>(
    mut caller: Caller<'_, T>,
    op: i32,
    stroke: Object,
    focus: Object,
    ancestor: Object,
    window: Object,
    actions: Object,
    empty: Rooted<ArrayRef>,
    get: Option<Func>,
    keys: Option<Func>,
    clear: Option<Func>,
    remove: Option<Func>,
    get_action: Option<Func>,
    clear_actions: Option<Func>,
    remove_action: Option<Func>,
) -> Result<(i32, Object)> {
    use unjw_swing::bindings::{first_binding, for_each_condition, registered_strokes};
    let inputs = [focus, ancestor, window];
    let required = |f: Option<Func>| f.ok_or_else(|| wasmtime::Error::msg("missing map callback"));
    let get = required(get)?.typed::<(Object, Object), Object>(&caller)?;
    match op {
        0 => {
            let keys = required(keys)?.typed::<Object, Object>(&caller)?;
            let strokes = registered_strokes(|condition| -> Result<Vec<Val>> {
                let input = inputs[condition as usize];
                if input.is_none() {
                    return Ok(vec![]);
                }
                let Some(keys) = keys.call(&mut caller, input)? else {
                    return Ok(vec![]);
                };
                let array = keys.to_anyref().unwrap_rooted_array(&mut caller)?;
                super::super::object::rooted_elems(&array, &mut caller)
            })?;
            let ty = empty.ty(&caller)?;
            let pre = ArrayRefPre::new(&mut caller, ty);
            Ok((
                0,
                Some(ArrayRef::new_fixed(&mut caller, &pre, &strokes)?.to_eqref()),
            ))
        }
        1 | 2 => {
            if op == 2 && actions.is_none() {
                return Ok((-1, None));
            }
            let found = first_binding(|condition| {
                let input = inputs[condition as usize];
                if input.is_none() {
                    return Ok(None);
                }
                get.call(&mut caller, (input, stroke))
            })?;
            let Some((condition, binding)) = found else {
                return Ok((-1, None));
            };
            let action = if op == 2 {
                required(get_action)?
                    .typed::<(Object, Object), Object>(&caller)?
                    .call(&mut caller, (actions, Some(binding)))?
            } else {
                None
            };
            Ok((condition as i32, action))
        }
        3 => {
            let clear = required(clear)?.typed::<Object, ()>(&caller)?;
            for input in inputs.into_iter().flatten() {
                clear.call(&mut caller, Some(input))?;
            }
            if actions.is_some() {
                required(clear_actions)?
                    .typed::<Object, ()>(&caller)?
                    .call(&mut caller, actions)?;
            }
            Ok((0, None))
        }
        4 => {
            let remove = required(remove)?.typed::<(Object, Object), ()>(&caller)?;
            let remove_action = required(remove_action)?.typed::<(Object, Object), ()>(&caller)?;
            for_each_condition(|condition| {
                let input = inputs[condition as usize];
                if input.is_none() {
                    return Ok(());
                }
                let binding = get.call(&mut caller, (input, stroke))?;
                if actions.is_some() && binding.is_some() {
                    remove_action.call(&mut caller, (actions, binding))?;
                }
                remove.call(&mut caller, (input, stroke))
            })?;
            Ok((0, None))
        }
        _ => Err(wasmtime::Error::msg("unknown JComponent key operation")),
    }
}

struct Notification<'a, T: 'static> {
    caller: Caller<'a, T>,
    action: Object,
    event: Object,
    sender: Object,
    modifiers: i32,
    standin: bool,
    accepts: wasmtime::TypedFunc<(Object, Object), i32>,
    command: wasmtime::TypedFunc<Object, Object>,
    character: wasmtime::TypedFunc<Object, Object>,
    perform: wasmtime::TypedFunc<(Object, Object, Object, Object, i32), ()>,
    toggle: wasmtime::TypedFunc<(Object, Object), ()>,
}
impl<T: 'static> unjw_swing::bindings::ActionDelivery for Notification<'_, T> {
    type Error = wasmtime::Error;
    type Command = Rooted<EqRef>;
    fn accepts_sender(&mut self) -> Result<bool> {
        Ok(self
            .accepts
            .call(&mut self.caller, (self.action, self.sender))?
            != 0)
    }
    fn command(&mut self) -> Result<Object> {
        self.command.call(&mut self.caller, self.action)
    }
    fn is_standin(&self) -> bool {
        self.standin
    }
    fn character_command(&mut self) -> Result<Object> {
        self.character.call(&mut self.caller, self.event)
    }
    fn perform(&mut self, command: Object) -> Result<()> {
        self.perform.call(
            &mut self.caller,
            (
                self.action,
                self.sender,
                command,
                self.event,
                self.modifiers,
            ),
        )
    }
    fn update_toggle_source(&mut self) -> Result<()> {
        self.toggle
            .call(&mut self.caller, (self.action, self.event))
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn notify<T: 'static>(
    caller: Caller<'_, T>,
    action: Object,
    event: Object,
    sender: Object,
    modifiers: i32,
    standin: i32,
    accepts: Option<Func>,
    command: Option<Func>,
    character: Option<Func>,
    perform: Option<Func>,
    toggle: Option<Func>,
) -> Result<i32> {
    let required =
        |f: Option<Func>| f.ok_or_else(|| wasmtime::Error::msg("missing action callback"));
    let mut notification = Notification {
        accepts: required(accepts)?.typed(&caller)?,
        command: required(command)?.typed(&caller)?,
        character: required(character)?.typed(&caller)?,
        perform: required(perform)?.typed(&caller)?,
        toggle: required(toggle)?.typed(&caller)?,
        caller,
        action,
        event,
        sender,
        modifiers,
        standin: standin != 0,
    };
    Ok(i32::from(unjw_swing::bindings::notify_action(
        &mut notification,
    )?))
}

pub(super) fn ui_parent<T: 'static>(
    mut caller: Caller<'_, T>,
    root: Object,
    parent: Option<Func>,
    test: Option<Func>,
) -> Result<(Object, Object)> {
    let Some(root) = root else {
        return Ok((None, None));
    };
    let parent = parent
        .ok_or_else(|| wasmtime::Error::msg("missing map parent"))?
        .typed::<Object, Object>(&caller)?;
    let test = test
        .ok_or_else(|| wasmtime::Error::msg("missing UI parent test"))?
        .typed::<(Object, Object), i32>(&caller)?;
    let (map, ui) = unjw_swing::action::ui_parent_link(root, |map| -> Result<_> {
        let next = parent.call(&mut caller, Some(*map))?;
        let installed = next.is_some() && test.call(&mut caller, (Some(*map), next))? != 0;
        Ok((next, installed))
    })?;
    Ok((Some(map), ui))
}

struct Route<'a, T: 'static> {
    caller: Caller<'a, T>,
    event: Object,
    pressed: i32,
    stroke: Object,
    swing: wasmtime::TypedFunc<Object, i32>,
    parent: wasmtime::TypedFunc<Object, Object>,
    dispatch: wasmtime::TypedFunc<(Object, Object, Object, i32, i32), i32>,
}
impl<T: 'static> unjw_swing::bindings::KeyRoute for Route<'_, T> {
    type Error = wasmtime::Error;
    type Node = Rooted<EqRef>;
    fn is_swing(&mut self, node: Self::Node) -> Result<bool> {
        Ok(self.swing.call(&mut self.caller, Some(node))? != 0)
    }
    fn parent(&mut self, node: Self::Node) -> Result<Object> {
        self.parent.call(&mut self.caller, Some(node))
    }
    fn dispatch(
        &mut self,
        node: Self::Node,
        condition: unjw_swing::bindings::Condition,
    ) -> Result<bool> {
        Ok(self.dispatch.call(
            &mut self.caller,
            (
                Some(node),
                self.stroke,
                self.event,
                condition as i32,
                self.pressed,
            ),
        )? != 0)
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn route<T: 'static>(
    caller: Caller<'_, T>,
    node: Object,
    event: Object,
    pressed: i32,
    stroke: Object,
    swing: Option<Func>,
    parent: Option<Func>,
    dispatch: Option<Func>,
) -> Result<i32> {
    let required =
        |f: Option<Func>| f.ok_or_else(|| wasmtime::Error::msg("missing key route callback"));
    let mut route = Route {
        swing: required(swing)?.typed(&caller)?,
        parent: required(parent)?.typed(&caller)?,
        dispatch: required(dispatch)?.typed(&caller)?,
        caller,
        event,
        pressed,
        stroke,
    };
    Ok(i32::from(unjw_swing::bindings::route_key(
        &mut route, node,
    )?))
}

use unjw_swing::bindings::KeyEventRuntime;
use wasmtime::TypedFunc;

struct Keys<'a, T: 'static> {
    caller: Caller<'a, T>,
    target: Object,
    event: Object,
    listeners: TypedFunc<(Object, Object), ()>,
    consumed: TypedFunc<Object, i32>,
    component: TypedFunc<(Object, Object), ()>,
    id: TypedFunc<Object, i32>,
    code: TypedFunc<Object, i32>,
    read: TypedFunc<(), Object>,
    write: TypedFunc<Object, ()>,
    route: TypedFunc<(Object, Object), i32>,
    consume: TypedFunc<Object, ()>,
    array: Option<Rooted<ArrayRef>>,
}
impl<T: 'static> KeyEventRuntime for Keys<'_, T> {
    type Error = wasmtime::Error;
    fn notify_listeners(&mut self) -> Result<()> {
        self.listeners
            .call(&mut self.caller, (self.target, self.event))
    }
    fn consumed(&mut self) -> Result<bool> {
        Ok(self.consumed.call(&mut self.caller, self.event)? != 0)
    }
    fn component_key(&mut self) -> Result<()> {
        self.component
            .call(&mut self.caller, (self.target, self.event))
    }
    fn key(&mut self) -> Result<(i32, i32)> {
        Ok((
            self.id.call(&mut self.caller, self.event)?,
            self.code.call(&mut self.caller, self.event)?,
        ))
    }
    fn pressed_keys(&mut self) -> Result<Vec<i32>> {
        let c = &mut self.caller;
        let array = self
            .read
            .call(&mut *c, ())?
            .ok_or_else(|| wasmtime::Error::msg("missing pressed keys"))?
            .to_anyref()
            .unwrap_rooted_array(&mut *c)?;
        self.array = Some(array);
        (0..array.len(&*c)?)
            .map(|i| Ok(array.get(&mut *c, i)?.unwrap_i32()))
            .collect()
    }
    fn replace_pressed_keys(&mut self, codes: Vec<i32>) -> Result<()> {
        let c = &mut self.caller;
        let ty = self
            .array
            .ok_or_else(|| wasmtime::Error::msg("pressed keys were not read"))?
            .ty(&*c)?;
        let pre = ArrayRefPre::new(&mut *c, ty);
        let values = codes.into_iter().map(Val::I32).collect::<Vec<_>>();
        let array = ArrayRef::new_fixed(&mut *c, &pre, &values)?;
        self.write.call(&mut *c, Some(array.to_eqref()))
    }
    fn process_bindings(&mut self) -> Result<bool> {
        Ok(self
            .route
            .call(&mut self.caller, (self.target, self.event))?
            != 0)
    }
    fn consume(&mut self) -> Result<()> {
        self.consume.call(&mut self.caller, self.event)
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn key_event<T: 'static>(
    caller: Caller<'_, T>,
    target: Object,
    event: Object,
    listeners: Option<Func>,
    consumed: Option<Func>,
    component: Option<Func>,
    id: Option<Func>,
    code: Option<Func>,
    read: Option<Func>,
    write: Option<Func>,
    route: Option<Func>,
    consume: Option<Func>,
) -> Result<()> {
    let cb = |f: Option<Func>| f.ok_or_else(|| wasmtime::Error::msg("missing key event callback"));
    Keys {
        target,
        event,
        listeners: cb(listeners)?.typed(&caller)?,
        consumed: cb(consumed)?.typed(&caller)?,
        component: cb(component)?.typed(&caller)?,
        id: cb(id)?.typed(&caller)?,
        code: cb(code)?.typed(&caller)?,
        read: cb(read)?.typed(&caller)?,
        write: cb(write)?.typed(&caller)?,
        route: cb(route)?.typed(&caller)?,
        consume: cb(consume)?.typed(&caller)?,
        array: None,
        caller,
    }
    .process_key_event()
}
