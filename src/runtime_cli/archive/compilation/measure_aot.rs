//! Correlate Wasm function bodies with their native lengths before the
//! runtime drops the Wasm bytes of a newly linked dynamic module.
use crate::runtime_cli::{aot_cache::Cache, core_host};
use unjw_crypto::sha256;
use std::{cell::RefCell, collections::BTreeMap, path::PathBuf};
use wasmparser::{Parser, Payload};

type Digest = [u8; 32];
#[derive(Default)]
struct Body {
    count: usize,
    wasm: usize,
    native: usize,
}
type Image = BTreeMap<Digest, Body>;
thread_local! {
    static IMAGES: RefCell<Option<BTreeMap<Digest, Image>>> = const { RefCell::new(None) };
}

pub(super) fn record(bytes: &[u8], module: &wasmtime::Module) {
    IMAGES.with_borrow_mut(|images| {
        let Some(images) = images else { return };
        images.entry(sha256(bytes).expect("hashing AOT test module")).or_insert_with(|| {
            let mut image = Image::new();
            let mut functions = module.functions();
            for section in Parser::new(0).parse_all(bytes) {
                if let Payload::CodeSectionEntry(body) = section.unwrap() {
                    let body = body.as_bytes();
                    let stats = image.entry(sha256(body).expect("hashing AOT test function")).or_default();
                    stats.count += 1;
                    stats.wasm += body.len();
                    stats.native += functions.next().unwrap().len;
                }
            }
            assert_eq!(functions.len(), 0);
            image
        });
    });
}

#[test]
#[ignore = "requires tests/measure-shared-aot.sh"]
fn compare_dynamic_bodies() -> anyhow::Result<()> {
    let dir = PathBuf::from(std::env::var_os("UNJW_MEASURE_DIR").unwrap());
    let path = dir.join("all.wasm");
    let bytes = std::fs::read(&path)?;
    let cache = Cache::open(&[], Some(&dir.join("all"))).unwrap();
    IMAGES.set(Some(BTreeMap::new()));
    let result = core_host::run(
        &bytes,
        &path,
        &path,
        None,
        &[],
        &[],
        &[],
        &Default::default(),
        core_host::Preloads::new(&[]),
        Some(&cache),
    );
    let mut images = IMAGES.take().unwrap();
    if let Err(e) = result
        && !matches!(
            e.downcast_ref::<wasmtime_wasi::I32Exit>(),
            Some(wasmtime_wasi::I32Exit(0))
        )
    {
        return Err(e);
    }
    let files = std::fs::read_dir(dir.join("all"))?
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|s| s == "cwasm"))
        .count();
    assert_eq!(images.len(), files);
    let main = images.remove(&sha256(&bytes)?).unwrap();
    assert!(images.len() >= 2);
    let mut matches = BTreeMap::<(usize, bool), Body>::new();
    for image in images.values() {
        for (digest, body) in image {
            let copies = images.values().filter(|m| m.contains_key(digest)).count();
            let row = matches
                .entry((copies, main.contains_key(digest)))
                .or_default();
            row.count += body.count;
            row.wasm += body.wasm;
            row.native += body.native;
        }
    }
    println!(
        "additional modules with same body, also in main, functions, Wasm bytes, AOT code bytes"
    );
    for ((copies, shared), row) in matches {
        println!(
            "{copies} {shared} {} {} {}",
            row.count, row.wasm, row.native
        );
    }
    Ok(())
}
