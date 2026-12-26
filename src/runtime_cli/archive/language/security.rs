//! Security properties for the guest and its runtime engines.
//! Files and includes always resolve against guest mounts.
mod defaults;
mod providers;

use super::super::{
    filesystem::{self, Configuration},
    http::char_array_from_slice,
};
use super::{ArrayRef, Caller, Import, Linker, Result, Rooted, Runtime, abi, units};
use crate::runtime_cli::tls::{certificates, policy};
use std::collections::{HashMap, HashSet};

const OVERRIDE: &str = "security.overridePropertiesFile";
const EPKCS8: &str = "jdk.epkcs8.defaultAlgorithm";
const DEFAULTS: [(&str, &str); 6] = [
    (OVERRIDE, "true"),
    ("keystore.type", "pkcs12"),
    ("keystore.type.compat", "true"),
    ("ssl.KeyManagerFactory.algorithm", "SunX509"),
    ("ssl.TrustManagerFactory.algorithm", "PKIX"),
    ("jdk.sasl.disabledMechanisms", ""),
];

#[derive(Default)]
pub(in crate::runtime_cli::archive) struct Settings {
    // Keep keys in Java's representation, including escaped unpaired surrogates.
    values: HashMap<Vec<u16>, Vec<u16>>,
    error: i32,
    tls: std::sync::OnceLock<policy::Policy>,
    jar: std::sync::OnceLock<std::sync::Arc<certificates::JarLimits>>,
}

fn source_path(path: &str) -> Option<String> {
    // Never route settings through a network URL handler. Reject malformed
    // URLs too, before applying even a Java 8 replacement directive.
    let Some((scheme, _)) = path.split_once(':').filter(|(s, _)| {
        s.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-' | b'.'))
    }) else {
        return Some(path.to_owned());
    };
    if !scheme.eq_ignore_ascii_case("file") {
        return None;
    }
    let url = url::Url::parse(path).ok()?;
    if url.host_str().is_some() || url.query().is_some() {
        return None;
    }
    let mut bytes = url.path().bytes();
    let mut result = Vec::new();
    while let Some(b) = bytes.next() {
        result.push(if b == b'%' {
            let hi = char::from(bytes.next()?).to_digit(16)?;
            let lo = char::from(bytes.next()?).to_digit(16)?;
            (hi * 16 + lo) as u8
        } else {
            b
        });
    }
    String::from_utf8(result).ok()
}

// Expand only path expressions. Property values in the file stay literal.
// An include substitutes an empty string for an undefined system property.
// A missing property in the extra file name cancels that load instead.
fn expanded_path(
    runtime: &Runtime,
    release: i32,
    path: &str,
    include: bool,
) -> Result<Option<String>, String> {
    let expanded = super::property_expansion::expand(path, |key| {
        if key.is_empty() {
            return None;
        }
        let units: Vec<_> = key.encode_utf16().collect();
        match super::property(runtime, &units, release) {
            Some(value) => String::from_utf16(&value).ok(),
            None => include.then(String::new),
        }
    })?;
    // Check the scheme after expansion, including when the entire
    // path came from a single property.
    Ok(source_path(&expanded))
}

impl Settings {
    pub(in crate::runtime_cli::archive) fn jar(
        runtime: &Runtime,
        release: i32,
    ) -> std::sync::Arc<certificates::JarLimits> {
        let settings = runtime
            .security_settings
            .get_or_init(|| Self::load(runtime, release));
        settings
            .jar
            .get_or_init(|| {
                std::sync::Arc::new(certificates::JarLimits::parse(
                    &settings.expanded(certificates::JAR_PROPERTY),
                ))
            })
            .clone()
    }

    pub(in crate::runtime_cli::archive) fn tls(runtime: &Runtime, release: i32) -> policy::Policy {
        let settings = runtime
            .security_settings
            .get_or_init(|| Self::load(runtime, release));
        settings.policy().clone()
    }

    // Keep Security.getProperty unchanged. Resolve only whole include clauses
    // for the consumers of disabledAlgorithms, never recursively.
    fn expanded(&self, property: &str) -> Vec<u16> {
        let get = |name: &str| {
            self.values
                .get(&name.encode_utf16().collect::<Vec<_>>())
                .map(Vec::as_slice)
                .unwrap_or_default()
        };
        let raw = get(property);
        let Ok(text) = String::from_utf16(raw) else {
            return raw.to_vec();
        };
        let mut out = Vec::with_capacity(raw.len());
        for (index, entry) in text.split(',').enumerate() {
            if index != 0 {
                out.push(b',' as u16);
            }
            let mut words = entry.split_whitespace();
            if words.next() == Some("include")
                && words.next() == Some(defaults::CURVES)
                && words.next().is_none()
            {
                out.extend_from_slice(get(defaults::CURVES));
            } else {
                out.extend(entry.encode_utf16());
            }
        }
        out
    }

