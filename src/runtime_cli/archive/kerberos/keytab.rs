//! Read guest keytabs through the same WASI mounts as java.io.File.
//! Cache configuration per runtime. Never retain decoded key material in
//! that cache or consult the host user's Kerberos environment.
use super::super::{
    Runtime,
    dynamic_classes::string_units,
    filesystem,
    object::{Payload, PayloadAllocator},
};
use super::*;
use wasmtime::{ArrayRef, ArrayRefPre, Rooted, StructRef, Val};

pub(in crate::runtime_cli::archive) struct KeyTabConfig {
    default: std::sync::OnceLock<Vec<u16>>,
    candidates: Vec<String>,
    weak: bool,
    sensitive: bool,
}

fn read(runtime: &Runtime, path: &str, release: i32) -> Option<Vec<u8>> {
    filesystem::read_bytes(runtime, &path.encode_utf16().collect::<Vec<_>>(), release).ok()
}

fn normalized(name: &str) -> &str {
    for prefix in ["FILE:", "ANY:FILE:", "SRVTAB:"] {
        if let Some((head, path)) = name.split_at_checked(prefix.len())
            && head.eq_ignore_ascii_case(prefix)
        {
            return path;
        }
    }
    name
}

impl KeyTabConfig {
    fn load(runtime: &Runtime, paths: &[Option<String>], release: i32) -> Self {
        let data = if let Some(file) = &paths[1] {
            read(runtime, file, release).inspect(|_| filesystem::trace_source("krb5.conf", "explicit"))
        } else {
            filesystem::default_krb5_config(runtime, paths[4].as_deref(), release)
        };
        let mut candidates = Vec::new();
        let mut weak = false;
        let mut defaults = false;
        for line in String::from_utf8_lossy(data.as_deref().unwrap_or_default()).lines() {
            let line = line.trim();
            if line.starts_with('[') {
                defaults = line.eq_ignore_ascii_case("[libdefaults]");
            } else if defaults && let Some((key, value)) = line.split_once('=') {
                let value = value.trim().trim_matches(['"', '\'']);
                match key.trim() {
                    "default_keytab_name" => {
                        candidates = value
                            .split_ascii_whitespace()
                            .map(|name| normalized(name).to_owned())
                            .collect()
                    }
                    "allow_weak_crypto" => weak = value.eq_ignore_ascii_case("true"),
                    _ => {}
                }
            }
        }
        Self {
            default: Default::default(),
            candidates,
            weak,
            sensitive: release >= 25
                && paths
                    .get(5)
                    .and_then(Option::as_deref)
                    .is_some_and(|s| s.eq_ignore_ascii_case("true")),
        }
    }

    fn default_path(&self, r: &Runtime, paths: &[Option<String>], release: i32) -> &[u16] {
        self.default.get_or_init(|| {
            let mut path = None;
            for item in &self.candidates {
                let candidate: Vec<_> = item.encode_utf16().collect();
                let exists = filesystem::guest_exists(r, &candidate, release);
                path = Some(candidate);
                if exists {
                    break;
                }
            }
            path.unwrap_or_else(|| {
                let home = paths[2]
                    .as_ref()
                    .or(paths[3].as_ref())
                    .map_or(".", String::as_str);
                format!("{home}/krb5.keytab").encode_utf16().collect()
            })
        })
    }
}

// Keytab v1 uses native byte order. The version itself is always big endian.
struct Input<'a> {
    bytes: &'a [u8],
    native: bool,
}
impl<'a> Input<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let (value, rest) = self.bytes.split_at_checked(n)?;
        self.bytes = rest;
        Some(value)
    }
    fn short(&mut self) -> Option<u16> {
        let b = self.take(2)?.try_into().ok()?;
        Some(if self.native {
            u16::from_ne_bytes(b)
        } else {
            u16::from_be_bytes(b)
        })
    }
    fn int(&mut self) -> Option<i32> {
        let b = self.take(4)?.try_into().ok()?;
        Some(if self.native {
            i32::from_ne_bytes(b)
        } else {
            i32::from_be_bytes(b)
        })
    }
    fn counted(&mut self) -> Option<&'a [u8]> {
        let size = self.short()?;
        self.take(size as usize)
    }
}

struct Key<'a> {
    version: i32,
    kind: i32,
    data: &'a [u8],
}

