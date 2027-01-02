use anyhow::{Context, Result, ensure};
use unjw::wasm::split::{self, HOST, Manifest, PACK, SECTION};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};
use wasmparser::{Parser, Payload};
use wasmtime::{Instance, Linker, Store};

#[derive(Default)]
pub(super) struct Libraries {
    pub(super) modules: Vec<(String, Vec<u8>)>,
    resources: Option<Vec<u8>>,
}

fn section<'a>(bytes: &'a [u8], name: &str) -> Result<Option<&'a [u8]>> {
    let mut found = None;
    for payload in Parser::new(0).parse_all(bytes) {
        if let Payload::CustomSection(s) = payload?
            && s.name() == name
        {
            ensure!(found.replace(s.data()).is_none(), "duplicate {name}");
        }
    }
    Ok(found)
}

impl Libraries {
    pub fn open(
        bytes: &[u8],
        path: &Path,
        overrides: &[(String, PathBuf)],
    ) -> Result<Self> {
        Self::open_inspected(bytes, path, overrides, &mut HashMap::new())
    }

    pub fn open_inspected(
        bytes: &[u8],
        path: &Path,
        overrides: &[(String, PathBuf)],
        inspected: &mut HashMap<&str, Vec<u8>>,
    ) -> Result<Self> {
        let Some(json) = section(bytes, SECTION)? else {
            return Ok(Self::default());
        };
        let manifest: Manifest = serde_json::from_slice(json)?;
        ensure!(!manifest.modules.is_empty(), "empty split manifest");
        for (name, _) in overrides {
            ensure!(
                manifest.modules.iter().any(|m| m.name == *name),
                "unknown split module {name}"
            );
        }
        let mut modules = vec![];
        let mut names = std::collections::HashSet::new();
        for part in manifest.modules {
            ensure!(
                split::valid_name(&part.name) && names.insert(part.name.clone()),
                "invalid split module name"
            );
            let file = overrides
                .iter()
                .find(|(name, _)| name == &part.name)
                .map(|(_, p)| p.clone())
                .unwrap_or_else(|| {
                    path.with_extension("libs")
                        .join(format!("{}.wasm", part.name))
                });
            let content = match inspected.remove(part.name.as_str()) {
                Some(bytes) => bytes,
                None => std::fs::read(&file).with_context(|| {
                    format!("loading split module {} from {}", part.name, file.display())
                })?,
            };
            ensure!(
                split::digest(&content)? == part.sha256,
                "split module {} SHA-256 mismatch: {}",
                part.name,
                file.display()
            );
            modules.push((part.name, content));
        }
        let resources = if let Some(index) = section(bytes, PACK)? {
            let records = modules
                .iter()
                .map(|(_, b)| section(b, PACK)?.context("missing resource records"))
                .collect::<Result<Vec<_>>>()?;
            Some(split::restore(index, records)?)
        } else {
            None
        };
        Ok(Self { modules, resources })
    }
    pub fn is_empty(&self) -> bool {
        self.modules.is_empty()
    }
    pub fn bind<T: 'static>(
        self,
        store: &mut Store<T>,
        linker: &mut Linker<T>,
        instance: Instance,
        cache: Option<&super::aot_cache::Cache>,
        runtime: fn(&mut T) -> &mut super::archive::Runtime,
    ) -> Result<()> {
        if self.is_empty() {
            return Ok(());
        }
        if let Some(pack) = self.resources {
            runtime(store.data_mut())
                .resources()
                .register_owned(pack.into())?;
        }
        linker.instance(&mut *store, HOST, instance)?;
        // Release each input image once Wasmtime has compiled it. In particular,
        // a long-running Servlet must not keep all library files in memory.
        for (name, bytes) in self.modules {
            let (module, time) = super::archive::compile_module(store.engine(), &bytes, cache);
            let module = module.map_err(|e| e.context(format!("compiling split module {name}")))?;
            runtime(store.data_mut()).register_module_metadata(&module, &bytes, time)?;
            linker
                .instantiate(&mut *store, &module)
                .map_err(|e| e.context(format!("linking split module {name}")))?;
        }
        Ok(())
    }
}
