use super::*;
use anyhow::{Context, Result, ensure};
use std::{collections::HashSet, fs, io::Write, path::Path, process::Command};
use wasmtime::{Engine, Store};

#[derive(Default)]
struct Entries {
    servlet: bool,
    desktop: bool,
    command: bool,
    browser: bool,
    split: bool,
}

// Preserve only the records used by the Java host. Executable sections and
// passive Wasm data are already present in the serialized Wasmtime module.
fn metadata(wasm: &[u8]) -> Result<(Vec<u8>, core_host::ModuleFlags, Entries)> {
    use unjw::wasm::{THREAD_SCHEDULER_MARKER, archive_runtime as abi};
    let mut entries = Entries::default();
    let mut flags = core_host::ModuleFlags::default();
    let mut records = wasm_encoder::Module::new();
    let mut scheduler_marker = false;
    for payload in wasmparser::Parser::new(0).parse_all(wasm) {
        let payload = payload?;
        flags.observe(&payload, true);
        if let wasmparser::Payload::CustomSection(section) = payload {
            match section.name() {
                THREAD_SCHEDULER_MARKER => scheduler_marker = true,
                abi::SERVLET_SECTION => entries.servlet = true,
                abi::DESKTOP_SECTION => entries.desktop = true,
                abi::COMMAND_SECTION => entries.command = true,
                abi::BROWSER_SECTION => entries.browser = true,
                unjw::wasm::split::SECTION => entries.split = true,
                _ => {}
            }
            records.section(&wasm_encoder::CustomSection {
                name: section.name().into(),
                data: section.data().into(),
            });
        }
    }
    // The host sees only custom sections. Preserve the engine requirement
    // inferred from class dispatch imports before dropping the import table.
    if !scheduler_marker && flags.scheduler {
        records.section(&wasm_encoder::CustomSection {
            name: THREAD_SCHEDULER_MARKER.into(),
            data: (&[][..]).into(),
        });
    }
    Ok((records.finish(), flags, entries))
}

fn select_systems(
    store: &mut Store<core_host::Host>,
    imports: &HashSet<(&str, &str)>,
    plan: &mut [u8],
) -> Result<()> {
    let exit = plan[PROCESS_EXIT] != 0;
    for (slot, register) in plan[SYSTEM_START..SERVICES]
        .iter_mut()
        .zip(core_host::SYSTEM_GROUPS)
    {
        let mut group = Linker::new(store.engine());
        register(&mut group, exit)?;
        *slot = group
            .iter(&mut *store)
            .any(|(m, n, _)| imports.contains(&(m, n))) as u8;
    }
    Ok(())
}

fn select(module: &Module, servlet: bool, wasm: &[u8], process_exit: bool) -> Result<Vec<u8>> {
    let engine = module.engine();
    let imports: HashSet<_> = module.imports().map(|i| (i.module(), i.name())).collect();
    let mut plan = vec![0; SERVICES + archive::SERVICE_COUNT];
    plan[SERVLET] = servlet as u8;
    plan[CLASS_LINKAGE] = imports.iter().fold(0, |mask, (module, _)| {
        mask | archive::class_linkage::mask(module)
    });
    plan[SYSTEM] = imports
        .iter()
        .any(|(m, _)| !matches!(*m, MODULE | foreign_upcalls::MODULE) && !m.starts_with("unjw."))
        as u8;
    let command = archive::plan_services(&imports, &mut plan[SERVICES..]);
    plan[COMMAND_HOST] = (!servlet && (plan[SYSTEM] != 0 || command)) as u8;
    plan[PROCESS_EXIT] = process_exit as u8;

    // Check the selected imports before invoking the native linker.
    if servlet {
        let mut linker = Linker::new(engine);
        link_servlet_services(&mut linker, &archive::select(&plan, SERVICES))?;
        binary_servlet::link_servlet(&mut linker)?;
        let (host, _) = binary_servlet::Host::prepare(
            archive::Runtime::new(&[], &[], Vec::new(), None),
            module,
            wasm,
            binary_servlet::routes(wasm).context("missing Servlet routes")?,
            "",
            None,
            &[],
            Default::default(),
            None,
        )?;
        let mut servlet_store = Store::new(engine, host);
        verify(
            linker,
            module,
            plan[CLASS_LINKAGE],
            &mut servlet_store,
            binary_servlet::runtime,
            None,
        )?;
    } else {
        // WASI owns its import names. Probe its ordered override groups only
        // when there are system imports. Archive groups use ABI identifiers.
        let probe = core_host::host(
            Path::new(""),
            &[],
            &[],
            &[],
            &Default::default(),
            wasm,
            None,
        )?;
        let mut store = Store::new(engine, probe);
        if plan[SYSTEM] != 0 {
            select_systems(&mut store, &imports, &mut plan)?;
        }
        let mut linker = Linker::new(engine);
        link_command(
            &mut linker,
            &archive::select(&plan, SERVICES),
            &systems(&plan),
            plan[PROCESS_EXIT] != 0,
            plan[COMMAND_HOST] != 0,
        )?;
        verify(
            linker,
            module,
            plan[CLASS_LINKAGE],
            &mut store,
            core_host::runtime,
            (plan[COMMAND_HOST] != 0).then_some(core_host::wasi),
        )?;
    }
    Ok(plan)
}

