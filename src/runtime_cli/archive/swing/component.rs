//! Application-installed UI delegates and popup lookup.
use super::super::object::{Payload, RootedGcExt};
use super::*;
use wasmtime::{EqRef, Func, TypedFunc};
type Object = Option<Rooted<EqRef>>;
fn callback(f: Option<Func>) -> Result<Func> {
    f.ok_or_else(|| wasmtime::Error::msg("missing Swing component callback"))
}
#[allow(clippy::too_many_arguments)]
pub(super) fn button_margin<T: 'static>(
    mut caller: Caller<'_, T>,
    button: Object,
    slot: i32,
    cache: i32,
    old: Object,
    old_ui: i32,
    proposed: Object,
    proposed_ui: i32,
    default: Object,
    property: Object,
    notify: Option<Func>,
    equal: Option<Func>,
    validate: Option<Func>,
    repaint: Option<Func>,
) -> Result<()> {
    let obj = button
        .ok_or_else(|| wasmtime::Error::msg("missing button"))?
        .unwrap_rooted_struct(&mut caller)?;
    let notify = callback(notify)?.typed::<(Object, Object, Object, Object), ()>(&caller)?;
    let equal = callback(equal)?.typed::<(Object, Object), i32>(&caller)?;
    let validate = callback(validate)?.typed::<Object, ()>(&caller)?;
    let repaint = callback(repaint)?.typed::<Object, ()>(&caller)?;
    unjw_swing::controls::change_button_margin(
        &mut caller,
        old,
        old_ui != 0,
        proposed,
        proposed_ui != 0,
        default,
        |caller, saved, next| {
            for (index, v) in [(cache, saved), (slot, next)] {
                obj.set_payload_field(
                    &mut *caller,
                    index as usize,
                    Val::AnyRef(v.map(|v| v.to_anyref().into())),
                )?;
            }
            Ok(())
        },
        |caller, before, after| notify.call(caller, (button, property, before, after)),
        |caller, a, b| Ok(equal.call(caller, (Some(a), b))? != 0),
        |caller| {
            validate.call(&mut *caller, button)?;
            repaint.call(caller, button)
        },
    )
}

pub(super) fn accessible_button<T: 'static>(
    mut caller: Caller<'_, T>,
    button: Object,
    value: Object,
    number: Option<Func>,
    select: Option<Func>,
) -> Result<i32> {
    let number = callback(number)?.typed::<Object, i32>(&caller)?;
    let select = callback(select)?.typed::<(Object, i32), ()>(&caller)?;
    let result = unjw_swing::accessible::accessible_button_value(
        &mut caller,
        value,
        |caller, v| number.call(caller, Some(v)),
        |caller, selected| select.call(caller, (button, i32::from(selected))),
    )?;
    Ok(i32::from(result))
}