    pub(in crate::runtime_cli::archive) fn policy(&self) -> &policy::Policy {
        self.tls.get_or_init(|| {
            let policy = policy::Policy::default();
            policy.update(&self.expanded(policy::PROPERTY));
            policy.update_certificates(&self.expanded(certificates::PROPERTY));
            policy
        })
    }

    fn defaults(release: i32) -> Self {
        let mut settings = Self::default();
        providers::defaults(&mut settings, release);
        defaults::install(&mut settings, release);
        if release >= 25 {
            settings.values.insert(
                EPKCS8.encode_utf16().collect(),
                "PBEWithHmacSHA256AndAES_128".encode_utf16().collect(),
            );
        }
        for (key, value) in DEFAULTS {
            let value = if release == 8 && key == "keystore.type" {
                "jks"
            } else {
                value
            };
            settings
                .values
                .insert(key.encode_utf16().collect(), value.encode_utf16().collect());
        }
        settings
    }

    fn load(runtime: &Runtime, release: i32) -> Self {
        let mut settings = Self::defaults(release);
        filesystem::trace_source("java.security", "runtime");
        let (home, explicit) = runtime.startup_java_home();
        if !home.is_empty() {
            let dir = if release == 8 { "lib" } else { "conf" };
            let path = format!("{home}/{dir}/security/java.security");
            if explicit
                || crate::runtime_cli::unix_filesystem::open::resolve_mount_entry(
                    &runtime.mounts,
                    path.as_bytes(),
                )
                .is_ok_and(|(prefix, _, _)| !prefix.is_empty())
            {
                settings.read(
                    runtime,
                    release,
                    path,
                    true,
                    if explicit { "java-home" } else { "mount" },
                );
            }
        }
        if settings.error != 0
            || !settings
                .values
                .get(&OVERRIDE.encode_utf16().collect::<Vec<_>>())
                .is_some_and(|v| String::from_utf16_lossy(v).eq_ignore_ascii_case("true"))
        {
            return settings;
        }
        if let Some(extra) = runtime
            .properties
            .get("java.security.properties")
            .filter(|s| !s.is_empty())
        {
            let replace = extra.starts_with('=');
            let raw = extra.strip_prefix('=').unwrap_or(extra);
            let path = match expanded_path(runtime, release, raw, false) {
                Ok(None) => return settings, // denied URL
                Ok(Some(path)) => Some(path),
                Err(_) if source_path(raw).is_some() => None,
                Err(_) => return settings,
            };
            // Java 8 clears before trying to load an explicitly requested
            // replacement, even when a local placeholder is undefined.
            if replace && release == 8 {
                settings.values.clear();
            }
            if let Some(path) = path {
                settings.read(
                    runtime,
                    release,
                    path,
                    replace,
                    if replace { "replacement" } else { "additional" },
                );
            }
        }
        settings
    }