fn verify<T: 'static>(
    mut linker: Linker<T>,
    module: &Module,
    classes: u8,
    store: &mut Store<T>,
    runtime: fn(&mut T) -> &mut archive::Runtime,
    wasi: Option<fn(&mut T) -> &mut wasmtime_wasi::p1::WasiP1Ctx>,
) -> Result<()> {
    // Each import already carries its exact signature. Avoid searching the
    // entire module again for every helper or every registry function.
    for import in module.imports() {
        if import.module() == foreign_upcalls::MODULE
            || (import.module() == MODULE && helper_export(import.name()).is_some())
        {
            let ty = import.ty();
            let signature = ty.func().context("native helper must be a function")?;
            linker.func_new(
                import.module(),
                import.name(),
                signature.clone(),
                |_, _, _| unreachable!(),
            )?;
        }
    }
    // Ordinary Wasm uses per-store class state and dispatch imports.
    // Register these after the helper stubs so validation needs no runtime compiler.
    archive::class_linkage::Binders::select(classes).install(
        &mut *store,
        runtime,
        wasi,
        &mut linker,
        module,
    )?;
    linker.instantiate_pre(module).map_err(|error| anyhow::anyhow!(
        "native application requires an unavailable host import or runtime code generation: {error:#}"
    ))?;
    Ok(())
}

fn write_image(file: &mut fs::File, image: &[u8]) -> Result<()> {
    file.write_all(&(image.len() as u64).to_le_bytes())?;
    file.write_all(image)?;
    Ok(())
}

fn write_helpers(file: &mut fs::File, module: &Module, engine: &Engine) -> Result<()> {
    for helper in helpers(module) {
        let bytes = match helper {
            Helper::Registry => foreign_upcalls::registry(),
            Helper::Function { name, export } => {
                let (_, release) = name.split_once('/').unwrap();
                let version = release.parse().map_err(anyhow::Error::msg)?;
                if export == "step" {
                    unjw::wasm::compile_array_list_step(version)?
                } else {
                    unjw::java::identifier::compile_loop_table(version)?
                }
            }
        };
        write_image(file, &engine.precompile_module(&bytes)?)?;
    }
    Ok(())
}

