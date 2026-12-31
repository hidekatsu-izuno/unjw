//! Names and defining loaders of Java's standard modules.

use std::{collections::HashMap, sync::OnceLock};

use super::resource::{PLATFORM, SYSTEM};

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub(super) struct NamedModule {
    pub name: &'static str,
    pub loader: u8,
}

impl NamedModule {
    // OpenJDK 21 grants access to boot and platform loader modules.
    // The Java 25 image records a smaller set, observable by querying
    // Module.isNativeAccessEnabled with --add-modules ALL-SYSTEM.
    pub fn native_access(self, release: u16) -> bool {
        match release {
            21 => self.loader != SYSTEM,
            25 => matches!(
                self.name,
                "java.base"
                    | "java.desktop"
                    | "java.instrument"
                    | "java.management"
                    | "java.prefs"
                    | "java.rmi"
                    | "java.security.jgss"
                    | "java.smartcardio"
                    | "jdk.accessibility"
                    | "jdk.attach"
                    | "jdk.compiler"
                    | "jdk.crypto.cryptoki"
                    | "jdk.hotspot.agent"
                    | "jdk.internal.le"
                    | "jdk.internal.vm.ci"
                    | "jdk.jdi"
                    | "jdk.jfr"
                    | "jdk.jpackage"
                    | "jdk.management"
                    | "jdk.management.agent"
                    | "jdk.net"
                    | "jdk.sctp"
                    | "jdk.security.auth"
            ),
            _ => false,
        }
    }

    pub const BASE: Self = Self {
        name: "java.base",
        loader: 0,
    };
}

#[derive(Default)]
struct Modules {
    packages: HashMap<&'static str, NamedModule>,
    names: HashMap<&'static str, NamedModule>,
}

fn read_modules(data: &'static str) -> Modules {
    let mut modules = Modules::default();
    for row in data.lines() {
        let mut fields = row.split('\t');
        let package = fields.next().expect("bundled JDK package");
        let name = fields.next().expect("bundled JDK module name");
        let loader = match fields.next() {
            Some("bootstrap") => 0,
            Some("platform") => PLATFORM,
            Some("system") => SYSTEM,
            _ => unreachable!("bundled JDK module loader"),
        };
        let module = NamedModule { name, loader };
        if !package.is_empty() {
            modules.packages.insert(package, module);
        }
        modules.names.insert(name, module);
    }
    modules
}

fn modules(release: u16) -> Option<&'static Modules> {
    use crate::java::{JavaVersion, platform::module_packages};
    static TABLES: [OnceLock<Modules>; 5] = [const { OnceLock::new() }; 5];
    let index = JavaVersion::compiler_release(release)?.index().checked_sub(1)?;
    Some(TABLES[index].get_or_init(|| read_modules(module_packages(release).unwrap())))
}

pub(super) fn module_of(release: u16, package: &str) -> Option<NamedModule> {
    modules(release)?.packages.get(package).copied()
}

pub(super) fn module_named(release: u16, name: &str) -> Option<NamedModule> {
    modules(release)?.names.get(name).copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_standard_module_names_and_defining_loaders() {
        for release in [11, 17, 21, 25] {
            let compiler = module_of(release, "javax/tools").unwrap();
            assert_eq!(compiler.name, "java.compiler");
            assert_eq!(compiler.loader, PLATFORM);
            assert_eq!(module_of(release, "java/lang").unwrap().name, "java.base");
            assert_eq!(module_named(release, "java.se").unwrap().loader, PLATFORM);
            assert!(module_of(release, "").is_none());
            assert!(module_of(release, "example/app").is_none());
        }
        assert!(module_of(8, "javax/tools").is_none());
    }
}
