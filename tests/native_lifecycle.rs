//! Run with the native-access feature and a JDK on PATH.
#![cfg(all(
    feature = "native-access",
    any(target_os = "linux", target_os = "macos")
))]

use std::{path::Path, process::Command};
use unjw_native_access::{LOADER, Libraries};

#[test]
fn unload_only_successful_jni_registrations() {
    let jdk = Command::new("java")
        .args(["-XshowSettings:properties", "-version"])
        .output()
        .unwrap();
    assert!(jdk.status.success());
    let properties = String::from_utf8_lossy(&jdk.stderr);
    let home = properties
        .lines()
        .find_map(|line| line.trim().strip_prefix("java.home = "))
        .unwrap();
    let include = Path::new(home).join("include");
    let platform = if cfg!(target_os = "macos") {
        "darwin"
    } else {
        "linux"
    };
    let dir = tempfile::tempdir().unwrap();
    let image = dir.path().join("lifecycle.so");
    assert!(
        Command::new("cc")
            .args(["-shared", "-fPIC", "-I"])
            .arg(&include)
            .arg("-I")
            .arg(include.join(platform))
            .args(["tests/fixtures/native-lifecycle.c", "-o"])
            .arg(&image)
            .status()
            .unwrap()
            .success()
    );
    check(&image);
}

fn check(image: &Path) {
    // SAFETY: The local C fixture exports the exact JNI lifecycle ABI and
    // lifecycle(int) returns an int. All handles are dropped before cleanup.
    unsafe {
        let mut observer = Libraries::default();
        let id = observer.open(image, None).unwrap();
        let probe = observer.find(id, "lifecycle").unwrap();
        let mut counts = |reject| {
            observer
                .downcall(probe, "(I)I", &[reject], None, None)
                .unwrap()
        };
        assert_eq!(counts(0), 0);
        {
            let mut libs = Libraries::default();
            let first = libs.open(image, None).unwrap();
            let second = libs.open(image, None).unwrap();
            let old = libs.find(first, "lifecycle").unwrap();
            assert!(libs.find(LOADER, "lifecycle").is_none());
            libs.close_lookup(first);
            assert_eq!(libs.find(second, "lifecycle"), Some(old));
            libs.close_lookup(second);
            assert!(libs.find(first, "lifecycle").is_none());
            let reopened = libs.open(image, None).unwrap();
            assert_ne!(libs.find(reopened, "lifecycle").unwrap(), old);
            assert!(libs.downcall(old, "(I)I", &[0], None, None).is_none());
            libs.close_lookup(reopened);
        }
        assert_eq!(counts(1), 0);
        {
            let mut libs = Libraries::default();
            assert!(libs.open(image, Some(25)).is_err());
            assert!(libs.find(LOADER, "lifecycle").is_none());
        }
        assert_eq!(counts(1), 10);
        {
            let mut libs = Libraries::default();
            let id = libs.open(image, None).unwrap();
            assert!(libs.open(image, Some(25)).is_err());
            assert!(libs.find(id, "lifecycle").is_some());
            assert!(libs.find(LOADER, "lifecycle").is_none());
            assert_eq!(counts(0), 20);
            assert_eq!(libs.open(image, Some(25)).unwrap(), id);
            assert_eq!(libs.open(image, Some(25)).unwrap(), id);
            assert!(libs.find(LOADER, "lifecycle").is_some());
            libs.close_lookup(id);
            let other = LOADER - 1;
            assert!(libs.find(other, "lifecycle").is_none());
            assert!(libs.open_for(image, Some(25), other).is_err());
            assert!(libs.find(LOADER, "lifecycle").is_some());
            assert_eq!(counts(0), 30);
        }
        assert_eq!(counts(0), 31);
        {
            let mut libs = Libraries::default();
            libs.open(image, Some(8)).unwrap();
        }
        assert_eq!(counts(0), 42);
        {
            let mut libs = Libraries::default();
            let keep = libs.open(image, None).unwrap();
            libs.open_for(image, Some(25), -2).unwrap();
            libs.release_loader(-3);
            assert_eq!(counts(0), 52);
            libs.release_loader(-2);
            libs.release_loader(-2);
            assert_eq!(counts(0), 53);
            assert!(libs.find(-2, "lifecycle").is_none());
            assert!(libs.find(keep, "lifecycle").is_some());
            libs.open_for(image, Some(25), -3).unwrap();
            libs.close_lookup(keep);
            assert!(libs.find(-3, "lifecycle").is_some());
        }
        assert_eq!(counts(0), 64);
    }
}