pub fn build(wasm: &[u8], output: &Path) -> Result<()> {
    ensure!(
        wasmparser::Parser::is_core_wasm(wasm),
        "native requires a core Wasm module"
    );
    let (records_data, flags, entries) = metadata(wasm)?;
    let Entries {
        servlet, desktop, ..
    } = entries;
    ensure!(!entries.split, "native requires an unsplit module");
    ensure!(!entries.browser, "Web AWT requires unjw run");
    ensure!(
        servlet || entries.command,
        "native requires a unjw command or Servlet"
    );
    ensure!(
        !(desktop && servlet),
        "conflicting desktop and Servlet entries"
    );
    let root = Path::new(env!("UNJW_SOURCE_ROOT"));
    ensure!(
        root.join("src/native_main.rs").is_file(),
        "native builds require the matching unjw source tree at {}",
        root.display()
    );
    let engine = super::super::archive_engine(flags.scheduler, flags.traces)?;
    let module = Module::from_binary(&engine, wasm)
        .map_err(|e| anyhow::anyhow!("compiling native application: {e:#}"))?;
    let plan = select(&module, servlet, wasm, flags.process_exit)?;
    let temp = tempfile::Builder::new().prefix("unjw-native-").tempdir()?;
    let code = temp.path().join("app.aot");
    let records = temp.path().join("metadata.wasm");
    let selection = temp.path().join("selection");
    let mut file = fs::File::create(&code)?;
    write_image(&mut file, &module.serialize()?)?;
    write_helpers(&mut file, &module, &engine)?;
    drop(file);
    fs::write(&records, records_data)?;
    fs::write(&selection, &plan)?;
    if std::env::var_os("UNJW_NATIVE_SIZE_CASE").is_some() {
        fs::write(
            temp.path().join("groups"),
            format!(
                "{SYSTEM_START} {SERVICES}\n{}\n{}",
                core_host::SYSTEM_NAMES.join(" "),
                archive::group_layout()
            ),
        )?;
    }
    drop(module);
    drop(engine);

    // Only the small launcher is specialized per image. The host library
    // uses the checkout's usual release directory across native builds.
    let parent = output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let staging = tempfile::Builder::new()
        .prefix(".unjw-")
        .tempdir_in(parent)?;
    // rustc interprets commas in --emit paths as output separators. Keep
    // user-supplied paths out of that argument, including non-UTF-8 names.
    let executable = temp
        .path()
        .canonicalize()?
        .join(format!("application{}", std::env::consts::EXE_SUFFIX));
    let path = executable
        .to_str()
        .context("native builds require a UTF-8 temporary directory")?;
    ensure!(
        !path.contains(','),
        "native builds require a temporary directory without commas"
    );
    let wrapper = root.join("tools/low-load");
    let mut cargo = if cfg!(target_os = "linux") && wrapper.is_file() {
        let mut command = Command::new(wrapper);
        command.arg("cargo");
        command
    } else {
        Command::new("cargo")
    };
    if let Some(image) = crate::runtime_cli::locale_data::read_image(wasm)? {
        let output = temp.path().canonicalize()?.join("locale-data");
        super::locales::generate(root, &output, &image.selection)?;
        cargo.env("UNJW_NATIVE_LOCALE_DATA", output);
    } else {
        cargo.env_remove("UNJW_NATIVE_LOCALE_DATA");
    }
    let mut features = vec!["native-runtime"];
    if cfg!(feature = "native-access") {
        features.push("native-access");
    }
    if cfg!(feature = "swing") {
        features.push("swing");
    }
    if cfg!(feature = "remote-rmi") {
        features.push("remote-rmi");
    }
    cargo
        .current_dir(root)
        .env("UNJW_NATIVE_CODE", &code)
        .env("UNJW_NATIVE_METADATA", &records)
        .env("UNJW_NATIVE_SELECTION", &selection)
        .args([
            "rustc",
            "--release",
            "--locked",
            "--offline",
            "--no-default-features",
            "--features",
            &features.join(","),
            "--bin",
            "unjw-native",
            "--",
            "--cfg",
            "unjw_image",
            "-Cstrip=symbols",
        ])
        .arg(format!("--emit=link={path}"));
    if desktop {
        cargo.args(["--cfg", "unjw_desktop"]);
    }
    ensure!(
        cargo
            .status()
            .context("starting Cargo for the native host")?
            .success(),
        "building the native host failed"
    );
    let staged = staging.path().join("application");
    fs::copy(&executable, &staged).context("copying native executable")?;
    fs::rename(&staged, output).with_context(|| format!("publishing {}", output.display()))?;
    eprintln!(
        "{}: {} bytes, {} of {} archive service groups, {} of {} system groups, {} host",
        output.display(),
        fs::metadata(output)?.len(),
        plan[SERVICES..].iter().filter(|v| **v != 0).count(),
        archive::SERVICE_COUNT,
        plan[SYSTEM_START..SERVICES]
            .iter()
            .filter(|v| **v != 0)
            .count(),
        core_host::SYSTEM_GROUPS.len(),
        if servlet {
            "servlet"
        } else if plan[COMMAND_HOST] != 0 {
            "system"
        } else {
            "archive"
        }
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_abi_tests_archived_command() -> Result<()> {
        let bytes = include_bytes!("../../../tests/fixtures/host-abi/ArchiveV1.wasm");
        let (_, flags, entries) = metadata(bytes)?;
        assert!(entries.command);
        let engine = super::super::super::archive_engine(flags.scheduler, flags.traces)?;
        let module = Module::from_binary(&engine, bytes)?;
        assert!(
            module
                .imports()
                .any(|i| { i.module() == MODULE && i.name() == "text-decode-known-legacy-utf16" })
        );
        select(&module, false, bytes, flags.process_exit)?;
        Ok(())
    }

    #[test]
    fn native_metadata_preserves_engine_requirements() {
        use unjw::wasm::{self, archive_runtime as abi};
        let mut module = wasm_encoder::Module::new();
        let mut types = wasm_encoder::TypeSection::new();
        types.ty().function([], []);
        module.section(&types);
        let mut imports = wasm_encoder::ImportSection::new();
        imports.import(
            wasm::dynamic_class::INVOCATION_MODULE,
            "invoke",
            wasm_encoder::EntityType::Function(0),
        );
        module.section(&imports);
        for name in [
            abi::COMMAND_SECTION,
            wasm::CORE_EXIT_MARKER,
            abi::stack_trace::SECTION,
        ] {
            module.section(&wasm_encoder::CustomSection {
                name: name.into(),
                data: (&[][..]).into(),
            });
        }
        let (records, flags, entries) = metadata(&module.finish()).unwrap();
        assert!(
            entries.command
                && !entries.servlet
                && !entries.desktop
                && !entries.browser
                && !entries.split
        );
        assert!(flags.scheduler && flags.traces && flags.process_exit);
        assert!(wasm::uses_thread_scheduler(&records));
        assert!(wasm::uses_core_process_exit(&records));
        assert!(archive::stack_trace::section(&records).is_some());
        assert_eq!(metadata(&records).unwrap().0, records);
        let (_, empty, _) = metadata(&wasm_encoder::Module::new().finish()).unwrap();
        assert!(!empty.scheduler && !empty.traces && !empty.process_exit);
    }

    // Exercise the actual native linker validation with one group per
    // module. Registering the whole CLI would conceal missing prerequisites.
    #[test]
    fn host_abi_tests_native_group_modules() -> Result<()> {
        use wasm_encoder::{EntityType, ImportSection, TypeSection};
        let engine = crate::runtime_cli::engine(false)?;
        for (slot, group) in archive::group_imports().enumerate() {
            let mut types = TypeSection::new();
            let mut imports = ImportSection::new();
            for &id in group {
                let (params, results) = id.signature();
                let index = EntityType::Function(types.len());
                types
                    .ty()
                    .function(params.iter().copied(), results.iter().copied());
                for name in id.names() {
                    imports.import(MODULE, name, index);
                }
            }
            let mut wasm = wasm_encoder::Module::new();
            wasm.section(&types).section(&imports);
            let bytes = wasm.finish();
            let module = Module::new(&engine, &bytes)?;
            let plan = select(&module, false, &bytes, false).with_context(|| group[0].name())?;
            assert_eq!(plan[SERVICES + slot], 1, "{}", group[0].name());
        }
        Ok(())
    }

    #[test]
    fn host_abi_tests_system_groups() -> Result<()> {
        let engine = crate::runtime_cli::engine(false)?;
        let host = core_host::host(
            Path::new(""),
            &[],
            &[],
            &[],
            &Default::default(),
            &wasm_encoder::Module::new().finish(),
            None,
        )?;
        let mut store = Store::new(&engine, host);
        for exit in [false, true] {
            let mut seen = HashSet::new();
            for (index, register) in core_host::SYSTEM_GROUPS.iter().enumerate() {
                let mut group = Linker::new(&engine);
                register(&mut group, exit)?;
                let names = group
                    .iter(&mut store)
                    .map(|(m, n, _)| (m.to_owned(), n.to_owned()))
                    .collect::<Vec<_>>();
                assert!(!names.is_empty(), "{}", core_host::SYSTEM_NAMES[index]);
                for (module, name) in names {
                    let mut plan = [0; SERVICES];
                    plan[PROCESS_EXIT] = exit as u8;
                    select_systems(
                        &mut store,
                        &HashSet::from([(module.as_str(), name.as_str())]),
                        &mut plan,
                    )?;
                    let selected = systems(&plan);
                    assert!(selected[index].is_some(), "{module} {name}");
                    assert_eq!(selected.iter().flatten().count(), 1, "{module} {name}");
                    assert!(seen.insert((module, name)));
                }
            }
        }
        Ok(())
    }

    #[test]
    fn command_host_dependencies() {
        let needs_command_host = |system: bool, imports: &HashSet<(&str, &str)>| {
            system || archive::plan_services(imports, &mut [0; archive::SERVICE_COUNT])
        };
        let mut imports = HashSet::from([
            (MODULE, Import::PrintText.name()),
            (MODULE, Import::ReadArgument.name()),
            (MODULE, Import::Exit.name()),
        ]);
        assert!(!needs_command_host(false, &imports));
        assert!(needs_command_host(true, &imports));
        for input in [Import::SystemInputRead, Import::NioSocketInherited] {
            let key = (MODULE, input.name());
            imports.insert(key);
            assert!(needs_command_host(false, &imports));
            imports.remove(&key);
        }
    }
}