fn entries<'a>(
    bytes: &'a [u8],
    name: &str,
    release: i32,
    config: &KeyTabConfig,
) -> Option<Vec<Key<'a>>> {
    let (realm, principal) = super::principal(name, 1)?;
    let native = match bytes.get(..2)? {
        [5, 1] => true,
        [5, 2] => false,
        _ => return None,
    };
    let same = |bytes: &[u8], text: &str| {
        if config.sensitive {
            bytes == text.as_bytes()
        } else if bytes.is_ascii() && text.is_ascii() {
            bytes.eq_ignore_ascii_case(text.as_bytes())
        } else {
            String::from_utf8_lossy(bytes).to_lowercase() == text.to_lowercase()
        }
    };
    let mut input = Input {
        bytes: bytes.get(2..)?,
        native,
    };
    let mut keys = Vec::new();
    while !input.bytes.is_empty() {
        let size = input.int()?;
        let body = input.take(size.unsigned_abs() as usize)?;
        if size <= 0 {
            continue;
        }
        let mut record = Input {
            bytes: body,
            native,
        };
        let count = record.short()?.checked_sub(u16::from(native))?;
        let mut matches = same(record.counted()?, realm);
        let mut names = principal.split('/');
        for _ in 0..count {
            let component = record.counted()?;
            matches &= names.next().is_some_and(|s| same(component, s));
        }
        matches &= names.next().is_none();
        record.take(8)?; // name type and timestamp
        let mut version = i32::from(record.take(1)?[0]);
        let kind = i32::from(record.short()?);
        let data = record.counted()?;
        if record.bytes.len() >= 4 {
            let extended = record.int()?;
            if extended != 0 {
                version = extended;
            }
        }
        let supported = match kind {
            17 | 18 => true,
            19 | 20 => release >= 11,
            1 | 3 | 16 | 23 => config.weak,
            _ => false,
        };
        if matches && supported {
            keys.push(Key {
                version,
                kind,
                data,
            });
        }
    }
    keys.reverse();
    keys.sort_by_key(|k| std::cmp::Reverse(k.version));
    Some(keys)
}

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    state: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::KerberosTab.name(),
        move |mut caller: Caller<'_, T>,
              options: GuestArray,
              principal: Option<Rooted<StructRef>>,
              bytes: GuestArray,
              key: Rooted<StructRef>,
              array: GuestArray,
              release: i32|
              -> Result<(GuestArray, i32)> {
            let mut paths = Vec::with_capacity(6);
            for index in 0..options.len(&caller)?.min(6) {
                let value = options.get(&mut caller, index)?;
                paths.push(string_units(&mut caller, value)?.map(|s| String::from_utf16_lossy(&s)));
            }
            if paths.len() < 5 {
                return Ok((array, 0));
            }
            let name = if let Some(principal) = principal {
                let value = principal.payload_field(&mut caller, 0)?;
                string_units(&mut caller, value)?.map(|units| String::from_utf16_lossy(&units))
            } else {
                None
            };
            let runtime = state(caller.data_mut());
            let config = runtime
                .keytab_config
                .get_or_init(|| KeyTabConfig::load(runtime, &paths, release));
            let explicit;
            let path = if let Some(file) = &paths[0] {
                explicit = file.encode_utf16().collect::<Vec<_>>();
                explicit.as_slice()
            } else {
                config.default_path(runtime, &paths, release)
            };
            let Ok(input) = filesystem::read_secret(runtime, path, release) else {
                return Ok((array, 0));
            };
            let (Some(principal), Some(name)) = (principal, name) else {
                return Ok((array, 1));
            };
            let keys = entries(&input, &name, release, config).unwrap_or_default();
            if keys.is_empty() {
                return Ok((array, 1));
            }
            let ty = array.ty(&caller)?;
            let pre = ArrayRefPre::new(&mut caller, ty);
            let output = ArrayRef::new(&mut caller, &pre, &Val::AnyRef(None), keys.len() as u32)?;
            let ty = key.ty(&caller)?;
            let allocator = PayloadAllocator::new(&mut caller, ty);
            for (i, k) in keys.into_iter().enumerate() {
                let data = bytes_array(&mut caller, &bytes, k.data)?;
                let item = PayloadAllocator::allocate(
                    &mut caller,
                    &allocator,
                    &[
                        Val::AnyRef(Some(data.to_anyref().into())),
                        Val::I32(0),
                        Val::I32(k.kind),
                        Val::AnyRef(Some(principal.to_anyref().into())),
                        Val::I32(k.version),
                    ],
                )?;
                output.set(&mut caller, i as u32, Val::AnyRef(Some(item.to_anyref().into())))?;
            }
            Ok((output, 1))
        },
    )?;
    Ok(())
}
