use std::{env, path::PathBuf, process::Command};

fn xcrun(args: &[&str]) -> String {
    let result = Command::new("xcrun")
        .args(args)
        .output()
        .expect("xcrun is required for macOS CryptoKit");
    assert!(
        result.status.success(),
        "xcrun {args:?}: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    String::from_utf8(result.stdout).unwrap().trim().to_string()
}

fn main() {
    println!("cargo:rerun-if-changed=src/gcm.swift");
    println!("cargo:rerun-if-changed=src/security.swift");
    println!("cargo:rerun-if-changed=src/curve25519.swift");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos") {
        return;
    }
    let target = match env::var("CARGO_CFG_TARGET_ARCH").as_deref() {
        Ok("aarch64") => "arm64-apple-macosx11.0",
        Ok("x86_64") => "x86_64-apple-macosx10.15",
        _ => panic!("unsupported macOS CPU for CryptoKit"),
    };
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let sdk = xcrun(&["--sdk", "macosx", "--show-sdk-path"]);
    let swift = PathBuf::from(xcrun(&["--find", "swiftc"]));
    let runtime = swift.parent().unwrap().join("../lib/swift/macosx");
    let status = Command::new(swift)
        .args([
            "-sdk",
            &sdk,
            "-target",
            target,
            "-O",
            "-parse-as-library",
            "-emit-library",
            "-static",
            "-module-name",
            "UnjwGCM",
            "src/gcm.swift",
            "src/security.swift",
            "src/curve25519.swift",
            "-o",
        ])
        .arg(out.join("libunjw_gcm.a"))
        .status()
        .unwrap();
    assert!(status.success(), "CryptoKit bridge compilation failed");
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-search=native={}", runtime.display());
    println!("cargo:rustc-link-search=native={sdk}/usr/lib/swift");
    println!("cargo:rustc-link-lib=static=unjw_gcm");
    println!("cargo:rustc-link-lib=framework=CryptoKit");
    println!("cargo:rustc-link-lib=framework=Security");
    println!("cargo:rustc-link-lib=framework=Foundation");
    println!("cargo:rustc-link-lib=dylib=swiftCore");
}
