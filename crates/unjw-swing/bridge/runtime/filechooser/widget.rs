//! JFileChooser callbacks run in the caller's filesystem and application.
use super::super::super::object::RootedGcExt;
use super::*;
use unjw_swing::filechooser::widget::{Directory, Selection, filtered};
use wasmtime::{EqRef, Func, TypedFunc};
type Node = Rooted<EqRef>;
type Object = Option<Node>;
fn cb(f: Option<Func>) -> Result<Func> {
    f.ok_or_else(|| wasmtime::Error::msg("missing file chooser callback"))
}
struct View<'a, T: 'static> {
    c: Caller<'a, T>,
    chooser: Object,
    fs: Object,
    exists: TypedFunc<Object, i32>,
    default_dir: TypedFunc<Object, Object>,
    equals: TypedFunc<(Object, Object), i32>,
    traversable: TypedFunc<(Object, Object), i32>,
    parent: TypedFunc<(Object, Object), Object>,
}
impl<T: 'static> Directory for View<'_, T> {
    type File = Node;
    type Error = wasmtime::Error;
    fn exists(&mut self, file: Node) -> Result<bool> {
        Ok(self.exists.call(&mut self.c, Some(file))? != 0)
    }
    fn default_directory(&mut self) -> Result<Object> {
        self.default_dir.call(&mut self.c, self.fs)
    }
    fn equals(&mut self, file: Node, other: Object) -> Result<bool> {
        Ok(self.equals.call(&mut self.c, (Some(file), other))? != 0)
    }
    fn traversable(&mut self, file: Object) -> Result<bool> {
        Ok(self.traversable.call(&mut self.c, (self.chooser, file))? != 0)
    }
    fn parent(&mut self, file: Object) -> Result<Object> {
        self.parent.call(&mut self.c, (self.fs, file))
    }
    fn identical(&mut self, a: Object, b: Object) -> Result<bool> {
        match (a, b) {
            (Some(a), Some(b)) => Rooted::ref_eq(&self.c, &a, &b),
            (None, None) => Ok(true),
            _ => Ok(false),
        }
    }
}
#[allow(clippy::too_many_arguments)]
pub(in super::super) fn directory<T: 'static>(
    c: Caller<'_, T>,
    chooser: Object,
    fs: Object,
    current: Object,
    requested: Object,
    exists: Option<Func>,
    default_dir: Option<Func>,
    equals: Option<Func>,
    traversable: Option<Func>,
    parent: Option<Func>,
) -> Result<Object> {
    let mut view = View {
        exists: cb(exists)?.typed(&c)?,
        default_dir: cb(default_dir)?.typed(&c)?,
        equals: cb(equals)?.typed(&c)?,
        traversable: cb(traversable)?.typed(&c)?,
        parent: cb(parent)?.typed(&c)?,
        c,
        chooser,
        fs,
    };
    view.resolve(current, requested)
}
#[allow(clippy::too_many_arguments)]
pub(in super::super) fn filter<T: 'static>(
    mut c: Caller<'_, T>,
    chooser: Object,
    filter: Object,
    single: Object,
    many: Object,
    multi: i32,
    accept: Option<Func>,
    set_file: Option<Func>,
    set_files: Option<Func>,
) -> Result<()> {
    if filter.is_none() {
        return Ok(());
    }
    let accept = cb(accept)?.typed::<(Object, Object), i32>(&c)?;
    let mut files = vec![];
    if multi != 0
        && let Some(obj) = many
    {
        let array = obj.unwrap_rooted_array(&mut c)?;
        for i in 0..array.len(&c)? {
            files.push(match array.get(&mut c, i)?.anyref().flatten() {
                None => None,
                Some(value) => value.rooted_eqref(&mut c)?,
            });
        }
    }
    let change = filtered(
        single.map(Some),
        multi != 0,
        &files,
        |file| -> Result<bool> { Ok(accept.call(&mut c, (filter, file))? != 0) },
    )?;
    match change {
        Selection::Unchanged => Ok(()),
        Selection::ClearSingle => cb(set_file)?
            .typed::<(Object, Object), ()>(&c)?
            .call(&mut c, (chooser, None)),
        Selection::Replace(files) => {
            let replacement = if files.is_empty() {
                None
            } else {
                let old = many.unwrap().unwrap_rooted_array(&mut c)?;
                let ty = old.ty(&c)?;
                let pre = ArrayRefPre::new(&mut c, ty);
                let values: Vec<_> = files
                    .into_iter()
                    .map(|item| Val::AnyRef(item.map(|v| v.to_anyref().into())))
                    .collect();
                Some(ArrayRef::new_fixed(&mut c, &pre, &values)?.to_eqref())
            };
            cb(set_files)?
                .typed::<(Object, Object), ()>(&c)?
                .call(&mut c, (chooser, replacement))
        }
    }
}

pub(in super::super) fn glob<T: 'static>(
    mut c: Caller<'_, T>,
    pattern: Rooted<ArrayRef>,
    name: Rooted<ArrayRef>,
    mode: i32,
) -> Result<i32> {
    use unjw_swing::filechooser::widget::actions::glob;
    let p = units(&mut c, &pattern)?;
    let matched = if mode == 0 {
        glob::pattern(&p)
    } else {
        glob::matches(&p, &units(&mut c, &name)?)
    };
    Ok(i32::from(matched))
}