    fn read(
        &mut self,
        runtime: &Runtime,
        release: i32,
        path: String,
        replace: bool,
        source: &'static str,
    ) {
        enum Task {
            Open(String),
            Denied,
            Close(String),
            Set(Vec<u16>, Vec<u16>),
        }
        let mut stack = vec![Task::Open(path)];
        let mut active = HashSet::new();
        while let Some(task) = stack.pop() {
            let path = match task {
                Task::Set(key, value) => {
                    self.values.insert(key, value);
                    continue;
                }
                Task::Close(path) => {
                    active.remove(&path);
                    continue;
                }
                Task::Denied => {
                    self.error = 2;
                    return;
                }
                Task::Open(path) => path,
            };
            let root = active.is_empty();
            let absolute = filesystem::settings_path(runtime, &path);
            let identity = filesystem::settings_identity(runtime, &absolute);
            if !active.insert(identity.clone()) {
                self.error = 3;
                return;
            }
            let mut entries = Vec::new();
            let result = filesystem::read_properties(
                runtime,
                Configuration::Guest(
                    &absolute,
                    "java.security",
                    if root { source } else { "include" },
                ),
                release,
                |(key, value)| {
                    if release < 25 || !key.iter().copied().eq("include".encode_utf16()) {
                        entries.push(Task::Set(key, value));
                    } else {
                        let Some(file) = String::from_utf16(&value)
                            .ok()
                            .and_then(|v| expanded_path(runtime, release, &v, true).ok().flatten())
                        else {
                            entries.push(Task::Denied);
                            return;
                        };
                        let parent = path
                            .rsplit_once('/')
                            .map_or("", |(p, _)| &path[..p.len() + 1]);
                        entries.push(Task::Open(if file.starts_with('/') {
                            file
                        } else {
                            format!("{parent}{file}")
                        }));
                    }
                },
            );
            let Ok(malformed) = result else {
                if !root {
                    self.error = 2;
                }
                return;
            };
            if malformed && (11..25).contains(&release) {
                self.error = 1;
                return;
            }
            if root && replace {
                self.values.clear();
            }
            stack.push(Task::Close(identity));
            stack.extend(entries.into_iter().rev());
        }
    }
}

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    providers::link(linker, runtime)?;
    linker.func_wrap(
        abi::MODULE,
        Import::ArchiveSignerFilter.name(),
        move |mut c: Caller<'_, T>,
              signers: Rooted<ArrayRef>,
              data: Rooted<ArrayRef>,
              release: i32|
              -> Result<_> {
            use crate::runtime_cli::http_io::GuestBytes;
            use unjw::java::jar_signing::Proof;
            use wasmtime::ArrayRefPre;
            let limits = Settings::jar(runtime(c.data_mut()), release);
            if limits.invalid() {
                return Ok((None, 1i32));
            }
            if !limits.active() {
                return Ok((Some(signers), 0));
            }
            let source = GuestBytes::new(&c, &data, 0, data.len(&c)? as i32)?;
            let mut bytes = vec![0; source.len()];
            source.copy_to(&mut c, 0, &mut bytes)?;
            let mut rest = bytes.as_slice();
            let verification = limits.verification();
            let mut keep = Vec::new();
            let count = signers.len(&c)?;
            for i in 0..count {
                let Some((length, tail)) = rest.split_first_chunk::<4>() else {
                    return Ok((None, 1));
                };
                let n = u32::from_le_bytes(*length) as usize;
                let Some((proofs, tail)) = tail.split_at_checked(n.saturating_mul(9)) else {
                    return Ok((None, 1));
                };
                if proofs
                    .chunks_exact(9)
                    .any(|p| verification.allows(Proof(p.try_into().unwrap())))
                {
                    keep.push(i);
                }
                rest = tail;
            }
            if !rest.is_empty() {
                return Ok((None, 1));
            }
            if keep.is_empty() {
                return Ok((None, 0));
            }
            if keep.len() == count as usize {
                return Ok((Some(signers), 0));
            }
            // ArrayRef::get returns a borrowed GC reference. Root each retained
            // signer before any allocation can move the source array.
            let mut values = Vec::with_capacity(keep.len());
            for i in keep {
                let mut signer = signers.get(&mut c, i)?;
                signer.ensure_rooted(&mut c)?;
                values.push(signer);
            }
            let ty = signers.ty(&c)?;
            let array = ArrayRefPre::new(&mut c, ty);
            Ok((Some(ArrayRef::new_fixed(&mut c, &array, &values)?), 0))
        },
    )?;

    // The guest retains runtime overrides in its Properties object. Only
    // forward values consumed by native algorithm checks.
    linker.func_wrap(
        abi::MODULE,
        Import::SecurityPropertyChanged.name(),
        move |mut c: Caller<'_, T>, key: Rooted<ArrayRef>, value: Rooted<ArrayRef>| -> Result<()> {
            let key = units(&mut c, &key)?;
            let tls = key.iter().copied().eq(policy::PROPERTY.encode_utf16());
            let path = key
                .iter()
                .copied()
                .eq(certificates::PROPERTY.encode_utf16());
            let jar = key
                .iter()
                .copied()
                .eq(certificates::JAR_PROPERTY.encode_utf16());
            let curves = key.iter().copied().eq(defaults::CURVES.encode_utf16());
            if tls || path || jar || curves {
                let value = units(&mut c, &value)?;
                let settings = runtime(c.data_mut())
                    .security_settings
                    .get_mut()
                    .ok_or_else(|| wasmtime::format_err!("security settings not initialized"))?;
                settings.values.insert(key, value);
                if jar || curves {
                    settings.jar.take();
                }
                if let Some(policy) = settings.tls.get() {
                    if tls || curves {
                        policy.update(&settings.expanded(policy::PROPERTY));
                    }
                    if path || curves {
                        policy.update_certificates(&settings.expanded(certificates::PROPERTY));
                    }
                }
            }
            Ok(())
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::SecurityProperty.name(),
        move |mut c: Caller<'_, T>,
              key: Rooted<ArrayRef>,
              release: i32,
              init_only: i32|
              -> Result<_> {
            let name = if init_only == 0 {
                Some(units(&mut c, &key)?)
            } else {
                None
            };
            let state = runtime(c.data_mut());
            let settings = state
                .security_settings
                .get_or_init(|| Settings::load(state, release));
            let status = settings.error;
            let value = name.and_then(|n| settings.values.get(&n)).cloned();
            let array = value
                .map(|v| char_array_from_slice(&mut c, &key, &v))
                .transpose()?;
            Ok((status, array))
        },
    )?;
    Ok(())
}
