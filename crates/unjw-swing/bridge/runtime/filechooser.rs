pub(super) mod widget;
use super::super::{
    http::{char_array, units},
    object::RootedGcExt,
};
use super::*;
use unjw_swing::filechooser::FileNameExtensionFilter;
use wasmtime::{EqRef, Func};
type Object = Option<Rooted<EqRef>>;

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(abi::MODULE, Import::SwingFileEntries.name(), entries::<T>)?;
    linker.func_wrap(abi::MODULE, Import::SwingCreateFolder.name(), folder::<T>)?;
    linker.func_wrap(
        abi::MODULE,
        Import::SwingExtensionFilter.name(),
        filter::<T>,
    )?;
    Ok(())
}

fn filter<T: 'static>(
    mut caller: Caller<'_, T>,
    op: i32,
    text: Rooted<ArrayRef>,
    description: Object,
    extensions: Object,
    chars: Option<Func>,
) -> Result<(i32, Rooted<ArrayRef>)> {
    let chars = chars
        .ok_or_else(|| wasmtime::Error::msg("missing string accessor"))?
        .typed::<Object, Object>(&caller)?;
    let read = |caller: &mut Caller<'_, T>, s: Rooted<EqRef>| -> Result<Vec<u16>> {
        let array = chars
            .call(&mut *caller, Some(s))?
            .ok_or_else(|| wasmtime::Error::msg("missing extension text"))?
            .unwrap_rooted_array(&mut *caller)?;
        units(&mut *caller, &array)
    };
    let Some(extensions) = extensions else {
        return Ok((1, text));
    };
    let array = extensions.unwrap_rooted_array(&mut caller)?;
    let n = array.len(&caller)?;
    if n == 0 {
        return Ok((1, text));
    }
    let mut list = Vec::new();
    for i in 0..n {
        let value = array.get(&mut caller, i)?;
        let Some(value) = value.anyref().flatten() else {
            return Ok((2, text));
        };
        let Some(value) = value.rooted_eqref(&mut caller)? else {
            return Ok((2, text));
        };
        let extension = read(&mut caller, value)?;
        if extension.is_empty() {
            return Ok((2, text));
        }
        if op != 0 {
            list.push(extension);
        }
    }
    match op {
        0 => Ok((0, text)),
        1 => Ok((
            i32::from(FileNameExtensionFilter::accepts_name(
                &units(&mut caller, &text)?,
                &list,
            )),
            text,
        )),
        _ => {
            let desc = description.map(|s| read(&mut caller, s)).transpose()?;
            let output = FileNameExtensionFilter::describe(
                &units(&mut caller, &text)?,
                desc.as_deref(),
                &list,
            );
            Ok((0, char_array(&mut caller, &text, output)?))
        }
    }
}

use unjw_swing::filechooser::{
    DirectoryEntries, FolderDestination, FolderResult, create_numbered_folder,
};
use wasmtime::TypedFunc;
fn callback(f: Option<Func>) -> Result<Func> {
    f.ok_or_else(|| wasmtime::Error::msg("missing file system view callback"))
}
struct Entries<'a, T: 'static> {
    caller: Caller<'a, T>,
    view: Object,
    thread: Object,
    interrupted: TypedFunc<Object, i32>,
    hidden: TypedFunc<(Object, Object), i32>,
}
impl<T: 'static> DirectoryEntries for Entries<'_, T> {
    type File = Object;
    type Error = wasmtime::Error;
    fn interrupted(&mut self) -> Result<bool> {
        Ok(self.interrupted.call(&mut self.caller, self.thread)? != 0)
    }
    fn hidden(&mut self, file: &Object) -> Result<bool> {
        Ok(self.hidden.call(&mut self.caller, (self.view, *file))? != 0)
    }
}
fn entries<T: 'static>(
    caller: Caller<'_, T>,
    view: Object,
    thread: Object,
    files: Rooted<ArrayRef>,
    hide: i32,
    interrupted: Option<Func>,
    hidden: Option<Func>,
) -> Result<Rooted<ArrayRef>> {
    let interrupted = callback(interrupted)?.typed(&caller)?;
    let hidden = callback(hidden)?.typed(&caller)?;
    let mut host = Entries {
        caller,
        view,
        thread,
        interrupted,
        hidden,
    };
    let mut values = Vec::new();
    for i in 0..files.len(&host.caller)? {
        let value = files.get(&mut host.caller, i)?;
        values.push(match value.anyref().flatten() {
            Some(v) => v.rooted_eqref(&mut host.caller)?,
            None => None,
        });
    }
    let visible = host.visible_files(values, hide != 0)?;
    let ty = files.ty(&host.caller)?;
    let pre = ArrayRefPre::new(&mut host.caller, ty);
    let values: Vec<_> = visible
        .into_iter()
        .map(|v| Val::AnyRef(v.map(|f| f.to_anyref().into())))
        .collect();
    ArrayRef::new_fixed(&mut host.caller, &pre, &values)
}

