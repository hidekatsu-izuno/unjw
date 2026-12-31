use super::super::object::{Payload, RootedGcExt};
use super::*;
use unjw_swing::{
    action::*,
    bindings::{BUTTON_KEYS, ButtonActionProperties},
};
use wasmtime::{EqRef, Func, TypedFunc};
type Node = Rooted<EqRef>;
type Object = Option<Node>;
struct Properties<'a, T: 'static> {
    caller: Caller<'a, T>,
    button: Object,
    action: Object,
    keys: Vec<Object>,
    menu_item: bool,
    get: TypedFunc<(Object, Object), Object>,
    enabled: TypedFunc<Object, i32>,
    integer: TypedFunc<Object, i32>,
    boolean: TypedFunc<Object, i32>,
    hidden: TypedFunc<Object, i32>,
    text: TypedFunc<Object, Object>,
    length: TypedFunc<Object, i32>,
    objects: [TypedFunc<(Object, Object), ()>; 4],
    numbers: [TypedFunc<(Object, i32), ()>; 4],
}
impl<T: 'static> ButtonActionProperties for Properties<'_, T> {
    type Object = Node;
    type Error = wasmtime::Error;
    fn menu_item(&self) -> bool {
        self.menu_item
    }
    fn get(&mut self, name: &str) -> Result<Object> {
        let Some(action) = self.action else {
            return Ok(None);
        };
        let i = BUTTON_KEYS
            .iter()
            .position(|&v| v == name)
            .ok_or_else(|| wasmtime::Error::msg("unknown Action property"))?;
        self.get
            .call(&mut self.caller, (Some(action), self.keys[i]))
    }
    fn enabled(&mut self) -> Result<bool> {
        Ok(self.action.is_none() || self.enabled.call(&mut self.caller, self.action)? != 0)
    }
    fn integer(&mut self, n: Node) -> Result<i32> {
        self.integer.call(&mut self.caller, Some(n))
    }
    fn boolean(&mut self, n: Node) -> Result<bool> {
        Ok(self.boolean.call(&mut self.caller, Some(n))? != 0)
    }
    fn hidden(&mut self) -> Result<bool> {
        Ok(self.hidden.call(&mut self.caller, self.button)? != 0)
    }
    fn text_length(&mut self) -> Result<i32> {
        let text = self.text.call(&mut self.caller, self.button)?;
        if text.is_some() {
            self.length.call(&mut self.caller, text)
        } else {
            Ok(0)
        }
    }
    fn set_object(&mut self, name: &str, v: Object) -> Result<()> {
        let i = match name {
            NAME => 0,
            SHORT_DESCRIPTION => 1,
            SMALL_ICON => 2,
            ACTION_COMMAND_KEY => 3,
            _ => unreachable!(),
        };
        self.objects[i].call(&mut self.caller, (self.button, v))
    }
    fn set_number(&mut self, name: &str, v: i32) -> Result<()> {
        let i = match name {
            MNEMONIC_KEY => 0,
            "enabled" => 1,
            SELECTED_KEY => 2,
            DISPLAYED_MNEMONIC_INDEX_KEY => 3,
            _ => unreachable!(),
        };
        self.numbers[i].call(&mut self.caller, (self.button, v))
    }
}
fn required(f: Option<Func>) -> Result<Func> {
    f.ok_or_else(|| wasmtime::Error::msg("missing button Action callback"))
}
#[allow(clippy::too_many_arguments)]
pub(super) fn configure<T: 'static>(
    mut caller: Caller<'_, T>,
    args: Rooted<ArrayRef>,
    flags: i32,
    get: Option<Func>,
    enabled: Option<Func>,
    integer: Option<Func>,
    boolean: Option<Func>,
    hidden: Option<Func>,
    text: Option<Func>,
    length: Option<Func>,
    name: Option<Func>,
    tip: Option<Func>,
    icon: Option<Func>,
    command: Option<Func>,
    mnemonic: Option<Func>,
    enable: Option<Func>,
    select: Option<Func>,
    index: Option<Func>,
) -> Result<()> {
    let mut keys = (0..(BUTTON_KEYS.len() + 3) as u32)
        .map(|i| match args.get(&mut caller, i)?.anyref().flatten() {
            Some(v) => v.rooted_eqref(&mut caller),
            None => Ok(None),
        })
        .collect::<Result<Vec<_>>>()?;
    let changed = keys.pop().flatten();
    let action = keys.pop().flatten();
    let button = keys.pop().flatten();
    let mut host = Properties {
        get: required(get)?.typed(&caller)?,
        enabled: required(enabled)?.typed(&caller)?,
        integer: required(integer)?.typed(&caller)?,
        boolean: required(boolean)?.typed(&caller)?,
        hidden: required(hidden)?.typed(&caller)?,
        text: required(text)?.typed(&caller)?,
        length: required(length)?.typed(&caller)?,
        objects: [
            required(name)?.typed(&caller)?,
            required(tip)?.typed(&caller)?,
            required(icon)?.typed(&caller)?,
            required(command)?.typed(&caller)?,
        ],
        numbers: [
            required(mnemonic)?.typed(&caller)?,
            required(enable)?.typed(&caller)?,
            required(select)?.typed(&caller)?,
            required(index)?.typed(&caller)?,
        ],
        caller,
        button,
        action,
        keys,
        menu_item: flags & 8 != 0,
    };
    if flags & 4 != 0 {
        return host.text_from_action(false);
    }
    let key = if let Some(changed) = changed {
        let mut key = None;
        for (name, v) in BUTTON_KEYS.iter().zip(&host.keys) {
            if let Some(v) = v
                && Rooted::ref_eq(&host.caller, &changed, v)?
            {
                key = Some(*name);
                break;
            }
        }
        if key.is_none() {
            return Ok(());
        }
        key
    } else {
        None
    };
    host.configure(key, flags & 1 != 0, flags & 2 == 0)
}

