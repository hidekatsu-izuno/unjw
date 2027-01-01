//! Keep guest references in guest arrays so applications and their layouts
//! have the same lifetime. Only a measurement pass takes a Rust snapshot.
use super::super::object::{Payload, RootedGcExt};
use super::*;
use unjw_swing::{
    LayoutChild,
    border::Insets,
    group_layout::{
        Alignment, Group, GroupLayout,
        edit::{Addition, ArgumentError, Edit},
        sizes::SpringSizes,
    },
    panes::Dimension,
};
use wasmtime::{EqRef, Func, TypedFunc};
type Node = Rooted<EqRef>;
type Object = Option<Node>;
type Array = Rooted<ArrayRef>;
fn callback(f: Option<Func>) -> Result<Func> {
    f.ok_or_else(|| wasmtime::Error::msg("missing GroupLayout callback"))
}
fn required(o: Object) -> Result<Node> {
    o.ok_or_else(|| wasmtime::Error::msg("missing GroupLayout record"))
}
fn value(o: Object) -> Val {
    Val::AnyRef(o.map(|n| n.to_anyref().into()))
}
fn reference(a: Array) -> Object {
    Some(a.to_eqref())
}
fn array<T: 'static>(c: &mut Caller<'_, T>, n: Node) -> Result<Array> {
    n.to_anyref().unwrap_rooted_array(c)
}
fn element<T: 'static>(c: &mut Caller<'_, T>, a: Array, i: u32) -> Result<Object> {
    match a.get(&mut *c, i)?.anyref().flatten() {
        Some(v) => v.rooted_eqref(c),
        None => Ok(None),
    }
}
fn child<T: 'static>(c: &mut Caller<'_, T>, a: Array, i: u32) -> Result<Option<Array>> {
    element(c, a, i)?.map(|n| array(c, n)).transpose()
}
fn record<T: 'static>(c: &mut Caller<'_, T>, a: Array, i: u32) -> Result<Array> {
    child(c, a, i)?.ok_or_else(|| wasmtime::Error::msg("missing group state"))
}
fn numbers<const N: usize, T: 'static>(c: &mut Caller<'_, T>, a: Array) -> Result<[i32; N]> {
    let mut v = [0; N];
    for (i, x) in v.iter_mut().enumerate() {
        *x = a.get(&mut *c, i as u32)?.unwrap_i32();
    }
    Ok(v)
}
// Manager slots: parent, horizontal, vertical, component records, links, style, flags.
// Group slots: manager, options, first entry, last entry.
// Component slots: component, next, visibility override, previous effective visibility.
struct Editor<'a, T: 'static> {
    c: Caller<'a, T>,
    parent: Object,
    manager: Array,
    pre: ArrayRefPre,
    get_parent: TypedFunc<Object, Object>,
    add: TypedFunc<(Object, Object), Object>,
}
impl<T: 'static> Editor<'_, T> {
    fn find(&mut self, o: Node) -> Result<Option<Array>> {
        let mut current = child(&mut self.c, self.manager, 3)?;
        while let Some(info) = current {
            if let Some(n) = element(&mut self.c, info, 0)?
                && Rooted::ref_eq(&self.c, &o, &n)?
            {
                return Ok(Some(info));
            }
            current = child(&mut self.c, info, 1)?;
        }
        Ok(None)
    }
    fn attach(&mut self, o: Node) -> Result<()> {
        if let Some(n) = self.get_parent.call(&mut self.c, Some(o))?
            && Rooted::ref_eq(&self.c, &n, &required(self.parent)?)?
        {
            return Ok(());
        }
        self.add.call(&mut self.c, (self.parent, Some(o)))?;
        Ok(())
    }
    fn info(&mut self, o: Node) -> Result<Array> {
        if let Some(a) = self.find(o)? {
            return Ok(a);
        }
        let next = value(element(&mut self.c, self.manager, 3)?);
        let info = ArrayRef::new_fixed(
            &mut self.c,
            &self.pre,
            &[value(Some(o)), next, value(None), value(None)],
        )?;
        self.manager.set(&mut self.c, 3, value(reference(info)))?;
        self.attach(o)?;
        Ok(info)
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn edit<T: 'static>(
    mut c: Caller<'_, T>,
    state: Array,
    data: Array,
    first: Object,
    second: Object,
    placement: Object,
    get_parent: Option<Func>,
    add: Option<Func>,
    remove: Option<Func>,
) -> Result<i32> {
    let [op, alignment, min, pref, max, _, position] = numbers(&mut c, data)?;
    let kind = Edit::ALL[op as usize];
    let in_group = op < Edit::Visibility as i32;
    let manager = if in_group {
        record(&mut c, state, 0)?
    } else {
        state
    };
    let baseline = if in_group {
        let a = record(&mut c, state, 1)?;
        a.get(&mut c, 0)?.unwrap_i32() == 3
    } else {
        false
    };
    let addition = Addition {
        kind,
        alignment,
        sizes: [min, pref, max],
        placement: position,
    };
    if let Err(e) = addition.check(baseline, first.is_some(), second.is_some()) {
        return Ok(e as i32);
    }
    let ty = manager.ty(&c)?;
    let remove = callback(remove)?.typed::<(Object, Object), ()>(&c)?;
    let mut host = Editor {
        pre: ArrayRefPre::new(&mut c, ty),
        parent: element(&mut c, manager, 0)?,
        manager,
        get_parent: callback(get_parent)?.typed(&c)?,
        add: callback(add)?.typed(&c)?,
        c,
    };
    match kind {
        Edit::Visibility => {
            let info = host.info(required(first)?)?;
            // Keep an integer override in the data record, or null for the default.
            info.set(
                &mut host.c,
                2,
                value(if second.is_some() {
                    reference(data)
                } else {
                    None
                }),
            )?;
        }
        Edit::Replace | Edit::Remove => {
            let Some(o) = first else { return Ok(0) };
            let Some(info) = host.find(o)? else {
                return Ok(if kind == Edit::Replace {
                    ArgumentError::UnknownComponent as i32
                } else {
                    0
                });
            };
            info.set(&mut host.c, 0, value(None))?;
            if kind == Edit::Replace {
                remove.call(&mut host.c, (host.parent, first))?;
                host.attach(required(second)?)?;
                info.set(&mut host.c, 0, value(second))?;
            } else {
                // Old group springs see a cleared record and are ignored.
                let mut prev = manager;
                let mut slot = 3;
                while let Some(n) = child(&mut host.c, prev, slot)? {
                    if Rooted::ref_eq(&host.c, &n, &info)? {
                        let next = value(element(&mut host.c, info, 1)?);
                        prev.set(&mut host.c, slot, next)?;
                        info.set(&mut host.c, 1, value(None))?;
                        break;
                    }
                    prev = n;
                    slot = 1;
                }
            }
        }
        Edit::Link => {
            let list = array(&mut host.c, required(first)?)?;
            let mut entries = vec![
                value(reference(data)),
                value(element(&mut host.c, manager, 4)?),
            ];
            for i in (0..list.len(&host.c)?).rev() {
                let Some(o) = element(&mut host.c, list, i)? else {
                    return Ok(ArgumentError::MissingComponents as i32);
                };
                entries.push(value(reference(host.info(o)?)));
            }
            if !matches!(alignment, -1..=1) {
                return Ok(ArgumentError::Axis as i32);
            }
            let link = ArrayRef::new_fixed(&mut host.c, &host.pre, &entries)?;
            manager.set(&mut host.c, 4, value(reference(link)))?;
        }
        _ => {
            let source = if kind == Edit::Component {
                reference(host.info(required(first)?)?)
            } else {
                first
            };
            let entry = ArrayRef::new_fixed(
                &mut host.c,
                &host.pre,
                &[
                    value(reference(data)),
                    value(None),
                    value(source),
                    value(second),
                    value(placement),
                ],
            )?;
            if let Some(last) = child(&mut host.c, state, 3)? {
                last.set(&mut host.c, 1, value(reference(entry)))?;
            } else {
                state.set(&mut host.c, 2, value(reference(entry)))?;
            }
            state.set(&mut host.c, 3, value(reference(entry)))?;
        }
    }
    Ok(0)
}

use unjw_swing::group_layout::edit::{GapSpec, Padding, alignment, padded_span};
struct Snapshot<'a, T: 'static> {
    c: Caller<'a, T>,
    parent: Object,
    style: Object,
    related: Object,
    components: Vec<Node>,
    infos: Vec<Array>,
    specs: Vec<GapSpec<Node>>,
    pair: TypedFunc<(Object, Object, Object, Object, i32, Object), i32>,
    edge: TypedFunc<(Object, Object, i32, Object), i32>,
    path: Vec<Array>,
    invalid: bool,
}
impl<T: 'static> Padding for Snapshot<'_, T> {
    type Error = wasmtime::Error;
    type Placement = Node;
    fn between(&mut self, a: usize, b: usize, placement: Object, direction: i32) -> Result<i32> {
        self.pair.call(
            &mut self.c,
            (
                self.style,
                Some(self.components[a]),
                Some(self.components[b]),
                placement.or(self.related),
                direction,
                self.parent,
            ),
        )
    }
    fn edge(&mut self, id: usize, direction: i32) -> Result<i32> {
        self.edge.call(
            &mut self.c,
            (
                self.style,
                Some(self.components[id]),
                direction,
                self.parent,
            ),
        )
    }
}
impl<T: 'static> Snapshot<'_, T> {
    fn id(&self, info: Array) -> Result<Option<usize>> {
        for (i, n) in self.infos.iter().enumerate() {
            if Rooted::ref_eq(&self.c, n, &info)? {
                return Ok(Some(i));
            }
        }
        Ok(None)
    }
    fn tree(&mut self, state: Array, layout: &mut GroupLayout, vertical: bool) -> Result<Group> {
        for ancestor in &self.path {
            if Rooted::ref_eq(&self.c, ancestor, &state)? {
                self.invalid = true;
                return Ok(Group::Sequential(vec![]));
            }
        }
        self.path.push(state);
        let data = record(&mut self.c, state, 1)?;
        let [mode, resizable, anchor] = numbers(&mut self.c, data)?;
        let mut entries = child(&mut self.c, state, 2)?;
        let mut children = vec![];
        while let Some(entry) = entries {
            entries = child(&mut self.c, entry, 1)?;
            let data = record(&mut self.c, entry, 0)?;
            let [k, align, min, pref, max, use_baseline, _] = numbers(&mut self.c, data)?;
            let kind = Edit::ALL[k as usize];
            let mut group = match kind {
                Edit::Group => {
                    let inner = record(&mut self.c, entry, 2)?;
                    self.tree(inner, layout, vertical)?
                }
                Edit::Component => {
                    let info = record(&mut self.c, entry, 2)?;
                    let Some(id) = self.id(info)? else { continue };
                    let child = layout.children.get_mut(&id).unwrap();
                    let sizes = SpringSizes::new([min, pref, max], true)
                        .expect("validated component sizes");
                    sizes.apply(if vertical { &mut child.y } else { &mut child.x });
                    Group::Component(id)
                }
                Edit::Gap => Group::Gap(
                    SpringSizes::new([min, pref, max], false)
                        .expect("validated gap sizes")
                        .resolve([0; 3]),
                ),
                Edit::Preferred => {
                    let a = element(&mut self.c, entry, 2)?;
                    let b = element(&mut self.c, entry, 3)?;
                    let p = element(&mut self.c, entry, 4)?;
                    let gap = self.pair.call(
                        &mut self.c,
                        (
                            self.style,
                            a,
                            b,
                            p,
                            if vertical { 5 } else { 3 },
                            self.parent,
                        ),
                    )?;
                    padded_span(gap, pref, max, true)
                }
                Edit::Auto | Edit::Container => {
                    let placement = element(&mut self.c, entry, 4)?;
                    let i = self.specs.len();
                    self.specs.push(GapSpec {
                        placement,
                        pref,
                        max,
                    });
                    Group::Padding(i)
                }
                _ => unreachable!(),
            };
            if use_baseline != 0 && vertical {
                group = group.aligned(Alignment::Baseline);
            } else if align >= 0 {
                group = group.aligned(alignment(align));
            }
            children.push(group);
        }
        self.path.pop();
        Ok(if mode < 0 {
            Group::Sequential(children)
        } else {
            let group = Group::Parallel {
                alignment: alignment(mode),
                resizable: resizable != 0,
                children,
            };
            if mode == 3 && anchor >= 0 {
                Group::Anchored {
                    top: anchor != 0,
                    group: Box::new(group),
                }
            } else {
                group
            }
        })
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn layout<T: 'static>(
    mut c: Caller<'_, T>,
    manager: Array,
    data: Array,
    style: Object,
    related: Object,
    minimum: Option<Func>,
    preferred: Option<Func>,
    maximum: Option<Func>,
    visible: Option<Func>,
    baseline: Option<Func>,
    resize: Option<Func>,
    ordinal: Option<Func>,
    bounds: Option<Func>,
    pair: Option<Func>,
    edge: Option<Func>,
    get_name: Option<Func>,
    to_chars: Option<Func>,
) -> Result<(i32, i32, i32)> {
    let [top, left, bottom, right, width, height, w, h, op, ltr] = numbers(&mut c, data)?;
    let outer = Insets {
        top,
        left,
        bottom,
        right,
    };
    let flags = record(&mut c, manager, 6)?;
    let [honor, gaps, container, valid] = numbers(&mut c, flags)?;
    let mut model = GroupLayout::new(Group::Sequential(vec![]), Group::Sequential(vec![]));
    model.honors_visibility = honor != 0;
    model.auto_create_gaps = gaps != 0;
    model.auto_create_container_gaps = container != 0;
    let getters: [TypedFunc<Object, Object>; 3] = [
        callback(minimum)?.typed(&c)?,
        callback(preferred)?.typed(&c)?,
        callback(maximum)?.typed(&c)?,
    ];
    let visible = callback(visible)?.typed::<Object, i32>(&c)?;
    let resize = callback(resize)?.typed::<Object, Object>(&c)?;
    let ordinal = callback(ordinal)?.typed::<Object, i32>(&c)?;
    let baseline = callback(baseline)?.typed::<(Object, i32, i32), i32>(&c)?;
    let bounds = callback(bounds)?.typed::<(Object, i32, i32, i32, i32), ()>(&c)?;
    let mut host = Snapshot {
        parent: element(&mut c, manager, 0)?,
        style,
        related,
        pair: callback(pair)?.typed(&c)?,
        edge: callback(edge)?.typed(&c)?,
        c,
        components: vec![],
        infos: vec![],
        path: vec![],
        invalid: false,
        specs: vec![],
    };
    let mut sizes_valid = valid != 0;
    let mut infos = child(&mut host.c, manager, 3)?;
    while let Some(info) = infos {
        infos = child(&mut host.c, info, 1)?;
        let Some(o) = element(&mut host.c, info, 0)? else {
            continue;
        };
        let id = host.components.len();
        host.components.push(o);
        host.infos.push(info);
        let mut sizes = [Dimension::new(0, 0); 3];
        for (size, get) in sizes.iter_mut().zip(&getters) {
            let d = required(get.call(&mut host.c, Some(o))?)?.unwrap_rooted_struct(&mut host.c)?;
            *size = Dimension::new(
                d.payload_field(&mut host.c, w as usize)?.unwrap_i32(),
                d.payload_field(&mut host.c, h as usize)?.unwrap_i32(),
            );
        }
        let mut metrics = LayoutChild::new(sizes[0], sizes[1], sizes[2]);
        metrics.visible = visible.call(&mut host.c, Some(o))? != 0;
        model.children.insert(id, metrics);
        if let Some(flags) = child(&mut host.c, info, 2)? {
            model
                .component_visibility
                .insert(id, flags.get(&mut host.c, 5)?.unwrap_i32() != 0);
        }
        // Hiding a child invalidates its springs even on a detached host.
        let shown = model.visible(id);
        if element(&mut host.c, info, 3)?.is_some() != shown {
            sizes_valid = false;
            info.set(&mut host.c, 3, value(shown.then_some(o)))?;
        }
    }
    let mut links = child(&mut host.c, manager, 4)?;
    while let Some(link) = links {
        links = child(&mut host.c, link, 1)?;
        let data = record(&mut host.c, link, 0)?;
        // Link groups take effect when the existing spring sizes are invalidated.
        if sizes_valid && data.get(&mut host.c, 6)?.unwrap_i32() == 0 {
            continue;
        }
        data.set(&mut host.c, 6, Val::I32(1))?;
        let axis = data.get(&mut host.c, 1)?.unwrap_i32();
        let mut ids = vec![];
        for i in 2..link.len(&host.c)? {
            let info = record(&mut host.c, link, i)?;
            if let Some(id) = host.id(info)? {
                ids.push(id);
            }
        }
        if ids.len() < 2 {
            continue;
        }
        if axis != 1 {
            model.link_size(true, &ids);
        }
        if axis != 0 {
            model.link_size(false, &ids);
        }
    }
    if let Some(root) = child(&mut host.c, manager, 1)? {
        model.horizontal = host.tree(root, &mut model, false)?;
    }
    if let Some(root) = child(&mut host.c, manager, 2)? {
        model.vertical = host.tree(root, &mut model, true)?;
    }
    if host.invalid {
        return Ok((0, 0, 1));
    }
    if model.vertical.needs_baseline() {
        for (&id, child) in &model.children {
            let b = baseline.call(
                &mut host.c,
                (
                    Some(host.components[id]),
                    child.x.preferred.max(0),
                    child.y.preferred.max(0),
                ),
            )?;
            model.baselines.insert(id, b);
            if b >= 0 {
                use unjw_swing::group_layout::BaselineResize;
                let behavior = resize.call(&mut host.c, Some(host.components[id]))?;
                model.resize_behavior.insert(
                    id,
                    match ordinal.call(&mut host.c, behavior)? {
                        0 => BaselineResize::Ascent,
                        1 => BaselineResize::Descent,
                        _ => BaselineResize::Other,
                    },
                );
            }
        }
    }
    let specs = std::mem::take(&mut host.specs);
    if !specs.is_empty() || gaps != 0 || container != 0 {
        let available = (op == 3).then_some([
            width.wrapping_sub(left).wrapping_sub(right),
            height.wrapping_sub(top).wrapping_sub(bottom),
        ]);
        model.resolve_padding_for(&mut host, &specs, ltr != 0, available)?;
    }
    if op == 4 {
        use super::super::http::{char_array, units};
        let name = callback(get_name)?.typed::<Object, Object>(&host.c)?;
        let chars = callback(to_chars)?.typed::<Object, Object>(&host.c)?;
        let mut names = Vec::new();
        for &object in &host.components {
            let value = if let Some(text) = name.call(&mut host.c, Some(object))? {
                let a = required(chars.call(&mut host.c, Some(text))?)?
                    .unwrap_rooted_array(&mut host.c)?;
                Some(String::from_utf16_lossy(&units(&mut host.c, &a)?))
            } else {
                None
            };
            names.push(value);
        }
        let available = if let Some(last) = child(&mut host.c, manager, 8)? {
            let [t, l, b, r, w, h, _, _, _, _] = numbers(&mut host.c, last)?;
            Some([
                w.wrapping_sub(l).wrapping_sub(r),
                h.wrapping_sub(t).wrapping_sub(b),
            ])
        } else {
            None
        };
        let Ok(text) = model.description(&names, available) else {
            return Ok((0, 0, 1));
        };
        let seed = record(&mut host.c, manager, 7)?;
        let out = char_array(&mut host.c, &seed, text.encode_utf16())?;
        manager.set(&mut host.c, 7, value(reference(out)))?;
        return Ok((0, 0, 0));
    }
    flags.set(&mut host.c, 3, Val::I32(1))?;
    if op == 3 {
        let Ok(positions) = model.layout(Dimension::new(width, height), outer, ltr != 0) else {
            return Ok((0, 0, 1));
        };
        manager.set(&mut host.c, 8, value(reference(data)))?;
        for (id, r) in positions {
            bounds.call(
                &mut host.c,
                (Some(host.components[id]), r.x, r.y, r.width, r.height),
            )?;
        }
        Ok((0, 0, 0))
    } else {
        let Ok(sizes) = model.sizes(outer) else {
            return Ok((0, 0, 1));
        };
        let dim = sizes[op as usize];
        Ok((dim.width, dim.height, 0))
    }
}
