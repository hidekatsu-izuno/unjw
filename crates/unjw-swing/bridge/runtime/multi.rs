//! Resolve application UI callbacks in the caller's store.
use super::super::object::RootedGcExt;
use super::*;
use unjw_swing::plaf::multi::{DelegateSource, MultiLookAndFeel};
use wasmtime::{EqRef, Func, TypedFunc};
type Object = Option<Rooted<EqRef>>;
struct Source<'a, T: 'static> {
    caller: Caller<'a, T>,
    delegates: Object,
    component: Object,
    defaults: Object,
    aux: TypedFunc<(), Object>,
    get_defaults: TypedFunc<Object, Object>,
    get_ui: TypedFunc<(Object, Object), Object>,
    size: TypedFunc<Object, i32>,
    get: TypedFunc<(Object, i32), Object>,
    add: TypedFunc<(Object, Object), ()>,
    snapshot: Vec<Object>,
}
impl<T: 'static> DelegateSource for Source<'_, T> {
    type Ui = Rooted<EqRef>;
    type Error = wasmtime::Error;
    fn primary(&mut self) -> Result<Object> {
        self.get_ui
            .call(&mut self.caller, (self.defaults, self.component))
    }
    fn auxiliary_count(&mut self) -> Result<usize> {
        if let Some(array) = self.aux.call(&mut self.caller, ())? {
            let array = array.unwrap_rooted_array(&mut self.caller)?;
            for i in 0..array.len(&self.caller)? {
                let entry = array.get(&mut self.caller, i)?;
                let value = entry
                    .anyref()
                    .flatten()
                    .ok_or_else(|| wasmtime::Error::msg("missing auxiliary look and feel"))?
                    .rooted_eqref(&mut self.caller)?;
                self.snapshot.push(value);
            }
        }
        Ok(self.snapshot.len())
    }
    fn auxiliary(&mut self, index: usize) -> Result<Object> {
        let d = self
            .get_defaults
            .call(&mut self.caller, self.snapshot[index])?;
        self.get_ui.call(&mut self.caller, (d, self.component))
    }
    fn append(&mut self, delegate: Self::Ui) -> Result<()> {
        self.add
            .call(&mut self.caller, (self.delegates, Some(delegate)))
    }
    fn count(&mut self) -> Result<usize> {
        Ok(self.size.call(&mut self.caller, self.delegates)? as usize)
    }
    fn first(&mut self) -> Result<Object> {
        self.get.call(&mut self.caller, (self.delegates, 0))
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn create<T: 'static>(
    caller: Caller<'_, T>,
    wrapper: Object,
    delegates: Object,
    component: Object,
    defaults: Object,
    aux: Option<Func>,
    get_defaults: Option<Func>,
    get_ui: Option<Func>,
    size: Option<Func>,
    get: Option<Func>,
    add: Option<Func>,
) -> Result<Object> {
    let missing = || wasmtime::Error::msg("missing Swing delegate callback");
    let mut source = Source {
        get_defaults: get_defaults.ok_or_else(missing)?.typed(&caller)?,
        get_ui: get_ui.ok_or_else(missing)?.typed(&caller)?,
        size: size.ok_or_else(missing)?.typed(&caller)?,
        get: get.ok_or_else(missing)?.typed(&caller)?,
        add: add.ok_or_else(missing)?.typed(&caller)?,
        aux: aux.ok_or_else(missing)?.typed(&caller)?,
        caller,
        delegates,
        component,
        defaults,
        snapshot: Vec::new(),
    };
    MultiLookAndFeel::populate(&mut source, wrapper)
}

/// All Multi*UI calls have at most three reference and two integer parameters.
/// The callback's signature determines their original order and result type.
#[allow(clippy::too_many_arguments)]
pub(super) fn dispatch<T: 'static>(
    mut caller: Caller<'_, T>,
    delegates: Object,
    a: Object,
    b: Object,
    c: Object,
    x: i32,
    y: i32,
    size: Option<Func>,
    get: Option<Func>,
    invoke: Option<Func>,
) -> Result<(Object, i32)> {
    use unjw_swing::plaf::multi::dispatch_live;
    use wasmtime::ValType;
    let missing = || wasmtime::Error::msg("missing Swing UI callback");
    let size = size.ok_or_else(missing)?.typed::<Object, i32>(&caller)?;
    let get = get
        .ok_or_else(missing)?
        .typed::<(Object, i32), Object>(&caller)?;
    let invoke = invoke.ok_or_else(missing)?;
    let signature = invoke.ty(&caller);
    let ints: Vec<_> = signature
        .params()
        .skip(1)
        .map(|v| matches!(v, ValType::I32))
        .collect();
    let result = signature.results().next();
    macro_rules! forward {
        ($ret:ty; $($arg:ident:$ty:ty),+) => {{
            let f=invoke.typed::<(Object,$($ty),+),$ret>(&caller)?;
            dispatch_live(&mut caller,result.is_some(),|caller|size.call(caller,delegates),|caller,i|{
                let ui=get.call(&mut *caller,(delegates,i))?;
                f.call(caller,(ui,$($arg),+))
            })?.unwrap_or_default()
        }};
    }
    let mut output = (None, 0);
    match (&result, ints.as_slice()) {
        (None, [false]) => forward!(();a:Object),
        (None, [false, false]) => forward!(();a:Object,b:Object),
        (None, [false, true]) => forward!(();a:Object,x:i32),
        (None, [false, true, true]) => forward!(();a:Object,x:i32,y:i32),
        (None, [false, true, true, false, false]) => {
            forward!(();a:Object,x:i32,y:i32,b:Object,c:Object)
        }
        (Some(ValType::I32), [false]) => output.1 = forward!(i32;a:Object),
        (Some(ValType::I32), [false, false]) => output.1 = forward!(i32;a:Object,b:Object),
        (Some(ValType::I32), [false, true, true]) => output.1 = forward!(i32;a:Object,x:i32,y:i32),
        (Some(ValType::I32), [false, false, false]) => {
            output.1 = forward!(i32;a:Object,b:Object,c:Object)
        }
        (Some(ValType::I32), [false, true, false, true, false]) => {
            output.1 = forward!(i32;a:Object,x:i32,b:Object,y:i32,c:Object)
        }
        (Some(ValType::Ref(_)), [false]) => output.0 = forward!(Object;a:Object),
        (Some(ValType::Ref(_)), [false, false]) => output.0 = forward!(Object;a:Object,b:Object),
        (Some(ValType::Ref(_)), [false, true]) => output.0 = forward!(Object;a:Object,x:i32),
        (Some(ValType::Ref(_)), [false, true, false]) => {
            output.0 = forward!(Object;a:Object,x:i32,b:Object)
        }
        (Some(ValType::Ref(_)), [false, true, true]) => {
            output.0 = forward!(Object;a:Object,x:i32,y:i32)
        }
        _ => return Err(wasmtime::Error::msg("unsupported Swing UI signature")),
    }
    Ok(output)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn update<T: 'static>(
    mut caller: Caller<'_, T>,
    ui: Object,
    graphics: Object,
    component: Object,
    opaque: Option<Func>,
    background: Option<Func>,
    width: Option<Func>,
    height: Option<Func>,
    set_color: Option<Func>,
    fill: Option<Func>,
    paint: Option<Func>,
) -> Result<()> {
    let missing = || wasmtime::Error::msg("missing ComponentUI callback");
    let read = |f: Option<Func>| f.ok_or_else(missing)?.typed::<Object, i32>(&caller);
    let (opaque, width, height) = (read(opaque)?, read(width)?, read(height)?);
    if opaque.call(&mut caller, component)? != 0 {
        let color = background
            .ok_or_else(missing)?
            .typed::<Object, Object>(&caller)?
            .call(&mut caller, component)?;
        set_color
            .ok_or_else(missing)?
            .typed::<(Object, Object), ()>(&caller)?
            .call(&mut caller, (graphics, color))?;
        let w = width.call(&mut caller, component)?;
        let h = height.call(&mut caller, component)?;
        fill.ok_or_else(missing)?
            .typed::<(Object, i32, i32, i32, i32), ()>(&caller)?
            .call(&mut caller, (graphics, 0, 0, w, h))?;
    }
    paint
        .ok_or_else(missing)?
        .typed::<(Object, Object, Object), ()>(&caller)?
        .call(&mut caller, (ui, graphics, component))
}

pub(super) fn defaults<T: 'static>(
    mut caller: Caller<'_, T>,
    table: Object,
    chars: Rooted<ArrayRef>,
    value_of: Option<Func>,
    put: Option<Func>,
) -> Result<()> {
    use super::super::http::char_array;
    let missing = || wasmtime::Error::msg("missing Swing defaults callback");
    let value_of = value_of
        .ok_or_else(missing)?
        .typed::<Object, Object>(&caller)?;
    let put = put
        .ok_or_else(missing)?
        .typed::<(Object, Object, Object), Object>(&caller)?;
    for &key in MultiLookAndFeel::UI_IDS {
        let Some(class) = MultiLookAndFeel::delegate_class(key) else {
            continue;
        };
        let mut string = |s: &str| {
            let units = char_array(&mut caller, &chars, s.encode_utf16())?;
            value_of.call(&mut caller, Some(units.to_eqref()))
        };
        let name = string(key)?;
        let value = string(&class)?;
        put.call(&mut caller, (table, name, value))?;
    }
    Ok(())
}
