//! Compare both directions, including non-null references and multiple results.
//! Wasmtime's normal link check allows subtyping, so also require exact equality.
use super::{archive, binary_servlet};
use std::collections::BTreeMap;
use unjw_host_abi::{Import, MODULE};
use wasm_encoder::{EntityType, ImportSection, TypeSection};
use wasmtime::{ExternType, FuncType, Linker, Module, Store};

#[test]
fn archive_host_abi() -> anyhow::Result<()> {
    let engine = super::engine(false)?;
    let mut types = TypeSection::new();
    let mut imports = ImportSection::new();
    for &import in Import::ALL {
        // These imports belong to the compiler's isolated discovery VM.
        if import.name().starts_with("cdi-") {
            continue;
        }
        let (params, results) = import.signature();
        let index = EntityType::Function(types.len());
        types
            .ty()
            .function(params.iter().copied(), results.iter().copied());
        if import.release_qualified() {
            imports.import(MODULE, &import.name_for_release(17), index);
        } else {
            for name in import.names() {
                imports.import(MODULE, name, index);
            }
        }
    }
    let mut wasm = wasm_encoder::Module::new();
    wasm.section(&types).section(&imports);
    let bytes = wasm.finish();
    let module = Module::new(&engine, &bytes)?;

    // Servlet deployments install the entire archive registry plus Servlet imports.
    let runtime = archive::Runtime::new(&[], &[], vec![], None);
    let (host, _) = binary_servlet::Host::prepare(
        runtime,
        &module,
        &bytes,
        b"[]",
        "",
        None,
        &[],
        Default::default(),
        None,
    )?;
    let mut store = Store::new(&engine, host);
    let mut linker = Linker::new(&engine);
    archive::link(&mut linker, binary_servlet::runtime, None)?;
    archive::bind_class_linkage(
        &mut store,
        binary_servlet::runtime,
        None,
        &mut linker,
        &module,
    )?;

    let mut actual = BTreeMap::new();
    let entries: Vec<_> = linker.iter(&mut store).collect();
    for (namespace, name, item) in entries {
        if namespace == MODULE {
            let ty = item.into_func().expect("archive function").ty(&store);
            assert!(actual.insert(name, ty).is_none(), "duplicate {name}");
        }
    }
    let mut errors = Vec::new();
    for entry in module.imports() {
        let name = entry.name();
        let ExternType::Func(expected) = entry.ty() else {
            unreachable!()
        };
        match actual.remove(name) {
            None => errors.push(format!("missing {name}")),
            Some(ty) if !FuncType::eq(&ty, &expected) => {
                errors.push(format!("{name}: expected {expected}, found {ty}"))
            }
            _ => {}
        }
    }
    errors.extend(actual.keys().map(|name| format!("undeclared {name}")));
    assert!(errors.is_empty(), "{MODULE}\n{}", errors.join("\n"));
    linker.instantiate_pre(&module)?;
    Ok(())
}

#[test]
fn archive_host_abi_diagnostics() -> anyhow::Result<()> {
    let engine = super::engine(false)?;
    let mut linker = Linker::new(&engine);
    archive::link(&mut linker, binary_servlet::runtime, None)?;
    for (namespace, name, reason) in [
        (
            "unjw:archive-runtime@99",
            "argument-count",
            "unknown import",
        ),
        (MODULE, "unknown-v1-function", "unknown import"),
        (MODULE, "argument-count", "incompatible import type"),
    ] {
        let bytes = wat::parse_str(format!(
            r#"(module (import "{namespace}" "{name}" (func)))"#
        ))?;
        let module = Module::new(&engine, bytes)?;
        let error = linker
            .instantiate_pre(&module)
            .err()
            .expect("invalid import");
        let message = format!("{error:#}");
        for part in [namespace, name, reason] {
            assert!(message.contains(part), "{message}");
        }
    }
    Ok(())
}
