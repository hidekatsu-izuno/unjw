//! Save the constructor inputs for a JVM symbolic resolution failure.

use crate::runtime_cli::archive::object::RootedGcExt as _;
use std::collections::HashMap;

use unjw::{java::JavaVersion, wasm::dynamic_class::BuiltinAbi};
use wasmtime::{ExnRef, ExnRefPre, ExnType, Instance, Tag, error::Context};

use super::{
    super::{Runtime, WasiAccess},
    AsContextMut, Caller, Func, GuestArray, Object, Payload, Result, Val, array_classes,
    char_array, dynamic_class, instantiate_image, linkage, string_units,
};

#[derive(Clone)]
pub(super) struct SavedError {
    error: Throwable,
    cause: Option<Throwable>,
    tag: Tag,
}

#[derive(Clone)]
struct Throwable {
    name: String,
    message: Option<Vec<u16>>,
}

#[derive(Eq, Hash, PartialEq)]
struct Constructor {
    release: JavaVersion,
    abi: BuiltinAbi,
    name: String,
    has_message: bool,
}

#[derive(Default)]
pub(super) struct Constructors(HashMap<Constructor, (Instance, Func)>);

impl SavedError {
    pub(super) fn capture<T>(
        caller: &mut Caller<'_, T>,
        classify: Func,
        error: Val,
        symbol: &str,
        target: JavaVersion,
        tag: Tag,
    ) -> Result<Self> {
        let object = throwable_object(caller, error)?;
        let mut error = Throwable::capture(caller, classify, object)?;
        error
            .message
            .get_or_insert_with(|| symbol.encode_utf16().collect());
        let cause = if target.release() >= 17 {
            let cause =
                object.payload_field(&mut *caller, dynamic_class::THROWABLE_CAUSE as usize)?;
            if cause.anyref().flatten().is_some() {
                let cause = throwable_object(caller, cause)?;
                Some(Throwable::capture(caller, classify, cause)?)
            } else {
                None
            }
        } else {
            None
        };
        Ok(Self { error, cause, tag })
    }

    pub(super) fn throw<T: 'static, R>(
        &self,
        caller: &mut Caller<'_, T>,
        state: fn(&mut T) -> &mut Runtime,
        wasi: WasiAccess<T>,
        chars: &GuestArray,
        release: JavaVersion,
    ) -> Result<R> {
        let cause = match &self.cause {
            Some(cause) => cause.create(caller, state, wasi, chars, release, Val::AnyRef(None))?,
            None => Val::AnyRef(None),
        };
        let value = self
            .error
            .create(caller, state, wasi, chars, release, cause)?;
        let ty = ExnType::from_tag_type(&self.tag.ty(&*caller))?;
        let allocator = ExnRefPre::new(&mut *caller, ty);
        let exception = ExnRef::new(&mut *caller, &allocator, &self.tag, &[value])?;
        caller.as_context_mut().throw(exception)
    }
}

impl Throwable {
    fn capture<T>(caller: &mut Caller<'_, T>, classify: Func, object: Object) -> Result<Self> {
        let mut mirror = [Val::AnyRef(None)];
        classify.call(
            &mut *caller,
            &[Val::AnyRef(Some(object.to_anyref().into()))],
            &mut mirror,
        )?;
        let mirror = throwable_object(caller, mirror[0])?;
        let name = mirror.payload_field(&mut *caller, dynamic_class::MIRROR_NAME as usize)?;
        let name =
            string_units(caller, name)?.context("missing resolution exception class name")?;
        let name = String::from_utf16_lossy(&name).replace('.', "/");
        let message =
            object.payload_field(&mut *caller, dynamic_class::THROWABLE_DETAIL as usize)?;
        Ok(Self {
            name,
            message: string_units(caller, message)?,
        })
    }

    fn create<T: 'static>(
        &self,
        caller: &mut Caller<'_, T>,
        state: fn(&mut T) -> &mut Runtime,
        wasi: WasiAccess<T>,
        chars: &GuestArray,
        release: JavaVersion,
        cause: Val,
    ) -> Result<Val> {
        let key = Constructor {
            release,
            abi: linkage::builtin_abi(caller),
            name: self.name.clone(),
            has_message: self.message.is_some(),
        };
        let (image, create) = match state(caller.data_mut())
            .defined_classes
            .resolution_constructors
            .0
            .get(&key)
            .copied()
        {
            Some(entry) => entry,
            None => {
                super::require_compiler()?;
                let wasm = dynamic_class::compile_resolution_throwable(
                    key.release,
                    &key.name,
                    key.has_message,
                    key.abi,
                )
                .map_err(|error| wasmtime::format_err!("{error:#}"))?;
                let image = instantiate_image(caller, state, wasi, &wasm)
                    .map_err(|error| wasmtime::format_err!("{error:#}"))?;
                let create = image
                    .get_func(&mut *caller, dynamic_class::RESOLUTION_THROWABLE)
                    .context("missing resolution exception constructor")?;
                state(caller.data_mut())
                    .defined_classes
                    .resolution_constructors
                    .0
                    .insert(key, (image, create));
                (image, create)
            }
        };
        let message = self
            .message
            .as_ref()
            .map(|message| char_array(caller, chars, message.iter().copied()))
            .transpose()?;
        let mut value = [Val::AnyRef(None)];
        let args = [Val::AnyRef(message.map(|chars| chars.to_anyref()).map(Into::into)), cause];
        array_classes::call(caller, state, image, create, &args, &mut value)?;
        Ok(value[0])
    }
}

fn throwable_object<T>(caller: &mut Caller<'_, T>, value: Val) -> Result<Object> {
    value
        .unwrap_anyref()
        .context("missing resolution exception object")?
        .rooted_struct(caller)?
        .context("invalid resolution exception object")
}
