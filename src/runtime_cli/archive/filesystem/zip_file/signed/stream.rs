//! Track signed entries while a JarInputStream advances through its local headers.

use crate::runtime_cli::MutexExt;
use std::sync::Mutex;

use wasmtime::{Caller, ExternRef, Linker, Rooted, StructRef};

use super::super::{GuestArray, Handle, Import, MODULE, abi, units};
use super::*;
use crate::runtime_cli::http_io::GuestBytes;

struct Verifier {
    manifest: Vec<u8>,
    release: u16,
    limits: std::sync::Arc<crate::runtime_cli::tls::certificates::JarLimits>,
    files: Vec<(String, Vec<u8>)>,
    plan: Option<Plan>,
    active: Active,
    signer: Option<Vec<Vec<std::sync::Arc<[u8]>>>>,
}

enum Active {
    None,
    Metadata(String, Vec<u8>),
    Content(Reader, Vec<Vec<std::sync::Arc<[u8]>>>),
}

impl Verifier {
    fn begin(&mut self, name: &str) -> std::result::Result<(), Error> {
        self.finish()?;
        self.signer = None;
        if self.plan.is_none() {
            let upper = name.to_ascii_uppercase();
            if let Some(file) = upper.strip_prefix("META-INF/") {
                if !file.contains('/')
                    && file
                        .rsplit_once('.')
                        .is_some_and(|(_, suffix)| matches!(suffix, "SF" | "RSA" | "DSA" | "EC"))
                {
                    self.active = Active::Metadata(file.to_owned(), Vec::new());
                }
                return Ok(());
            }
            let mut plan = Plan::from_metadata_files(
                Some(&self.manifest),
                &self.files,
                self.release,
            )?;
            self.limits.restrict(&mut plan)?;
            self.plan = Some(plan);
            self.files.clear();
            self.manifest.clear();
        }
        if let Some(entry) = self.plan.as_ref().and_then(|plan| plan.entry(name)) {
            self.active = Active::Content(entry.reader()?, entry.chains());
        }
        Ok(())
    }

    fn update(&mut self, bytes: &[u8]) -> std::result::Result<(), Error> {
        match &mut self.active {
            Active::None => {}
            Active::Metadata(_, data) => data.extend_from_slice(bytes),
            Active::Content(reader, _) => reader.update(bytes)?,
        }
        Ok(())
    }

    fn finish(&mut self) -> std::result::Result<(), Error> {
        match std::mem::replace(&mut self.active, Active::None) {
            Active::None => {}
            Active::Metadata(name, data) => {
                if self.files.iter().any(|(file, _)| file == &name) {
                    return Err(Error::Metadata);
                }
                self.files.push((name, data));
            }
            Active::Content(mut reader, signers) => {
                reader.finish()?;
                self.signer = Some(signers);
            }
        }
        Ok(())
    }
}

fn status(result: std::result::Result<(), Error>) -> i32 {
    match result {
        Ok(()) => 0,
        Err(Error::Metadata) => abi::SIGNED_METADATA,
        Err(Error::Manifest) => abi::SIGNED_MANIFEST,
        Err(Error::EntryDigest) => abi::SIGNED_ENTRY,
    }
}

fn verifier<'a, T>(
    caller: &'a Caller<'_, T>,
    handle: &Handle,
) -> wasmtime::Result<&'a Mutex<Verifier>> {
    crate::runtime_cli::archive::host_ref(caller, &handle, "invalid signed JarInputStream state")
}

pub(in crate::runtime_cli::archive::filesystem::zip_file) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut crate::runtime_cli::archive::Runtime,
) -> wasmtime::Result<()> {
    linker.func_wrap(
        MODULE,
        Import::JarInputSigningStart.name(),
        move |mut caller: Caller<'_, T>, manifest: GuestArray, release: i32| {
            let length = manifest.len(&caller)? as i32;
            let source = GuestBytes::new(&caller, &manifest, 0, length)?;
            let mut manifest = vec![0; source.len()];
            source.copy_to(&mut caller, 0, &mut manifest)?;
            let limits = crate::runtime_cli::archive::language::security::Settings::jar(runtime(caller.data_mut()), release);
            ExternRef::new(
                &mut caller,
                Mutex::new(Verifier {
                    manifest,
                    limits,
                    release: release as u16,
                    files: Vec::new(),
                    plan: None,
                    active: Active::None,
                    signer: None,
                }),
            )
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::JarInputSigningEntry.name(),
        |mut caller: Caller<'_, T>, handle: Handle, name: GuestArray| {
            let units = units(&mut caller, &name)?;
            let name = String::from_utf16_lossy(&units);
            Ok(status(
                verifier(&caller, &handle)?.lock_unpoisoned().begin(&name),
            ))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::JarInputSigningUpdate.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         data: Option<GuestArray>,
         offset: i32,
         count: i32| {
            if count < 0 {
                return Ok(status(verifier(&caller, &handle)?.lock_unpoisoned().finish()));
            }
            if count == 0
                || matches!(
                    verifier(&caller, &handle)?.lock_unpoisoned().active,
                    Active::None
                )
            {
                return Ok(0);
            }
            let data = data.ok_or_else(|| wasmtime::format_err!("missing JAR read buffer"))?;
            let source = GuestBytes::new(&caller, &data, offset, count)?;
            let mut bytes = vec![0; source.len()];
            source.copy_to(&mut caller, 0, &mut bytes)?;
            Ok(status(
                verifier(&caller, &handle)?.lock_unpoisoned().update(&bytes),
            ))
        },
    )?;
    linker.func_wrap(MODULE, Import::JarInputSignerChains.name(), chains::<T>)?;
    Ok(())
}

fn chains<T: 'static>(
    mut caller: Caller<'_, T>,
    handle: Handle,
    outer: GuestArray,
    inner: GuestArray,
    certificate: Rooted<StructRef>,
) -> wasmtime::Result<Option<GuestArray>> {
    let signers = verifier(&caller, &handle)?.lock_unpoisoned().signer.take();
    let Some(signers) = signers else {
        return Ok(None);
    };
    super::view::materialize(&mut caller, outer, &inner, &certificate, signers).map(Some)
}
