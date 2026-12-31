//! Optional in-process ABI bridge. Enabling this feature trusts the application,
//! native code, library search paths, and all Java declarations as native code.
#![deny(unsafe_op_in_unsafe_fn)]

mod jni;
mod scalar;

pub use jni::names as jni_names;
use libloading::Library;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

pub const DEFAULT: i32 = 0;
pub const LOADER: i32 = -1;

struct Registration {
    release: i32,
    loader: i32,
}

struct Loaded {
    path: PathBuf,
    library: Library,
    registration: Option<Registration>,
    lookups: usize,
}

/// Library and symbol IDs belong to a single guest runtime. Never transport
/// machine addresses through Java longs. Never recycle identifiers after
/// close, even when a subsequent lookup opens the same file again.
#[derive(Default)]
pub struct Libraries {
    loaded: BTreeMap<i32, Loaded>,
    symbols: BTreeMap<i64, (i32, String)>,
    last_library: i32,
    last_symbol: i64,
    system: Option<Library>,
}

impl Drop for Libraries {
    fn drop(&mut self) {
        // Keep every dependency loaded until all cleanup hooks have run.
        // Failed JNI registrations and FFM-only lookups have no JNI owner.
        for entry in self.loaded.values_mut().rev() {
            if let Some(registration) = entry.registration.take() {
                // SAFETY: open requires trusted JNI lifecycle hooks. We still
                // own the library, and this runtime cannot invoke it again.
                unsafe { jni::on_unload(&entry.library, registration.release) };
            }
        }
    }
}

impl Libraries {
    /// Open a library for an FFM lookup or the JNI class loader.
    ///
    /// # Safety
    /// The application must trust the library, its dependencies, any loader
    /// search paths, initialization/destruction code and supported JNI subset.
    pub unsafe fn open(&mut self, path: &Path, jni_release: Option<i32>) -> Result<i32, String> {
        // SAFETY: same trust contract, using the default loader namespace.
        unsafe { self.open_for(path, jni_release, LOADER) }
    }

    /// A negative loader ID represents a distinct caller namespace. Zero
    /// and positive IDs are reserved for platform and explicit FFM lookups.
    ///
    /// # Safety
    /// As with open, the caller must trust all library code and lifecycle hooks.
    pub unsafe fn open_for(
        &mut self,
        path: &Path,
        jni_release: Option<i32>,
        loader: i32,
    ) -> Result<i32, String> {
        if loader >= 0 {
            return Err("invalid JNI loader".into());
        }
        let existing = self
            .loaded
            .iter()
            .find_map(|(&id, e)| (e.path == path).then_some(id));
        let id = if let Some(id) = existing {
            id
        } else {
            let id = self
                .last_library
                .checked_add(1)
                .ok_or("too many native libraries")?;
            // SAFETY: The launcher's native-access trust contract covers library initialization.
            let library = unsafe { Library::new(path) }.map_err(|e| e.to_string())?;
            self.loaded.insert(
                id,
                Loaded {
                    path: path.to_owned(),
                    library,
                    registration: None,
                    lookups: 0,
                },
            );
            self.last_library = id;
            id
        };
        let entry = self.loaded.get_mut(&id).ok_or("missing native library")?;
        if jni_release.is_none() {
            entry.lookups = entry
                .lookups
                .checked_add(1)
                .ok_or("too many library lookups")?;
        }
        if jni_release.is_some()
            && entry
                .registration
                .as_ref()
                .is_some_and(|r| r.loader != loader)
        {
            return Err(format!(
                "Native Library {} already loaded in another classloader",
                path.display()
            ));
        }
        if let Some(release) = jni_release.filter(|_| entry.registration.is_none()) {
            // SAFETY: The library is live and the caller trusts its JNI entry points.
            if let Err(error) = unsafe { jni::on_load(&entry.library, release) } {
                // Drop a failed first load, retaining any existing FFM lookup.
                if existing.is_none() {
                    self.loaded.remove(&id);
                }
                return Err(error);
            }
            entry.registration = Some(Registration { release, loader });
        }
        Ok(id)
    }

    /// The guest collector has established that no caller or loader lookup
    /// still owns this namespace. Explicit FFM handles have separate owners.
    pub fn release_loader(&mut self, loader: i32) {
        let ids: Vec<_> = self
            .loaded
            .iter()
            .rev()
            .filter_map(|(&id, entry)| {
                entry
                    .registration
                    .as_ref()
                    .is_some_and(|r| r.loader == loader)
                    .then_some(id)
            })
            .collect();
        for id in ids {
            let Some(entry) = self.loaded.get_mut(&id) else {
                continue;
            };
            if let Some(registration) = entry.registration.take() {
                // SAFETY: open_for checked the trusted JNI lifecycle contract.
                // No symbol lookup retains this loader, and its image is live.
                unsafe { jni::on_unload(&entry.library, registration.release) };
            }
            self.release_if_unused(id);
        }
    }

