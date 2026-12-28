//! Connections and streams keep shared JarFiles alive. The URL index alone
//! must not keep a mounted file open after its last user has gone away.
use super::{GuestArray, Handle, Import, MODULE, Runtime, archive, units};
use crate::runtime_cli::archive::object::{RootedGcExt as _, StructKey};
use std::{collections::HashMap, sync::Arc};
use wasmtime::{Caller, Linker, Result, Rooted, StructRef, WeakGcRef};

#[derive(Hash, PartialEq, Eq)]
pub(super) struct Key {
    class: StructKey,
    // Embedded images may expose different archives under the same URL.
    resource: i64,
    address: Vec<u16>,
}

#[derive(Default)]
pub(in crate::runtime_cli::archive) struct JarUrlCache {
    files: HashMap<Arc<Key>, WeakGcRef>,
    next_sweep: usize,
}

impl JarUrlCache {
    pub(super) fn evict(&mut self, key: &Arc<Key>) {
        // A late close must not evict a newer handle with the same URL.
        if self
            .files
            .get_key_value(key)
            .is_some_and(|(current, _)| Arc::ptr_eq(current, key))
        {
            self.files.remove(key);
        }
    }
}

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    for (import, modified) in [
        (Import::JarUrlLength, false),
        (Import::JarUrlModified, true),
    ] {
        linker.func_wrap(
            MODULE,
            import.name(),
            move |mut caller: Caller<'_, T>, index: i64, url: GuestArray| -> Result<i64> {
                let address = units(&mut caller, &url)?;
                let end = address
                    .iter()
                    .position(|&c| c == u16::from(b'#'))
                    .unwrap_or(address.len());
                let store = runtime(caller.data_mut()).defined_classes.resources();
                let Some((key, _)) = store
                    .jar_url_kind(index, &address[..end])
                    .map_err(|e| wasmtime::format_err!("{e:#}"))?
                else {
                    return Ok(if modified { 0 } else { -1 });
                };
                if modified {
                    return Ok(key);
                }
                Ok(i64::try_from(
                    store
                        .length(key)
                        .map_err(|e| wasmtime::format_err!("{e:#}"))?,
                )?)
            },
        )?;
    }
    linker.func_wrap(
        MODULE,
        Import::JarUrlLookup.name(),
        move |mut caller: Caller<'_, T>, index: i64, url: GuestArray| -> Result<(i64, i32)> {
            let address = units(&mut caller, &url)?;
            let store = runtime(caller.data_mut()).defined_classes.resources();
            Ok(
                match store
                    .jar_url_kind(index, &address)
                    .map_err(|e| wasmtime::format_err!("{e:#}"))?
                {
                    None => (0, 0),
                    Some((key, kind)) => (key, i32::from(kind) + 1),
                },
            )
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::BootJarCacheClear.name(),
        move |mut caller: Caller<'_, T>| {
            // Boot registers one jar: handler for both file: and nested:
            // archives. Drop this store's cache entries without closing files
            // held by callers. A later close checks key identity in evict().
            runtime(caller.data_mut()).jar_url_cache = JarUrlCache::default();
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::JarUrlCacheGet.name(),
        move |mut caller: Caller<'_, T>,
              url: GuestArray,
              resource: i64,
              template: Rooted<StructRef>|
              -> Result<Option<Rooted<StructRef>>> {
            let key = Key {
                class: StructKey(template.ty(&caller)?),
                resource,
                address: units(&mut caller, &url)?,
            };
            let file = runtime(caller.data_mut())
                .jar_url_cache
                .files
                .get(&key)
                .cloned();
            if let Some(file) = file
                && let Some(live) = file.upgrade(&mut caller)?
            {
                return live.rooted_struct(&mut caller);
            }
            Ok(None)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::JarUrlCachePut.name(),
        move |mut caller: Caller<'_, T>,
              url: GuestArray,
              resource: i64,
              file: Rooted<StructRef>,
              handle: Handle|
              -> Result<()> {
            let key = Arc::new(Key {
                class: StructKey(file.ty(&caller)?),
                resource,
                address: units(&mut caller, &url)?,
            });
            let weak = WeakGcRef::new(&mut caller, file.to_anyref())?;
            let archive = archive(&caller, &handle)?;
            wasmtime::ensure!(
                archive.url_key.set(key.clone()).is_ok(),
                "JAR already cached"
            );
            let cache = &mut runtime(caller.data_mut()).jar_url_cache;
            if cache.files.len() >= cache.next_sweep {
                cache.files.retain(|_, file| !file.is_cleared());
                cache.next_sweep = 64.max(cache.files.len() * 2);
            }
            // Remove the key too: evict() compares the Arc identity.
            if cache.files.get(&key).is_some_and(WeakGcRef::is_cleared) {
                cache.files.remove(&key);
            }
            // Another connection may have finished opening this URL first.
            // The first cached instance keeps its own close notification.
            cache.files.entry(key).or_insert(weak);
            Ok(())
        },
    )?;
    Ok(())
}
