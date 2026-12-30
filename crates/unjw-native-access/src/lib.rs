//! Optional in-process ABI bridge. Enabling this feature trusts the application,
//! native code, library search paths, and all Java declarations as native code.
#![deny(unsafe_op_in_unsafe_fn)]

mod jni;
mod scalar;

pub use jni::names as jni_names;
use libloading::Library;
use std::path::{Path, PathBuf};

pub const DEFAULT: i32 = 0;
pub const LOADER: i32 = -1;

struct Loaded {
    path: PathBuf,
    library: Library,
    jni: bool,
}

/// Library and symbol IDs belong to a single guest runtime. Never transport
/// machine addresses through Java longs. Retain libraries until runtime drop.
#[derive(Default)]
pub struct Libraries {
    loaded: Vec<Loaded>,
    symbols: Vec<(i32, String)>,
    system: Option<Library>,
}

impl Libraries {
    /// Open a library for an FFM lookup or the JNI class loader.
    ///
    /// # Safety
    /// The application must trust the library, its dependencies, any loader
    /// search paths, initialization/destruction code and supported JNI subset.
    pub unsafe fn open(&mut self, path: &Path, jni_release: Option<i32>) -> Result<i32, String> {
        let previous_len = self.loaded.len();
        let index = if let Some(i) = self.loaded.iter().position(|e| e.path == path) {
            i
        } else {
            // SAFETY: The launcher's native-access trust contract covers library initialization.
            let library = unsafe { Library::new(path) }.map_err(|e| e.to_string())?;
            self.loaded.push(Loaded {
                path: path.to_owned(),
                library,
                jni: false,
            });
            self.loaded.len() - 1
        };
        let entry = &mut self.loaded[index];
        if let Some(release) = jni_release.filter(|_| !entry.jni) {
            // SAFETY: The library is live and the caller trusts its JNI entry points.
            if let Err(error) = unsafe { jni::on_load(&entry.library, release) } {
                // Drop a failed first load, retaining any existing FFM lookup.
                if index == previous_len {
                    self.loaded.pop();
                }
                return Err(error);
            }
            entry.jni = true;
        }
        i32::try_from(index + 1).map_err(|_| "too many native libraries".into())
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
        self.loaded
            .get(usize::try_from(id).ok()?.checked_sub(1)?)
            .map(|e| &e.library)
    }

    pub fn find(&mut self, library: i32, name: &str) -> Option<i64> {
        if name.is_empty() || name.contains('\0') {
            return None;
        }
        let id = if library == LOADER {
            self.loaded
                .iter()
                .position(|e| e.jni && lookup(&e.library, name).is_some())? as i32
                + 1
        } else {
            lookup(self.library(library)?, name)?;
            library
        };
        let index = self
            .symbols
            .iter()
            .position(|(n, symbol)| *n == id && symbol == name)
            .unwrap_or_else(|| {
                self.symbols.push((id, name.to_owned()));
                self.symbols.len() - 1
            });
        Some(-1 - index as i64)
    }

    fn resolve(&mut self, token: i64) -> Option<*mut std::ffi::c_void> {
        let (id, name) = self.symbols.get(usize::try_from(!token).ok()?)?.clone();
        lookup(self.library(id)?, &name)
    }

    /// Invoke a symbol previously found in this runtime.
    ///
    /// # Safety
    /// The descriptor must match the library's C ABI and all native function
    /// preconditions must be satisfied by the calling application.
    pub unsafe fn downcall(&mut self, token: i64, descriptor: &str, args: &[i64]) -> Option<i64> {
        let function = self.resolve(token)?;
        // SAFETY: The library remains loaded and the caller supplies the ABI.
        unsafe { scalar::call(function, descriptor, args, None) }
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
        // SAFETY: JNI provides both leading arguments. All other types are
        // the caller's matching native method declaration.
        unsafe {
            scalar::call(
                function,
                descriptor,
                args,
                Some(jni::frame(release, is_static)),
            )
        }
    }
}

fn lookup(lib: &Library, name: &str) -> Option<*mut std::ffi::c_void> {
    // SAFETY: Resolve an opaque address only. It is never called without
    // the caller's ABI contract and a live borrow of the owning library.
    let ptr = unsafe { *lib.get::<*mut std::ffi::c_void>(name.as_bytes()).ok()? };
    (!ptr.is_null()).then_some(ptr)
}
