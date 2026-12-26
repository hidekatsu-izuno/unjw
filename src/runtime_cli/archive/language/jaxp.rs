//! Cache JAXP's file defaults in the current guest. Live System properties
//! and explicit factory attributes are applied separately by the guest.
use super::super::{filesystem, http::char_array_from_slice};
use super::{ArrayRef, Caller, Import, Linker, Result, Rooted, Runtime, abi, units};
use std::sync::Arc;

#[derive(Default)]
pub(in crate::runtime_cli::archive) struct Defaults {
    schema: Option<Arc<[u16]>>,
    stylesheet: Option<Arc<[u16]>>,
    dtd: Option<Arc<[u16]>>,
    malformed: bool,
}

impl Defaults {
    fn overlay(&mut self, runtime: &Runtime, source: filesystem::Configuration<'_>, release: i32) {
        let mut file = Self::default();
        let result = filesystem::read_properties(runtime, source, release, |(key, value)| {
            match String::from_utf16_lossy(&key).as_str() {
                "javax.xml.accessExternalSchema" => file.schema = Some(value.into()),
                "javax.xml.accessExternalStylesheet" => file.stylesheet = Some(value.into()),
                "javax.xml.accessExternalDTD" => file.dtd = Some(value.into()),
                _ => {}
            }
        });
        // Ignore inaccessible files, never install a partially read policy.
        if let Ok(malformed) = result {
            if malformed {
                self.malformed = true;
                return;
            }
            if file.schema.is_some() {
                self.schema = file.schema;
            }
            if file.stylesheet.is_some() {
                self.stylesheet = file.stylesheet;
            }
            if file.dtd.is_some() {
                self.dtd = file.dtd;
            }
        }
    }

    fn load(runtime: &Runtime, release: i32, extra: Option<&[u16]>) -> Self {
        let mut defaults = Self::default();
        // No supported JDK's shipped jaxp.properties sets these keys.
        defaults.overlay(runtime, filesystem::Configuration::Xml, release);
        if release >= 21
            && !defaults.malformed
            && let Some(path) = extra
        {
            defaults.overlay(runtime, filesystem::Configuration::Guest(path, "jaxp.properties", "additional"), release);
        }
        defaults
    }
}

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    for (import, schema) in [
        (Import::JaxpAccessDefaults, false),
        (Import::JaxpSchemaDefaults, true),
    ] {
        linker.func_wrap(
            abi::MODULE,
            import.name(),
            move |mut c: Caller<'_, T>,
                  release: i32,
                  extra: Option<Rooted<ArrayRef>>,
                  template: Rooted<ArrayRef>|
                  -> Result<_> {
                if runtime(c.data_mut()).jaxp_access.is_none() {
                    let path = extra.as_ref().map(|a| units(&mut c, a)).transpose()?;
                    let state = runtime(c.data_mut());
                    state.jaxp_access = Some(Defaults::load(state, release, path.as_deref()));
                }
                let defaults = runtime(c.data_mut()).jaxp_access.as_ref().unwrap();
                let invalid = i32::from(defaults.malformed);
                let primary = if schema {
                    &defaults.schema
                } else {
                    &defaults.stylesheet
                }
                .clone();
                let dtd = defaults.dtd.clone();
                let mut chars = |value: Option<Arc<[u16]>>| {
                    value
                        .map(|v| char_array_from_slice(&mut c, &template, &v))
                        .transpose()
                };
                Ok((invalid, chars(primary)?, chars(dtd)?))
            },
        )?;
    }
    Ok(())
}
