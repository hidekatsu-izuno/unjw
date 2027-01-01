#[path = "build/character_data.rs"]
mod character_data;
#[path = "build/constants.rs"]
mod constants;
#[allow(dead_code)]
#[path = "src/java/data_index.rs"]
mod data_index;
#[path = "build/index.rs"]
mod index;

fn main() {
    // The MSVC default (1 MiB) overflows during Java-to-Wasm conversion.
    // Reserve virtual space only. Keep the default stack commit size.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows")
        && std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc")
    {
        println!("cargo:rustc-link-arg-bin=unjw=/STACK:8388608");
    }
    for codec in encoding_rs::java::double_byte::CODECS.iter() {
        codec.verify();
    }
    for codec in encoding_rs::java::host::CODECS.iter() {
        codec.verify();
    }
    encoding_rs::java::iso2022::verify();
    character_data::generate();
    constants::generate();
    let mut locale_data = std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap())
        .join("src/runtime_data");
    if std::env::var_os("CARGO_FEATURE_NATIVE_RUNTIME").is_some()
        && std::env::var_os("CARGO_FEATURE_COMPILER").is_none()
    {
        println!("cargo:rerun-if-env-changed=UNJW_NATIVE_LOCALE_DATA");
        if let Some(path) = std::env::var_os("UNJW_NATIVE_LOCALE_DATA") {
            locale_data = path.into();
        }
    }
    println!("cargo:rustc-env=UNJW_LOCALE_DIR={}", locale_data.display());
    println!("cargo:rustc-check-cfg=cfg(unjw_openssl3)");
    println!("cargo:rustc-check-cfg=cfg(unjw_image)");
    println!("cargo:rustc-check-cfg=cfg(unjw_desktop)");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=build/character_data.rs");
    println!("cargo:rerun-if-changed=build/constants.rs");
    println!("cargo:rerun-if-changed=build/index.rs");
    println!("cargo:rerun-if-changed=src/java/data_index.rs");
    println!("cargo:rerun-if-changed=build/break_rules.rs");
    println!("cargo:rerun-if-env-changed=DEP_OPENSSL_VERSION_NUMBER");
    let version = std::env::var("DEP_OPENSSL_VERSION_NUMBER")
        .ok()
        .and_then(|value| u64::from_str_radix(&value, 16).ok());
    if version.is_some_and(|version| version >= 0x3000_0000) {
        println!("cargo:rustc-cfg=unjw_openssl3");
    }
}
