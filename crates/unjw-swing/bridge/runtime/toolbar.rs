use super::super::object::{Payload, RootedGcExt};
use super::*;
use unjw_swing::{
    controls::{Orientation, toolbar::*},
    panes::Dimension,
};
use wasmtime::{EqRef, Func, TypedFunc};
type Node = Rooted<EqRef>;
type Object = Option<Node>;
fn orientation(value: i32) -> Orientation {
    if value == 0 {
        Orientation::Horizontal
    } else {
        Orientation::Vertical
    }
}
pub(super) fn axis(value: i32, separator: i32) -> i32 {
    let bar = orientation(value);
    if separator != 0 {
        separator_orientation(bar) as i32
    } else {
        layout_axis(bar)
    }
}

struct Snapshot<'a, T: 'static> {
    c: Caller<'a, T>,
    array: Rooted<ArrayRef>,
    w: usize,
    h: usize,
    test: TypedFunc<Object, i32>,
    orient: TypedFunc<(Object, i32), ()>,
    get: TypedFunc<Object, Object>,
    set: TypedFunc<(Object, Object), ()>,
    new: TypedFunc<(i32, i32), Object>,
}
impl<T: 'static> Children for Snapshot<'_, T> {
    type Child = Node;
    type Error = wasmtime::Error;
    fn children(&mut self) -> Result<Vec<Node>> {
        let c = &mut self.c;
        (0..self.array.len(&*c)?)
            .map(|i| {
                self.array
                    .get(&mut *c, i)?
                    .anyref()
                    .flatten()
                    .ok_or_else(|| wasmtime::Error::msg("missing toolbar child"))?
                    .rooted_eqref(&mut *c)?
                    .ok_or_else(|| wasmtime::Error::msg("invalid toolbar child"))
            })
            .collect()
    }
    fn same(&self, a: Node, b: Node) -> Result<bool> {
        Rooted::ref_eq(&self.c, &a, &b)
    }
    fn is_separator(&mut self, c: Node) -> Result<bool> {
        Ok(self.test.call(&mut self.c, Some(c))? != 0)
    }
    fn orient(&mut self, c: Node, direction: Orientation) -> Result<()> {
        self.orient.call(&mut self.c, (Some(c), direction as i32))
    }
    fn size(&mut self, c: Node) -> Result<Option<Dimension>> {
        let Some(d) = self.get.call(&mut self.c, Some(c))? else {
            return Ok(None);
        };
        let obj = d.unwrap_rooted_struct(&mut self.c)?;
        Ok(Some(Dimension::new(
            obj.payload_field(&mut self.c, self.w)?.unwrap_i32(),
            obj.payload_field(&mut self.c, self.h)?.unwrap_i32(),
        )))
    }
    fn resize(&mut self, c: Node, size: Dimension) -> Result<()> {
        let d = self.new.call(&mut self.c, (size.width, size.height))?;
        self.set.call(&mut self.c, (Some(c), d))
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn children<T: 'static>(
    c: Caller<'_, T>,
    array: Rooted<ArrayRef>,
    op: i32,
    index: i32,
    child: Object,
    w: i32,
    h: i32,
    test: Option<Func>,
    orient: Option<Func>,
    get: Option<Func>,
    set: Option<Func>,
    new: Option<Func>,
) -> Result<(Object, i32)> {
    let cb = |f: Option<Func>| f.ok_or_else(|| wasmtime::Error::msg("missing toolbar callback"));
    let mut t = Snapshot {
        array,
        w: w as usize,
        h: h as usize,
        test: cb(test)?.typed(&c)?,
        orient: cb(orient)?.typed(&c)?,
        get: cb(get)?.typed(&c)?,
        set: cb(set)?.typed(&c)?,
        new: cb(new)?.typed(&c)?,
        c,
    };
    match op {
        0 => Ok((
            None,
            if let Some(child) = child {
                t.index(child)?
            } else {
                -1
            },
        )),
        1 => Ok((t.child(index)?, 0)),
        2 => {
            t.rotate(orientation(index))?;
            Ok((None, 0))
        }
        _ => wasmtime::bail!("unknown toolbar operation"),
    }
}

pub(super) fn action_icon<T: 'static>(
    mut c: Caller<'_, T>,
    action: Object,
    small: Object,
    large: Object,
    get: Option<Func>,
) -> Result<i32> {
    let Some(a) = action else { return Ok(0) };
    let value = get
        .ok_or_else(|| wasmtime::Error::msg("missing action getValue"))?
        .typed::<(Object, Object), Object>(&c)?;
    action_has_icon::<wasmtime::Error>(|key| {
        let name = if key == unjw_swing::action::SMALL_ICON {
            small
        } else {
            large
        };
        Ok(value.call(&mut c, (Some(a), name))?.is_some())
    })
    .map(i32::from)
}