pub(super) fn set_ui<T: 'static>(
    mut caller: Caller<'_, T>,
    component: Object,
    slot: i32,
    new: Object,
    uninstall: Option<Func>,
    install: Option<Func>,
) -> Result<()> {
    let component = component.ok_or_else(|| wasmtime::Error::msg("missing component"))?;
    let target = component.unwrap_rooted_struct(&mut caller)?;
    let field = target.payload_field(&mut caller, slot as usize)?;
    let current = match field.anyref().flatten() {
        Some(old) => old.rooted_eqref(&mut caller)?,
        None => None,
    };
    let uninstall = callback(uninstall)?.typed::<(Object, Object), ()>(&caller)?;
    let install = callback(install)?.typed::<(Object, Object), ()>(&caller)?;
    unjw_swing::plaf::replace_ui(
        &mut caller,
        current,
        new,
        |caller, old| uninstall.call(caller, (Some(old), Some(component))),
        |caller, next| {
            target.set_payload_field(
                caller,
                slot as usize,
                Val::AnyRef(next.map(|v| v.to_anyref().into())),
            )
        },
        |caller, new| install.call(caller, (Some(new), Some(component))),
    )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn popup_menu<T: 'static>(
    mut caller: Caller<'_, T>,
    source: Object,
    popup: Object,
    inherits: i32,
    swing: Object,
    window: Object,
    applet: Object,
    parent: Option<Func>,
    instance: Option<Func>,
    inherited: Option<Func>,
) -> Result<Object> {
    if popup.is_some() || inherits == 0 {
        return Ok(popup);
    }
    let parent = callback(parent)?.typed::<Object, Object>(&caller)?;
    let instance = callback(instance)?.typed::<(Object, Object), i32>(&caller)?;
    let inherited = callback(inherited)?.typed::<Object, Object>(&caller)?;
    let mut node = parent.call(&mut caller, source)?;
    while node.is_some() {
        if instance.call(&mut caller, (swing, node))? != 0 {
            return inherited.call(&mut caller, node);
        }
        if instance.call(&mut caller, (window, node))? != 0
            || instance.call(&mut caller, (applet, node))? != 0
        {
            break;
        }
        node = parent.call(&mut caller, node)?;
    }
    Ok(None)
}
pub(super) fn component_size<T: 'static>(
    mut caller: Caller<'_, T>,
    explicit: i32,
    component: Object,
    ui: Object,
    measure: Option<Func>,
    container: Option<Func>,
) -> Result<Object> {
    unjw_swing::component_size(
        &mut caller,
        explicit != 0,
        |caller| match ui {
            Some(_) => callback(measure)?
                .typed::<(Object, Object), Object>(&*caller)?
                .call(caller, (ui, component)),
            None => Ok(None),
        },
        |caller| {
            callback(container)?
                .typed::<Object, Object>(&*caller)?
                .call(caller, component)
        },
    )
}
#[allow(clippy::too_many_arguments)]
pub(super) fn visible_rectangle<T: 'static>(
    mut caller: Caller<'_, T>,
    component: Object,
    output: Object,
    window: Object,
    applet: Object,
    parent: Option<Func>,
    instance: Option<Func>,
    bounds: Option<Func>,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    set_bounds: Option<Func>,
) -> Result<()> {
    use unjw_swing::Rectangle;
    let parent = callback(parent)?.typed::<Object, Object>(&caller)?;
    let instance = callback(instance)?.typed::<(Object, Object), i32>(&caller)?;
    let bounds = callback(bounds)?.typed::<Object, Object>(&caller)?;
    let set_bounds = callback(set_bounds)?.typed::<(Object, i32, i32, i32, i32), ()>(&caller)?;
    let mut path = Vec::new();
    let mut current = component;
    loop {
        let next = parent.call(&mut caller, current)?;
        let rect = bounds
            .call(&mut caller, current)?
            .ok_or_else(|| wasmtime::Error::msg("missing component bounds"))?
            .unwrap_rooted_struct(&mut caller)?;
        let mut read = |index: i32| -> Result<i32> {
            rect.payload_field(&mut caller, index as usize)?
                .i32()
                .ok_or_else(|| wasmtime::Error::msg("invalid rectangle field"))
        };
        path.push(Rectangle::new(
            read(x)?,
            read(y)?,
            read(width)?,
            read(height)?,
        ));
        if next.is_none()
            || instance.call(&mut caller, (window, next))? != 0
            || instance.call(&mut caller, (applet, next))? != 0
        {
            break;
        }
        current = next;
    }
    let r = Rectangle::visible_in_hierarchy(&path).expect("component path");
    set_bounds.call(&mut caller, (output, r.x, r.y, r.width, r.height))
}

struct Paint<'a, T: 'static> {
    caller: Caller<'a, T>,
    component: Object,
    prepare: TypedFunc<(Object, Object), Object>,
    create: TypedFunc<Object, Object>,
    clip: TypedFunc<Object, Object>,
    set_clip: TypedFunc<(Object, i32, i32, i32, i32), ()>,
    body: TypedFunc<(Object, Object), ()>,
    border: TypedFunc<(Object, Object), ()>,
    children: TypedFunc<(Object, Object), ()>,
    dispose: TypedFunc<Object, ()>,
}

