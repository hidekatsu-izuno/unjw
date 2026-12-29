use unjw::java::character_names;
mod distribution;
mod fdlibm;
pub(super) mod jaxp;
mod native_library;
pub(super) mod property_expansion;
pub(super) mod security;
mod runtime_version;

use std::collections::BTreeSet;

use unjw::{
    java::{
        identifier::{character_property, identifier_flags},
        source_version::NameQuery,
    },
    wasm::archive_runtime::{self as abi, Import, math::Unary},
};
use wasmtime::{ArrayRef, ArrayRefPre, Caller, EqRef, Linker, Result, Rooted, StructRef, Val};

use super::{
    Runtime,
    http::{char_array, units},
};

pub(super) use unjw::java::properties::PLATFORM_LINE_SEPARATOR;

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    use crate::runtime_cli::heap;

    native_library::link(linker, runtime)?;
    security::link(linker, runtime)?;
    jaxp::link(linker, runtime)?;
    linker.func_wrap(abi::MODULE, Import::AvailableProcessors.name(), || {
        std::thread::available_parallelism()
            .map_or(1, |count| count.get().min(i32::MAX as usize) as i32)
    })?;
    linker.func_wrap(
        abi::MODULE,
        Import::HeapTotalMemory.name(),
        |caller: Caller<'_, T>| heap::capacity(caller),
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::HeapFreeMemory.name(),
        |caller: Caller<'_, T>| heap::free_memory(caller),
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::HeapMaxMemory.name(),
        |caller: Caller<'_, T>| heap::max_memory(caller),
    )?;
    linker.func_wrap(abi::MODULE, Import::MathScaleDouble.name(), libm::scalbn)?;
    linker.func_wrap(abi::MODULE, Import::MathScaleFloat.name(), libm::scalbnf)?;
    linker.func_wrap(abi::MODULE, Import::MathRemainder.name(), libm::remainder)?;
    linker.func_wrap(abi::MODULE, Import::StrictSin.name(), libm::sin)?;
    linker.func_wrap(abi::MODULE, Import::StrictCos.name(), libm::cos)?;
    linker.func_wrap(abi::MODULE, Import::StrictAtan2.name(), libm::atan2)?;
    linker.func_wrap(abi::MODULE, Import::StrictHypot.name(), fdlibm::hypot)?;
    linker.func_wrap(abi::MODULE, Import::StrictPow.name(), |x: f64, y: f64| {
        if (x.abs() == 1.0 && y.is_infinite()) || y.is_nan() {
            f64::NAN
        } else {
            libm::pow(x, y)
        }
    })?;
    linker.func_wrap(
        abi::MODULE,
        Import::StrictUnary.name(),
        |x: f64, index: i32| {
            let op = Unary::from_index(index)
                .ok_or_else(|| wasmtime::Error::msg("invalid strict floating-point operation"))?;
            Ok(match op {
                Unary::Acos => libm::acos(x),
                Unary::Asin => libm::asin(x),
                Unary::Atan => libm::atan(x),
                Unary::Tan => libm::tan(x),
                Unary::Cosh => fdlibm::cosh(x),
                Unary::Sinh => fdlibm::sinh(x),
                Unary::Tanh => fdlibm::tanh(x),
                Unary::Exp => libm::exp(x),
                Unary::Expm1 => libm::expm1(x),
                Unary::Log => fdlibm::log(x),
                Unary::Log10 => fdlibm::log10(x),
                Unary::Log1p => fdlibm::log1p(x),
                Unary::Cbrt => fdlibm::cbrt(x),
            })
        },
    )?;
    linker.func_wrap(abi::MODULE, Import::MathSin.name(), f64::sin)?;
    linker.func_wrap(abi::MODULE, Import::MathCos.name(), f64::cos)?;
    linker.func_wrap(abi::MODULE, Import::MathAtan2.name(), f64::atan2)?;
    linker.func_wrap(abi::MODULE, Import::MathHypot.name(), fdlibm::hypot)?;
    linker.func_wrap(
        abi::MODULE,
        Import::MathUnary.name(),
        |value: f64, index: i32| {
            let operation = Unary::from_index(index)
                .ok_or_else(|| wasmtime::Error::msg("invalid floating-point operation"))?;
            Ok(match operation {
                Unary::Acos => value.acos(),
                Unary::Asin => value.asin(),
                Unary::Atan => value.atan(),
                Unary::Tan => value.tan(),
                Unary::Cosh => fdlibm::cosh(value),
                Unary::Sinh => fdlibm::sinh(value),
                Unary::Tanh => fdlibm::tanh(value),
                Unary::Exp => value.exp(),
                Unary::Expm1 => value.exp_m1(),
                Unary::Log => value.ln(),
                Unary::Log10 => value.log10(),
                Unary::Log1p => fdlibm::log1p(value),
                Unary::Cbrt => fdlibm::cbrt(value),
            })
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::MathPow.name(),
        |base: f64, exponent: f64| {
            if (base.abs() == 1.0 && exponent.is_infinite())
                || (base.is_nan() && exponent != 0.0)
                || exponent.is_nan()
            {
                f64::NAN
            } else {
                base.powf(exponent)
            }
        },
    )?;
    linker.func_wrap(abi::MODULE, Import::MathFmaDouble.name(), f64::mul_add)?;
    linker.func_wrap(abi::MODULE, Import::MathFmaFloat.name(), f32::mul_add)?;
    linker.func_wrap(
        abi::MODULE,
        Import::RandomInitialSeed.name(),
        move |mut caller: Caller<'_, T>, clock: i64| -> Result<i64> {
            let setting = runtime(caller.data_mut())
                .properties
                .get("java.util.secureRandomSeed");
            initial_seed(
                setting.map(String::as_str),
                clock,
                crate::runtime_cli::entropy::rand_bytes,
            )
        },
    )?;
    linker.func_wrap(abi::MODULE, Import::RandomGrid.name(), distribution::grid)?;
    linker.func_wrap(abi::MODULE, Import::RandomSample.name(), distribution::step)?;
    linker.func_wrap(
        abi::MODULE,
        Import::RandomGaussianScale.name(),
        |radius: f64| (-2.0 * fdlibm::log(radius) / radius).sqrt(),
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::AccessFlagQuery.name(),
        unjw::java::access_flags::Query::run,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::ServiceProviderNameError.name(),
        |mut caller: Caller<'_, T>, input: super::http::GuestArray, release: i32| {
            let name = super::http::string(&mut caller, &input)?;
            unjw::java::services::provider_name_error(&name, release)
                .map(|message| char_array(&mut caller, &input, message.encode_utf16()))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::IdentifierFlags.name(),
        identifier_flags,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::CharacterName.name(),
        |mut caller: Caller<'_, T>, point: i32, release: i32, chars: Rooted<ArrayRef>| {
            character_names::name(point, release)
                .map(|name| char_array(&mut caller, &chars, name.encode_utf16()))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::CharacterCodePoint.name(),
        |mut caller: Caller<'_, T>, text: Rooted<ArrayRef>, release: i32| -> Result<i32> {
            let name = units(&mut caller, &text)?;
            Ok(character_names::code_point(&name, release).unwrap_or(-1))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::UnicodeBlockName.name(),
        |mut caller: Caller<'_, T>, text: Rooted<ArrayRef>, release: i32| -> Result<i32> {
            let name = units(&mut caller, &text)?;
            Ok(unjw::java::identifier::block::for_name(&name, release as u16))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::UnicodeScriptName.name(),
        |mut caller: Caller<'_, T>, text: Rooted<ArrayRef>, release: i32| -> Result<i32> {
            let name = units(&mut caller, &text)?;
            Ok(unjw::java::identifier::script::for_name(&name, release as u16))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::CharacterProperty.name(),
        character_property,
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SourceNameCheck.name(),
        |mut caller: Caller<'_, T>,
         text: Rooted<ArrayRef>,
         runtime: i32,
         language: i32,
         query: i32| {
            let query = NameQuery::from_id(query)
                .ok_or_else(|| wasmtime::Error::msg("invalid Java source name query"))?;
            let units = units(&mut caller, &text)?;
            Ok(query.check(&units, runtime, language).map_or(-1, i32::from))
        },
    )?;
    // Use the same launch snapshot as System.setProperties(null), even if
    // application code has replaced the live Properties object.
    linker.func_wrap(
        abi::MODULE,
        Import::StartupProperty.name(),
        move |mut caller: Caller<'_, T>, key: Rooted<ArrayRef>| {
            let name = String::from_utf16(&units(&mut caller, &key)?)?;
            let key_name = format!("{}{name}", unjw::wasm::SYSTEM_PROPERTY_ENV_PREFIX);
            let value = runtime(caller.data_mut())
                .environment
                .get(&key_name)
                .map(|value| value.encode_utf16().collect::<Vec<_>>());
            value
                .map(|value| char_array(&mut caller, &key, value))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SystemProperty.name(),
        move |mut caller: Caller<'_, T>, key: Rooted<ArrayRef>, release: i32| {
            let name = units(&mut caller, &key)?;
            let state = runtime(caller.data_mut());
            state.initialize_encodings(release);
            let value = property(state, &name, release);
            value
                .map(|value| char_array(&mut caller, &key, value))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SystemLineSeparator.name(),
        move |mut caller: Caller<'_, T>, template: Rooted<ArrayRef>| {
            let value = runtime(caller.data_mut())
                .line_separator()
                .encode_utf16()
                .collect::<Vec<_>>();
            char_array(&mut caller, &template, value)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SetSystemProperty.name(),
        move |mut caller: Caller<'_, T>,
              key: Rooted<ArrayRef>,
              value: Option<Rooted<ArrayRef>>,
              release: i32| {
            let name = units(&mut caller, &key)?;
            let replacement = value.map(|value| units(&mut caller, &value)).transpose()?;
            let runtime = runtime(caller.data_mut());
            runtime.initialize_encodings(release);
            let previous = property(runtime, &name, release);
            replace_property(runtime, name, replacement, release);
            previous
                .map(|value| char_array(&mut caller, &key, value))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SystemPropertiesMap.name(),
        move |mut caller: Caller<'_, T>, operation: i32, replacement: Option<Rooted<EqRef>>| {
            use abi::system_properties as op;

            let installed = runtime(caller.data_mut()).system_properties.clone();
            if operation == op::CURRENT || operation == op::INSTALL && installed.is_some() {
                return Ok(installed.map(|map| map.to_rooted(&mut caller)));
            }
            if !matches!(operation, op::INSTALL | op::REPLACE) {
                return Err(wasmtime::format_err!("invalid system properties operation"));
            }
            let owned = replacement
                .map(|map| map.to_owned_rooted(&mut caller))
                .transpose()?;
            let canonical = runtime(caller.data_mut());
            canonical.system_properties = owned;
            if operation == op::REPLACE && replacement.is_none() {
                canonical.properties = canonical
                    .environment
                    .iter()
                    .filter_map(|(name, value)| {
                        name.strip_prefix(unjw::wasm::SYSTEM_PROPERTY_ENV_PREFIX)
                            .map(|key| (key.to_owned(), value.clone()))
                    })
                    .collect();
                canonical.encodings_initialized = false;
                canonical.property_overrides.clear();
                canonical.refresh_post_redirect();
            }
            Ok(replacement)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SystemPropertiesSnapshot.name(),
        move |mut caller: Caller<'_, T>,
              result: Rooted<ArrayRef>,
              chars: Rooted<ArrayRef>,
              string: Rooted<StructRef>,
              release: i32| {
            let state = runtime(caller.data_mut());
            state.initialize_encodings(release);
            let keys = STANDARD_PROPERTIES
                .iter()
                .copied()
                .chain(unjw::java::properties::PROFILE_KEYS.iter().copied())
                .chain(state.properties.keys().map(String::as_str))
                .map(|name| name.encode_utf16().collect::<Vec<_>>())
                .chain(state.property_overrides.keys().cloned())
                .collect::<BTreeSet<_>>();
            let entries = keys
                .into_iter()
                .filter_map(|key| property(state, &key, release).map(|value| (key, value)))
                .collect();
            super::properties::as_guest(&mut caller, &chars, &string, result, entries)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SystemEnvironment.name(),
        move |mut caller: Caller<'_, T>, key: Rooted<ArrayRef>| {
            let text = units(&mut caller, &key)?;
            let Ok(name) = String::from_utf16(&text) else {
                return Ok(None);
            };
            if !guest_environment_name(&name) {
                return Ok(None);
            }
            let Some(value) = runtime(caller.data_mut()).environment.get(&name).cloned() else {
                return Ok(None);
            };
            char_array(&mut caller, &key, value.encode_utf16()).map(Some)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SystemEnvironmentPresent.name(),
        move |mut caller: Caller<'_, T>, key: Rooted<ArrayRef>| {
            let text = units(&mut caller, &key)?;
            let Ok(name) = String::from_utf16(&text) else {
                return Ok(None);
            };
            // Only nullness is observed. Reuse the key as a non-null token
            // without copying the value into the guest, even for empty values.
            let present = guest_environment_name(&name)
                && runtime(caller.data_mut()).environment.contains_key(&name);
            Ok(present.then_some(key))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SystemEnvironmentSnapshot.name(),
        move |mut caller: Caller<'_, T>,
              result: Rooted<ArrayRef>,
              chars: Rooted<ArrayRef>,
              string: Rooted<StructRef>| {
            let mut entries: Vec<_> = runtime(caller.data_mut())
                .environment
                .iter()
                .filter(|(name, _)| guest_environment_name(name))
                .map(|(name, value)| {
                    (
                        name.encode_utf16().collect(),
                        value.encode_utf16().collect(),
                    )
                })
                .collect();
            entries.sort_unstable();
            super::properties::as_guest(&mut caller, &chars, &string, result, entries)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::CompareRuntimeVersions.name(),
        |mut caller: Caller<'_, T>, a: Rooted<ArrayRef>, b: Rooted<ArrayRef>, mode:i32| -> Result<i32> {
            let left=String::from_utf16_lossy(&units(&mut caller,&a)?);
            let right=String::from_utf16_lossy(&units(&mut caller,&b)?);
            Ok(runtime_version::query(&left,&right,mode))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::ParseRuntimeVersion.name(),
        |mut caller: Caller<'_, T>, text: Rooted<ArrayRef>, template: Rooted<ArrayRef>| {
            let text = units(&mut caller, &text)?;
            let Ok(text) = String::from_utf16(&text) else {
                return Ok(None);
            };
            let Some(parts) = runtime_version::numbers(&text) else {
                return Ok(None);
            };
            let ty = template.ty(&caller)?;
            let allocator = ArrayRefPre::new(&mut caller, ty);
            ArrayRef::new_fixed(&mut caller, &allocator, &parts.into_iter().map(Val::I32).collect::<Vec<_>>()).map(Some)
        },
    )?;
    Ok(())
}

const STANDARD_PROPERTIES: &[&str] = &["java.class.path", "user.dir"];

pub(in crate::runtime_cli) fn guest_environment_name(name: &str) -> bool {
    use unjw::wasm::{LAUNCH_COMMAND_ENV, LAUNCH_VM_ARGUMENTS_ENV, SYSTEM_PROPERTY_ENV_PREFIX};

    !name.starts_with(SYSTEM_PROPERTY_ENV_PREFIX)
        && !matches!(
            name,
            abi::ASSERTION_OPTIONS_ENV
                | abi::management::RUNTIME_ARGUMENTS_ENV
                | LAUNCH_COMMAND_ENV
                | LAUNCH_VM_ARGUMENTS_ENV
        )
}

fn property(runtime: &Runtime, key: &[u16], release: i32) -> Option<Vec<u16>> {
    if let Some(value) = runtime.property_overrides.get(key) {
        return value.clone();
    }
    let key = String::from_utf16(key).ok()?;
    if let Some(value) = runtime.properties.get(&key) {
        return Some(value.encode_utf16().collect());
    }
    if key == "java.home" {
        return runtime.default_java_home().map(|home| home.encode_utf16().collect());
    }
    system_property(&key, release).map(|value| value.encode_utf16().collect())
}

const STRICT_POST_REDIRECT: &str = "http.strictPostRedirect";

impl Runtime {
    // The property imports carry the target release, unlike Runtime::new.
    fn initialize_encodings(&mut self, release: i32) {
        if !self.encodings_initialized {
            unjw::java::properties::normalize_encodings(&mut self.properties, release);
            self.encodings_initialized = true;
        }
    }

    // A CookieHandler may change the property while the transport is waiting
    // for a response callback. Publish it independently of the Wasm store.
    pub(super) fn refresh_post_redirect(&self) {
        let enabled = self
            .properties
            .get(STRICT_POST_REDIRECT)
            .is_some_and(|value| value.eq_ignore_ascii_case("true"));
        self.strict_post_redirect
            .store(enabled, std::sync::atomic::Ordering::Relaxed);
    }
}

fn replace_property(runtime: &mut Runtime, key: Vec<u16>, value: Option<Vec<u16>>, release: i32) {
    runtime.property_overrides.remove(&key);
    let Ok(name) = String::from_utf16(&key) else {
        if value.is_some() {
            runtime.property_overrides.insert(key, value);
        }
        return;
    };
    if let Some(text) = value
        .as_deref()
        .and_then(|value| String::from_utf16(value).ok())
    {
        let refresh = name == STRICT_POST_REDIRECT;
        runtime.properties.insert(name, text);
        if refresh {
            runtime.refresh_post_redirect();
        }
        return;
    }
    runtime.properties.remove(&name);
    if name == STRICT_POST_REDIRECT {
        runtime.refresh_post_redirect();
    }
    // Keep the original UTF-16 when it cannot be represented by a Rust string,
    // and remember when a property supplied by the runtime was removed.
    if value.is_some() || name == "java.home" || system_property(&name, release).is_some() {
        runtime.property_overrides.insert(key, value);
    }
}

fn system_property(name: &str, release: i32) -> Option<String> {
    Some(match name {
        "java.class.path" => String::new(),
        "user.dir" => abi::filesystem::ROOT.into(),
        _ => return unjw::java::properties::profile_value(name, release),
    })
}

fn initial_seed(
    setting: Option<&str>,
    clock: i64,
    entropy: impl FnOnce(&mut [u8]) -> std::io::Result<()>,
) -> Result<i64> {
    if !setting.is_some_and(|v| v.eq_ignore_ascii_case("true")) {
        return Ok(clock);
    }
    let mut bytes = [0; 8];
    entropy(&mut bytes)?;
    Ok(i64::from_be_bytes(bytes))
}

#[test]
fn splittable_random_seed_setting() {
    for setting in [None, Some("false"), Some(" true"), Some("1")] {
        assert_eq!(
            initial_seed(setting, 42, |_| panic!("unexpected entropy request")).unwrap(),
            42
        );
    }
    let seed = initial_seed(Some("TrUe"), 42, |out| {
        out.copy_from_slice(&[1, 2, 3, 4, 5, 6, 7, 8]);
        Ok(())
    })
    .unwrap();
    assert_eq!(seed, 0x0102030405060708);
    let failed = initial_seed(Some("true"), 42, |_| {
        Err(std::io::Error::other("entropy unavailable"))
    });
    assert!(failed.is_err());
}
