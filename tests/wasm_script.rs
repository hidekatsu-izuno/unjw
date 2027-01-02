//! Run with cargo test --test wasm_script -- --ignored (requires javac and jar).
use std::{fs, process::Command};
use wasmtime::{
    Config, Engine, Global, GlobalType, Instance, Module, Mutability, Store, Val, ValType,
};

fn run(command: &mut Command) -> String {
    let result = command.output().expect("start test command");
    let stdout = String::from_utf8(result.stdout).unwrap();
    assert!(
        result.status.success(),
        "{command:?}\n{stdout}\n{}",
        String::from_utf8_lossy(&result.stderr)
    );
    stdout
}

#[test]
#[ignore = "requires JDK tools"]
fn compare_wasm_script() -> wasmtime::Result<()> {
    let source = include_str!("fixtures/script-counter.wat");
    let bytes = wat::parse_str(source)?;
    let engine = Engine::new(Config::new().consume_fuel(true))?;
    let module = Module::from_binary(&engine, &bytes)?;
    let mut store = Store::new(&engine, ());
    store.set_fuel(10_000_000)?;
    let counter = |store: &mut Store<()>, step| -> wasmtime::Result<_> {
        let import = Global::new(
            &mut *store,
            GlobalType::new(ValType::I32, Mutability::Const),
            Val::I32(step),
        )?;
        let instance = Instance::new(&mut *store, &module, &[import.into()])?;
        Ok((instance, instance.get_typed_func::<(), i32>(store, "next")?))
    };
    let (_, first) = counter(&mut store, 3)?;
    let mut expected = vec![
        first.call(&mut store, ())?.to_string(),
        first.call(&mut store, ())?.to_string(),
    ];
    let (instance, again) = counter(&mut store, 7)?;
    expected.push(again.call(&mut store, ())?.to_string());
    let numbers = instance
        .get_typed_func::<(i32, i64, f32, f64), (f64, f32, i64, i32)>(&mut store, "numbers")?;
    let (d, f, l, i) = numbers.call(&mut store, (-5, 9007199254740993, -0.0, 2.25))?;
    expected.extend([
        d.to_string(),
        format!("{f:?}"),
        l.to_string(),
        i.to_string(),
    ]);
    let (_, second) = counter(&mut store, 3)?;
    expected.push(second.call(&mut store, ())?.to_string());
    expected.push(again.call(&mut store, ())?.to_string());
    let (binary, next) = counter(&mut store, 3)?;
    expected.push(next.call(&mut store, ())?.to_string());
    expected.push(next.call(&mut store, ())?.to_string());
    for name in ["trap", "spin"] {
        assert!(
            binary
                .get_typed_func::<(), ()>(&mut store, name)?
                .call(&mut store, ())
                .is_err()
        );
    }
    expected.extend(["42".into(), "ok".into()]);

    // The standalone store has no host imports either.
    for source in [
        r#"(module (import "wasi_snapshot_preview1" "fd_write" (func)))"#,
        r#"(module (import "host" "network" (func)))"#,
    ] {
        let denied = Module::from_binary(&engine, &wat::parse_str(source)?)?;
        assert!(Instance::new(&mut store, &denied, &[]).is_err());
    }
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    let classes = root.join("classes");
    fs::create_dir(&classes)?;
    fs::write(classes.join("counter.wat"), source)?;
    fs::write(classes.join("counter.wasm"), bytes)?;
    run(Command::new("javac")
        .args(["--release", "8", "-d"])
        .arg(&classes)
        .arg("tests/fixtures/WasmScriptProbe.java"));
    let jar = root.join("app.jar");
    run(Command::new("jar")
        .arg("cfe")
        .arg(&jar)
        .args(["WasmScriptProbe", "-C"])
        .arg(&classes)
        .arg("."));
    let app = root.join("app.wasm");
    let cli = env!("CARGO_BIN_EXE_unjw");
    for release in ["8", "11", "17", "21", "25"] {
        run(Command::new(cli)
            .args(["wasm", "--java-version", release])
            .arg(&jar)
            .arg("-o")
            .arg(&app));
        let actual = run(Command::new(cli).arg("run").arg(&app));
        assert_eq!(
            actual.lines().collect::<Vec<_>>(),
            expected,
            "Java {release}"
        );
    }
    Ok(())
}