use unjw_swing::bindings::ButtonActionLink;
type Pair = TypedFunc<(Object, Object), ()>;
struct Link<'a, T: 'static> {
    caller: Caller<'a, T>,
    button: Node,
    property: Object,
    slot: usize,
    listener: usize,
    equals: TypedFunc<(Object, Object), i32>,
    remove: Pair,
    unsubscribe: Pair,
    configure: Pair,
    listeners: TypedFunc<Object, Object>,
    add: Pair,
    create: TypedFunc<(Object, Object), Object>,
    subscribe: Pair,
    fire: TypedFunc<(Object, Object, Object, Object), ()>,
}
impl<T: 'static> Link<'_, T> {
    fn read(&mut self, slot: usize) -> Result<Object> {
        let obj = self.button.unwrap_rooted_struct(&mut self.caller)?;
        match obj
            .payload_field(&mut self.caller, slot)?
            .anyref()
            .flatten()
        {
            Some(v) => v.rooted_eqref(&mut self.caller),
            None => Ok(None),
        }
    }
    fn store(&mut self, slot: usize, value: Object) -> Result<()> {
        let obj = self.button.unwrap_rooted_struct(&mut self.caller)?;
        obj.set_payload_field(
            &mut self.caller,
            slot,
            Val::AnyRef(value.map(|v| v.to_anyref().into())),
        )
    }
}
impl<T: 'static> ButtonActionLink for Link<'_, T> {
    type Node = Node;
    type Error = wasmtime::Error;
    fn action(&mut self) -> Result<Object> {
        self.read(self.slot)
    }
    fn equals(&mut self, old: Node, new: Object) -> Result<bool> {
        Ok(self.equals.call(&mut self.caller, (Some(old), new))? != 0)
    }
    fn store_action(&mut self, v: Object) -> Result<()> {
        self.store(self.slot, v)
    }
    fn disconnect(&mut self, old: Node) -> Result<()> {
        self.remove
            .call(&mut self.caller, (Some(self.button), Some(old)))?;
        let listener = self.read(self.listener)?;
        self.unsubscribe
            .call(&mut self.caller, (Some(old), listener))?;
        self.store(self.listener, None)
    }
    fn configure_button(&mut self, action: Object) -> Result<()> {
        self.configure
            .call(&mut self.caller, (Some(self.button), action))
    }
    fn listens(&mut self, action: Node) -> Result<bool> {
        let Some(list) = self.listeners.call(&mut self.caller, Some(self.button))? else {
            return Ok(false);
        };
        let list = list.unwrap_rooted_array(&mut self.caller)?;
        for i in 0..list.len(&self.caller)? {
            if let Some(v) = list.get(&mut self.caller, i)?.anyref().flatten()
                && let Some(v) = v.rooted_eqref(&mut self.caller)?
                && Rooted::ref_eq(&self.caller, &action, &v)?
            {
                return Ok(true);
            }
        }
        Ok(false)
    }
    fn register(&mut self, action: Node) -> Result<()> {
        self.add
            .call(&mut self.caller, (Some(self.button), Some(action)))
    }
    fn subscribe(&mut self, action: Node) -> Result<()> {
        let listener = self
            .create
            .call(&mut self.caller, (Some(self.button), Some(action)))?;
        self.store(self.listener, listener)?;
        self.subscribe
            .call(&mut self.caller, (Some(action), listener))
    }
    fn notify(&mut self, old: Object, new: Object) -> Result<()> {
        self.fire.call(
            &mut self.caller,
            (Some(self.button), self.property, old, new),
        )
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn replace<T: 'static>(
    caller: Caller<'_, T>,
    button: Object,
    action: Object,
    slot: i32,
    listener: i32,
    property: Object,
    equals: Option<Func>,
    remove: Option<Func>,
    unsubscribe: Option<Func>,
    configure: Option<Func>,
    listeners: Option<Func>,
    add: Option<Func>,
    create: Option<Func>,
    subscribe: Option<Func>,
    fire: Option<Func>,
) -> Result<()> {
    Link {
        button: button.ok_or_else(|| wasmtime::Error::msg("missing button"))?,
        property,
        slot: slot as usize,
        listener: listener as usize,
        equals: required(equals)?.typed(&caller)?,
        remove: required(remove)?.typed(&caller)?,
        unsubscribe: required(unsubscribe)?.typed(&caller)?,
        configure: required(configure)?.typed(&caller)?,
        listeners: required(listeners)?.typed(&caller)?,
        add: required(add)?.typed(&caller)?,
        create: required(create)?.typed(&caller)?,
        subscribe: required(subscribe)?.typed(&caller)?,
        fire: required(fire)?.typed(&caller)?,
        caller,
    }
    .replace(action)
}

pub(super) fn selected<T: 'static>(
    mut caller: Caller<'_, T>,
    button: Object,
    action: Object,
    key: Object,
    get: Option<Func>,
    selected: Option<Func>,
    boolean: Option<Func>,
    put: Option<Func>,
    boxed: Option<Func>,
) -> Result<()> {
    let get = required(get)?.typed::<(Object, Object), Object>(&caller)?;
    let selected = required(selected)?.typed::<Object, i32>(&caller)?;
    let boolean = required(boolean)?.typed::<Object, i32>(&caller)?;
    let put = required(put)?.typed::<(Object, Object, Object), ()>(&caller)?;
    let boxed = required(boxed)?.typed::<i32, Object>(&caller)?;
    unjw_swing::bindings::sync_action_selection(
        &mut caller,
        |c| get.call(c, (action, key)),
        |c| Ok(selected.call(c, button)? != 0),
        |c, v| Ok(boolean.call(c, Some(v))? != 0),
        |c, b| {
            let v = boxed.call(&mut *c, i32::from(b))?;
            put.call(c, (action, key, v))
        },
    )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn command<T: 'static>(
    mut caller: Caller<'_, T>,
    target: Object,
    action: Object,
    changed: Object,
    enabled: Object,
    tip: Object,
    command: Object,
    is_enabled: Option<Func>,
    get: Option<Func>,
    enable: Option<Func>,
    set_tip: Option<Func>,
    set_command: Option<Func>,
) -> Result<()> {
    let read = required(get)?.typed::<(Object, Object), Object>(&caller)?;
    for (key, set) in [(enabled, enable), (tip, set_tip), (command, set_command)] {
        if let (Some(name), Some(k)) = (changed, key)
            && !Rooted::ref_eq(&caller, &name, &k)?
        {
            continue;
        }
        if let (Some(e), Some(k)) = (enabled, key)
            && Rooted::ref_eq(&caller, &e, &k)?
        {
            let value = if action.is_none() {
                1
            } else {
                required(is_enabled)?
                    .typed::<Object, i32>(&caller)?
                    .call(&mut caller, action)?
            };
            required(set)?
                .typed::<(Object, i32), ()>(&caller)?
                .call(&mut caller, (target, value))?;
        } else {
            let value = if action.is_some() {
                read.call(&mut caller, (action, key))?
            } else {
                None
            };
            required(set)?
                .typed::<(Object, Object), ()>(&caller)?
                .call(&mut caller, (target, value))?;
        }
    }
    Ok(())
}