impl<T: 'static> unjw_swing::graphics::ComponentPaint for Paint<'_, T> {
    type Surface = Object;
    type Error = wasmtime::Error;
    fn component_graphics(&mut self, source: Object) -> Result<Object> {
        self.prepare
            .call(&mut self.caller, (self.component, source))
    }
    fn create(&mut self, source: Object) -> Result<Object> {
        self.create.call(&mut self.caller, source)
    }
    fn has_clip(&mut self, s: Object) -> Result<bool> {
        Ok(self.clip.call(&mut self.caller, s)?.is_some())
    }
    fn set_clip(&mut self, s: Object, r: unjw_swing::Rectangle) -> Result<()> {
        self.set_clip
            .call(&mut self.caller, (s, r.x, r.y, r.width, r.height))
    }
    fn paint_component(&mut self, s: Object) -> Result<()> {
        self.body.call(&mut self.caller, (self.component, s))
    }
    fn paint_border(&mut self, s: Object) -> Result<()> {
        self.border.call(&mut self.caller, (self.component, s))
    }
    fn paint_children(&mut self, s: Object) -> Result<()> {
        self.children.call(&mut self.caller, (self.component, s))
    }
    fn dispose(&mut self, s: Object) -> Result<()> {
        self.dispose.call(&mut self.caller, s)
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn paint<T: 'static>(
    caller: Caller<'_, T>,
    component: Object,
    g: Object,
    w: i32,
    h: i32,
    prepare: Option<Func>,
    create: Option<Func>,
    clip: Option<Func>,
    set_clip: Option<Func>,
    body: Option<Func>,
    border: Option<Func>,
    children: Option<Func>,
    dispose: Option<Func>,
) -> Result<()> {
    let mut host = Paint {
        component,
        prepare: callback(prepare)?.typed(&caller)?,
        create: callback(create)?.typed(&caller)?,
        clip: callback(clip)?.typed(&caller)?,
        set_clip: callback(set_clip)?.typed(&caller)?,
        body: callback(body)?.typed(&caller)?,
        border: callback(border)?.typed(&caller)?,
        children: callback(children)?.typed(&caller)?,
        dispose: callback(dispose)?.typed(&caller)?,
        caller,
    };
    unjw_swing::graphics::paint_component_tree(
        &mut host,
        g,
        unjw_swing::panes::Dimension::new(w, h),
    )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn paint_children<T: 'static>(
    mut caller: Caller<'_, T>,
    component: Object,
    graphics: Object,
    count: i32,
    get: Option<Func>,
    visible: Option<Func>,
    x: Option<Func>,
    y: Option<Func>,
    w: Option<Func>,
    h: Option<Func>,
    intersects: Option<Func>,
    create: Option<Func>,
    render: Option<Func>,
    dispose: Option<Func>,
) -> Result<()> {
    let get = callback(get)?.typed::<(Object, i32), Object>(&caller)?;
    let visible = callback(visible)?.typed::<Object, i32>(&caller)?;
    let x = callback(x)?.typed::<Object, i32>(&caller)?;
    let y = callback(y)?.typed::<Object, i32>(&caller)?;
    let w = callback(w)?.typed::<Object, i32>(&caller)?;
    let h = callback(h)?.typed::<Object, i32>(&caller)?;
    let intersects = callback(intersects)?.typed::<(Object, i32, i32, i32, i32), i32>(&caller)?;
    let create = callback(create)?.typed::<(Object, i32, i32, i32, i32), Object>(&caller)?;
    let render = callback(render)?.typed::<(Object, Object), ()>(&caller)?;
    let dispose = callback(dispose)?.typed::<Object, ()>(&caller)?;
    for index in (0..count).rev() {
        let mut scope = wasmtime::RootScope::new(&mut caller);
        let child = get.call(&mut scope, (component, index))?;
        if child.is_none() || visible.call(&mut scope, child)? == 0 {
            continue;
        }
        let bounds = (
            graphics,
            x.call(&mut scope, child)?,
            y.call(&mut scope, child)?,
            w.call(&mut scope, child)?,
            h.call(&mut scope, child)?,
        );
        if bounds.3 <= 0 || bounds.4 <= 0 || intersects.call(&mut scope, bounds)? == 0 {
            continue;
        }
        let copy = create.call(&mut scope, bounds)?;
        let result = render.call(&mut scope, (child, copy));
        dispose.call(&mut scope, copy)?;
        result?;
    }
    Ok(())
}

use unjw_swing::graphics::VisualProperty;
struct Visual<'a, T: 'static> {
    caller: Caller<'a, T>,
    component: Rooted<EqRef>,
    context: usize,
    name: Object,
    get: TypedFunc<Object, Object>,
    set: TypedFunc<(Object, Object), ()>,
    equals: Option<TypedFunc<(Object, Object), i32>>,
    fire: TypedFunc<(Object, Object, Object, Object), ()>,
    validate: TypedFunc<Object, ()>,
    paint: TypedFunc<Object, ()>,
}
impl<T: 'static> VisualProperty for Visual<'_, T> {
    type Value = Rooted<EqRef>;
    type Error = wasmtime::Error;
    fn get(&mut self) -> Result<Object> {
        self.get.call(&mut self.caller, Some(self.component))
    }
    fn assign(&mut self, value: Object) -> Result<()> {
        self.set
            .call(&mut self.caller, (Some(self.component), value))
    }
    fn equal(&mut self, first: Rooted<EqRef>, other: Object) -> Result<bool> {
        if let Some(equals) = &self.equals {
            Ok(equals.call(&mut self.caller, (Some(first), other))? != 0)
        } else if let Some(other) = other {
            Rooted::ref_eq(&self.caller, &first, &other)
        } else {
            Ok(false)
        }
    }
    fn visible_data(&mut self, old: Object) -> Result<()> {
        let component = self.component.unwrap_rooted_struct(&mut self.caller)?;
        let field = component.payload_field(&mut self.caller, self.context)?;
        if let Some(context) = field.anyref().flatten() {
            let context = context.rooted_eqref(&mut self.caller)?;
            let new = self.get()?;
            self.fire
                .call(&mut self.caller, (context, self.name, old, new))?;
        }
        Ok(())
    }
    fn revalidate(&mut self) -> Result<()> {
        self.validate.call(&mut self.caller, Some(self.component))
    }
    fn repaint(&mut self) -> Result<()> {
        self.paint.call(&mut self.caller, Some(self.component))
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn visual<T: 'static>(
    caller: Caller<'_, T>,
    component: Object,
    value: Object,
    context: i32,
    name: Object,
    get: Option<Func>,
    set: Option<Func>,
    equals: Option<Func>,
    fire: Option<Func>,
    validate: Option<Func>,
    paint: Option<Func>,
) -> Result<()> {
    let font = equals.is_none();
    Visual {
        component: component.ok_or_else(|| wasmtime::Error::msg("missing visual component"))?,
        context: context as usize,
        name,
        get: callback(get)?.typed(&caller)?,
        set: callback(set)?.typed(&caller)?,
        equals: equals.map(|f| f.typed(&caller)).transpose()?,
        fire: callback(fire)?.typed(&caller)?,
        validate: callback(validate)?.typed(&caller)?,
        paint: callback(paint)?.typed(&caller)?,
        caller,
    }
    .change(value, font)
}

use unjw_swing::graphics::Visibility;
struct VisibilityHost<'a, T: 'static> {
    caller: Caller<'a, T>,
    component: Object,
    swing: Object,
    visible: TypedFunc<Object, i32>,
    showing: TypedFunc<Object, i32>,
    assign: TypedFunc<(Object, i32), ()>,
    hide: TypedFunc<Object, ()>,
    parent: TypedFunc<Object, Object>,
    bounds: TypedFunc<Object, Object>,
    repaint: TypedFunc<(Object, i32, i32, i32, i32), ()>,
    validate: TypedFunc<Object, ()>,
    root: TypedFunc<Object, i32>,
    instance: TypedFunc<(Object, Object), i32>,
    slots: [i32; 4],
}
impl<T: 'static> Visibility for VisibilityHost<'_, T> {
    type Error = wasmtime::Error;
    fn visible(&mut self) -> Result<bool> {
        Ok(self.visible.call(&mut self.caller, self.component)? != 0)
    }
    fn showing(&mut self) -> Result<bool> {
        Ok(self.showing.call(&mut self.caller, self.component)? != 0)
    }
    fn awt_visible(&mut self, show: bool) -> Result<()> {
        self.assign
            .call(&mut self.caller, (self.component, i32::from(show)))
    }
    fn awt_hide(&mut self) -> Result<()> {
        self.hide.call(&mut self.caller, self.component)
    }
    fn repaint_parent(&mut self) -> Result<()> {
        let parent = self.parent.call(&mut self.caller, self.component)?;
        if parent.is_some() {
            let rect = self
                .bounds
                .call(&mut self.caller, self.component)?
                .ok_or_else(|| wasmtime::Error::msg("missing visible bounds"))?
                .unwrap_rooted_struct(&mut self.caller)?;
            let mut values = [0; 4];
            for (index, value) in self.slots.into_iter().zip(&mut values) {
                *value = rect
                    .payload_field(&mut self.caller, index as usize)?
                    .i32()
                    .ok_or_else(|| wasmtime::Error::msg("invalid visible bounds"))?;
            }
            let [x, y, w, h] = values;
            self.repaint.call(&mut self.caller, (parent, x, y, w, h))?;
        }
        Ok(())
    }
    fn revalidate(&mut self) -> Result<()> {
        self.validate.call(&mut self.caller, self.component)
    }
    fn validate_root(&mut self) -> Result<bool> {
        Ok(self.root.call(&mut self.caller, self.component)? != 0)
    }
    fn revalidate_parent(&mut self) -> Result<()> {
        let parent = self.parent.call(&mut self.caller, self.component)?;
        if self.instance.call(&mut self.caller, (self.swing, parent))? != 0 {
            self.validate.call(&mut self.caller, parent)?;
        }
        Ok(())
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn visibility<T: 'static>(
    caller: Caller<'_, T>,
    component: Object,
    flag: i32,
    swing: Object,
    visible: Option<Func>,
    showing: Option<Func>,
    assign: Option<Func>,
    hide: Option<Func>,
    parent: Option<Func>,
    bounds: Option<Func>,
    repaint: Option<Func>,
    validate: Option<Func>,
    root: Option<Func>,
    instance: Option<Func>,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
) -> Result<()> {
    let mut host = VisibilityHost {
        component,
        swing,
        visible: callback(visible)?.typed(&caller)?,
        showing: callback(showing)?.typed(&caller)?,
        assign: callback(assign)?.typed(&caller)?,
        hide: callback(hide)?.typed(&caller)?,
        parent: callback(parent)?.typed(&caller)?,
        bounds: callback(bounds)?.typed(&caller)?,
        repaint: callback(repaint)?.typed(&caller)?,
        validate: callback(validate)?.typed(&caller)?,
        root: callback(root)?.typed(&caller)?,
        instance: callback(instance)?.typed(&caller)?,
        slots: [x, y, w, h],
        caller,
    };
    if flag < 0 {
        host.hide()
    } else {
        host.set_visible(flag != 0)
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn button_icon<T: 'static>(
    mut caller: Caller<'_, T>,
    button: Object,
    op: i32,
    slot: i32,
    clear: i32,
    new: Object,
    property: Object,
    fire: Option<Func>,
    accessible: Option<Func>,
    rollover: Option<Func>,
    width: Option<Func>,
    height: Option<Func>,
    validate: Option<Func>,
    enabled: Option<Func>,
    selected: Option<Func>,
    model: Option<Func>,
    pressed: Option<Func>,
    paint: Option<Func>,
) -> Result<()> {
    use unjw_swing::controls::ButtonIcon::*;
    let kind = match op {
        0 => Normal,
        1 => Pressed,
        2 => Selected,
        3 => Rollover,
        4 => RolloverSelected,
        5 => Disabled,
        _ => DisabledSelected,
    };
    let obj = button
        .ok_or_else(|| wasmtime::Error::msg("missing button"))?
        .unwrap_rooted_struct(&mut caller)?;
    let old = match obj
        .payload_field(&mut caller, slot as usize)?
        .anyref()
        .flatten()
    {
        Some(v) => v.rooted_eqref(&mut caller)?,
        None => None,
    };
    let changed = match (old, new) {
        (Some(a), Some(b)) => !Rooted::ref_eq(&caller, &a, &b)?,
        _ => old.is_some() != new.is_some(),
    };
    let fire = callback(fire)?.typed::<(Object, Object, Object, Object), ()>(&caller)?;
    let accessible = callback(accessible)?.typed::<(Object, Object, Object), ()>(&caller)?;
    let rollover = callback(rollover)?.typed::<(Object, i32), ()>(&caller)?;
    let width = callback(width)?.typed::<Object, i32>(&caller)?;
    let height = callback(height)?.typed::<Object, i32>(&caller)?;
    let validate = callback(validate)?.typed::<Object, ()>(&caller)?;
    let enabled = callback(enabled)?.typed::<Object, i32>(&caller)?;
    let selected = callback(selected)?.typed::<Object, i32>(&caller)?;
    let model = callback(model)?.typed::<Object, Object>(&caller)?;
    let pressed = callback(pressed)?.typed::<Object, i32>(&caller)?;
    let paint = callback(paint)?.typed::<Object, ()>(&caller)?;
    kind.replace(
        &mut caller,
        changed,
        |c, reset| {
            obj.set_payload_field(
                &mut *c,
                slot as usize,
                Val::AnyRef(new.map(|v| v.to_anyref().into())),
            )?;
            if reset && clear >= 0 {
                obj.set_payload_field(c, clear as usize, Val::AnyRef(None))?;
            }
            Ok(())
        },
        |c| {
            fire.call(&mut *c, (button, property, old, new))?;
            accessible.call(c, (button, old, new))
        },
        |c| rollover.call(c, (button, 1)),
        |c| {
            if old.is_none()
                || new.is_none()
                || width.call(&mut *c, new)? != width.call(&mut *c, old)?
                || height.call(&mut *c, new)? != height.call(&mut *c, old)?
            {
                validate.call(c, button)?;
            }
            Ok(())
        },
        |c| Ok(enabled.call(c, button)? != 0),
        |c| Ok(selected.call(c, button)? != 0),
        |c| {
            let m = model.call(&mut *c, button)?;
            Ok(pressed.call(c, m)? != 0)
        },
        |c| paint.call(c, button),
    )
}
#[allow(clippy::too_many_arguments)]
pub(super) fn disabled_button_icon<T: 'static>(
    mut caller: Caller<'_, T>,
    button: Object,
    slot: i32,
    selected: i32,
    has_selected: i32,
    property: Object,
    fallback: Option<Func>,
    laf: Option<Func>,
    icon: Option<Func>,
    generate: Option<Func>,
    fire: Option<Func>,
) -> Result<Object> {
    let obj = button
        .ok_or_else(|| wasmtime::Error::msg("missing button"))?
        .unwrap_rooted_struct(&mut caller)?;
    let fallback = callback(fallback)?.typed::<Object, Object>(&caller)?;
    let laf = callback(laf)?.typed::<(), Object>(&caller)?;
    let icon = callback(icon)?.typed::<Object, Object>(&caller)?;
    let generate = callback(generate)?.typed::<(Object, Object, Object), Object>(&caller)?;
    let fire = callback(fire)?.typed::<(Object, Object, Object, Object), ()>(&caller)?;
    unjw_swing::controls::ButtonIcon::disabled(
        &mut caller,
        selected != 0,
        has_selected != 0,
        |c| match obj
            .payload_field(&mut *c, slot as usize)?
            .anyref()
            .flatten()
        {
            Some(v) => v.rooted_eqref(c),
            None => Ok(None),
        },
        |c| fallback.call(c, button),
        |c| {
            let look = laf.call(&mut *c, ())?;
            let source = icon.call(&mut *c, button)?;
            generate.call(c, (look, button, source))
        },
        |c, v| {
            obj.set_payload_field(
                c,
                slot as usize,
                Val::AnyRef(v.map(|v| v.to_anyref().into())),
            )
        },
        |c, v| fire.call(c, (button, property, None, Some(v))),
    )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn model<T: 'static>(
    mut caller: Caller<'_, T>,
    button: Object,
    old: Object,
    new: Object,
    model: i32,
    change: i32,
    action: i32,
    item: i32,
    remove_change: Option<Func>,
    remove_action: Option<Func>,
    remove_item: Option<Func>,
    create_change: Option<Func>,
    create_action: Option<Func>,
    create_item: Option<Func>,
    add_change: Option<Func>,
    add_action: Option<Func>,
    add_item: Option<Func>,
    update: Option<Func>,
) -> Result<()> {
    let obj = button
        .ok_or_else(|| wasmtime::Error::msg("missing model owner"))?
        .unwrap_rooted_struct(&mut caller)?;
    let slots = [change, action, item];
    let pair = |f| callback(f)?.typed::<(Object, Object), ()>(&caller);
    let factory = |f| callback(f)?.typed::<Object, Object>(&caller);
    let remove = [
        pair(remove_change)?,
        pair(remove_action)?,
        pair(remove_item)?,
    ];
    let add = [pair(add_change)?, pair(add_action)?, pair(add_item)?];
    let create = [
        factory(create_change)?,
        factory(create_action)?,
        factory(create_item)?,
    ];
    let update = callback(update)?.typed::<(Object, Object, Object), ()>(&caller)?;
    let read = |c: &mut Caller<'_, T>, i: usize| -> Result<Object> {
        match obj
            .payload_field(&mut *c, slots[i] as usize)?
            .anyref()
            .flatten()
        {
            Some(v) => v.rooted_eqref(c),
            None => Ok(None),
        }
    };
    let write = |c: &mut Caller<'_, T>, slot: i32, value: Object| {
        obj.set_payload_field(
            c,
            slot as usize,
            Val::AnyRef(value.map(|v| v.to_anyref().into())),
        )
    };
    unjw_swing::controls::replace_button_model(
        &mut caller,
        old,
        new,
        |c, m, i| {
            let v = read(c, i)?;
            remove[i].call(c, (Some(m), v))
        },
        |c, v| write(c, model, v),
        |c, i, install| {
            let v = if install {
                create[i].call(&mut *c, button)?
            } else {
                None
            };
            write(c, slots[i], v)
        },
        |c, m, i| {
            let v = read(c, i)?;
            add[i].call(c, (Some(m), v))
        },
        |c, old, new| update.call(c, (button, old, new)),
    )
}

pub(super) fn group_members<T: 'static>(
    mut caller: Caller<'_, T>,
    array: Rooted<ArrayRef>,
    elements: Object,
    more: Option<Func>,
    next: Option<Func>,
) -> Result<()> {
    let more = callback(more)?.typed::<Object, i32>(&caller)?;
    let next = callback(next)?.typed::<Object, Object>(&caller)?;
    let count = array.len(&caller)? as usize;
    let members = unjw_swing::accessible::group_members(
        &mut caller,
        count,
        |c| Ok(more.call(c, elements)? != 0),
        |c| next.call(c, elements),
    )?;
    for (i, member) in members.into_iter().enumerate() {
        array.set(
            &mut caller,
            i as u32,
            Val::AnyRef(member.map(|v| v.to_anyref().into())),
        )?;
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub(super) fn observed_icon<T: 'static>(
    mut caller: Caller<'_, T>,
    button: Object,
    model: Object,
    enabled: Option<Func>,
    selected: Option<Func>,
    pressed: Option<Func>,
    armed: Option<Func>,
    allow: Option<Func>,
    rollover: Option<Func>,
    normal: Option<Func>,
    down: Option<Func>,
    checked: Option<Func>,
    over: Option<Func>,
    checked_over: Option<Func>,
    off: Option<Func>,
    checked_off: Option<Func>,
) -> Result<Object> {
    use unjw_swing::controls::ButtonIcon;
    let flag = |f| callback(f)?.typed::<Object, i32>(&caller);
    let enabled = flag(enabled)?;
    let selected = flag(selected)?;
    let pressed = flag(pressed)?;
    let armed = flag(armed)?;
    let allow = flag(allow)?;
    let rollover = flag(rollover)?;
    ButtonIcon::observed(
        &mut caller,
        |c| Ok(enabled.call(c, model)? != 0),
        |c| Ok(selected.call(c, model)? != 0),
        |c| Ok(pressed.call(c, model)? != 0),
        |c| Ok(armed.call(c, model)? != 0),
        |c| Ok(allow.call(&mut *c, button)? != 0 && rollover.call(c, model)? != 0),
        |c, kind| {
            use ButtonIcon::*;
            let f = match kind {
                Normal => normal,
                Pressed => down,
                Selected => checked,
                Rollover => over,
                RolloverSelected => checked_over,
                Disabled => off,
                DisabledSelected => checked_off,
            };
            callback(f)?.typed::<Object, Object>(&*c)?.call(c, button)
        },
    )
}