struct Destination<'a, T: 'static> {
    caller: Caller<'a, T>,
    view: Object,
    dir: Object,
    first: Object,
    pattern: Rooted<ArrayRef>,
    make: TypedFunc<(Object, Object, Object), Object>,
    exists: TypedFunc<Object, i32>,
    mkdirs: TypedFunc<Object, i32>,
    path: TypedFunc<Object, Object>,
    chars: TypedFunc<Object, Object>,
    string: TypedFunc<Object, Object>,
}
impl<T: 'static> FolderDestination for Destination<'_, T> {
    type File = Object;
    type Identity = Vec<u16>;
    type Error = wasmtime::Error;
    fn child(&mut self, suffix: Option<i32>) -> Result<Object> {
        let label = if let Some(n) = suffix {
            let pattern = units(&mut self.caller, &self.pattern)?;
            let pattern = String::from_utf16_lossy(&pattern).replace("{0}", &n.to_string());
            let label = char_array(&mut self.caller, &self.pattern, pattern.encode_utf16())?;
            self.string.call(&mut self.caller, Some(label.to_eqref()))?
        } else {
            self.first
        };
        self.make
            .call(&mut self.caller, (self.view, self.dir, label))
    }
    fn existing(&mut self, file: &Object) -> Result<Option<Vec<u16>>> {
        if self.exists.call(&mut self.caller, *file)? == 0 {
            return Ok(None);
        }
        let path = self.path.call(&mut self.caller, *file)?;
        let chars = self
            .chars
            .call(&mut self.caller, path)?
            .ok_or_else(|| wasmtime::Error::msg("missing folder path"))?
            .unwrap_rooted_array(&mut self.caller)?;
        Ok(Some(units(&mut self.caller, &chars)?))
    }
    fn mkdirs(&mut self, file: &Object) -> Result<bool> {
        Ok(self.mkdirs.call(&mut self.caller, *file)? != 0)
    }
}
#[allow(clippy::too_many_arguments)]
fn folder<T: 'static>(
    caller: Caller<'_, T>,
    view: Object,
    dir: Object,
    first: Object,
    pattern: Rooted<ArrayRef>,
    make: Option<Func>,
    exists: Option<Func>,
    mkdirs: Option<Func>,
    path: Option<Func>,
    chars: Option<Func>,
    string: Option<Func>,
) -> Result<(Object, i32)> {
    let mut dest = Destination {
        make: callback(make)?.typed(&caller)?,
        exists: callback(exists)?.typed(&caller)?,
        mkdirs: callback(mkdirs)?.typed(&caller)?,
        path: callback(path)?.typed(&caller)?,
        chars: callback(chars)?.typed(&caller)?,
        string: callback(string)?.typed(&caller)?,
        caller,
        view,
        dir,
        first,
        pattern,
    };
    Ok(match create_numbered_folder(&mut dest, Some(1))? {
        FolderResult::Created(f) => (f, 0),
        FolderResult::AlreadyExists(f) => (f, 1),
        FolderResult::Failed(f) => (f, 2),
    })
}