    /// Release one successful FFM open. JNI registrations are independent.
    pub fn close_lookup(&mut self, id: i32) {
        let Some(entry) = self.loaded.get_mut(&id) else {
            return;
        };
        let Some(remaining) = entry.lookups.checked_sub(1) else {
            return;
        };
        entry.lookups = remaining;
        self.release_if_unused(id);
    }

    fn release_if_unused(&mut self, id: i32) {
        if self
            .loaded
            .get(&id)
            .is_some_and(|e| e.lookups == 0 && e.registration.is_none())
        {
            self.symbols.retain(|_, (owner, _)| *owner != id);
            self.loaded.remove(&id);
        }
    }

    fn library(&mut self, id: i32) -> Option<&Library> {
        if id == DEFAULT {
            #[cfg(unix)]
            return Some(
                self.system
                    .get_or_insert_with(|| libloading::os::unix::Library::this().into()),
            );
            #[cfg(windows)]
            {
                if self.system.is_none() {
                    self.system = Some(
                        libloading::os::windows::Library::open_already_loaded("ucrtbase.dll")
                            .ok()?
                            .into(),
                    );
                }
                return self.system.as_ref();
            }
        }
        self.loaded.get(&id).map(|e| &e.library)
    }

    pub fn find(&mut self, library: i32, name: &str) -> Option<i64> {
        if name.is_empty() || name.contains('\0') {
            return None;
        }
        let id = if library < 0 {
            self.loaded.iter().find_map(|(&id, e)| {
                (e.registration.as_ref().is_some_and(|r| r.loader == library)
                    && lookup(&e.library, name).is_some())
                .then_some(id)
            })?
        } else {
            lookup(self.library(library)?, name)?;
            library
        };
        if let Some((&token, _)) = self
            .symbols
            .iter()
            .find(|(_, (n, symbol))| *n == id && symbol == name)
        {
            return Some(token);
        }
        let token = self.last_symbol.checked_sub(1)?;
        self.symbols.insert(token, (id, name.to_owned()));
        self.last_symbol = token;
        Some(token)
    }

    fn resolve(&self, token: i64) -> Option<*mut std::ffi::c_void> {
        let (id, name) = self.symbols.get(&token)?;
        let library = if *id == DEFAULT {
            self.system.as_ref()?
        } else {
            &self.loaded.get(id)?.library
        };
        lookup(library, name)
    }

    /// Invoke a symbol previously found in this runtime.
    ///
    /// # Safety
    /// The descriptor must match the library's C ABI and all native function
    /// preconditions must be satisfied by the calling application. For
    /// variadic functions, fixed must specify the number of named arguments.
    pub unsafe fn downcall(
        &mut self,
        token: i64,
        descriptor: &str,
        args: &[i64],
        fixed: Option<usize>,
        errno: Option<&mut i32>,
    ) -> Option<i64> {
        let function = self.resolve(token)?;
        // SAFETY: The library remains loaded and the caller supplies the ABI.
        unsafe { scalar::call(function, descriptor, args, None, fixed, errno) }
    }

    /// Invoke a scalar JNI method resolved through the loader lookup.
    ///
    /// # Safety
    /// The application must supply matching JNI declarations and use only
    /// the supported JNI operations for the duration of this native frame.
    pub unsafe fn invoke(
        &mut self,
        token: i64,
        descriptor: &str,
        args: &[i64],
        release: i32,
        is_static: bool,
    ) -> Option<i64> {
        let function = self.resolve(token)?;
        let frame = jni::CallFrame::enter(release, is_static)?;
        // SAFETY: JNI provides both leading arguments. All other types are
        // the caller's matching native method declaration.
        unsafe { scalar::call(function, descriptor, args, Some(frame.args()), None, None) }
    }
}

fn lookup(lib: &Library, name: &str) -> Option<*mut std::ffi::c_void> {
    // SAFETY: Resolve an opaque address only. It is never called without
    // the caller's ABI contract and a live borrow of the owning library.
    let ptr = unsafe { *lib.get::<*mut std::ffi::c_void>(name.as_bytes()).ok()? };
    (!ptr.is_null()).then_some(ptr)
}
