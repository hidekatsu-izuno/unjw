//! Package and module identities of the supported Java platforms.

use std::{
    collections::{HashMap, HashSet},
    io::{Cursor, Read},
    sync::OnceLock,
};
use zip::ZipArchive;

use super::classfile::{
    ModuleDescriptor,
    module::{ModuleFileMetadata, RequiresMetadata},
};

pub(crate) struct SystemModules {
    pub descriptors: HashMap<&'static str, ModuleDescriptor>,
    pub default_modules: HashSet<&'static str>,
    pub default_reads: HashMap<String, HashSet<String>>,
    unnamed_opens: HashMap<&'static str, HashSet<&'static str>>,
}

impl SystemModules {
    pub fn exports_at_runtime(&self, module: &str, package: &str, to: Option<&str>) -> bool {
        self.descriptors.get(module).is_some_and(|descriptor| {
            descriptor.exports_at_runtime(package, to.unwrap_or_default())
        }) || to.is_none() && self.has_unnamed_open(module, package)
    }

    pub fn opens_at_runtime(&self, module: &str, package: &str, to: Option<&str>) -> bool {
        self.descriptors
            .get(module)
            .is_some_and(|descriptor| descriptor.opens_at_runtime(package, to.unwrap_or_default()))
            || to.is_none() && self.has_unnamed_open(module, package)
    }

    fn has_unnamed_open(&self, module: &str, package: &str) -> bool {
        self.unnamed_opens
            .get(module)
            .is_some_and(|packages| packages.contains(package))
    }
}

fn read_descriptors(data: &'static str, packages: &'static str) -> SystemModules {
    fn flags(field: Option<&str>) -> u16 {
        field
            .filter(|value| !value.is_empty())
            .map_or(0, |value| value.parse().expect("bundled JDK module flags"))
    }
    fn text(field: Option<&str>) -> Option<String> {
        field.filter(|value| !value.is_empty()).map(str::to_owned)
    }
    let mut system = SystemModules {
        descriptors: HashMap::new(),
        default_modules: HashSet::new(),
        default_reads: HashMap::new(),
        unnamed_opens: HashMap::new(),
    };
    for row in data.lines() {
        let mut fields = row.split('\t');
        let (kind, module) = (fields.next().unwrap(), fields.next().unwrap());
        if kind == "module" {
            let open = fields.next() == Some("true");
            if fields.next() == Some("true") {
                system.default_modules.insert(module);
            }
            system.descriptors.insert(
                module,
                ModuleDescriptor {
                    name: module.into(),
                    open,
                    file: ModuleFileMetadata {
                        version: text(fields.next()),
                        flags: flags(fields.next()),
                        main_class: text(fields.next()),
                        ..ModuleFileMetadata::default()
                    },
                    ..ModuleDescriptor::default()
                },
            );
            continue;
        }
        let subject = fields.next().expect("bundled JDK module member");
        let descriptor = system
            .descriptors
            .get_mut(module)
            .expect("bundled JDK module descriptor");
        let names = |field: &str| {
            field
                .split(',')
                .filter(|name| !name.is_empty())
                .map(str::to_owned)
                .collect()
        };
        match kind {
            "requires" => {
                let transitive = fields.next() == Some("true");
                if fields.next() == Some("true") {
                    descriptor.static_requires.insert(subject.into());
                }
                let metadata = RequiresMetadata {
                    version: text(fields.next()),
                    flags: flags(fields.next()),
                };
                if metadata.flags != 0 || metadata.version.is_some() {
                    descriptor.file.requires.insert(subject.into(), metadata);
                }
                descriptor.requires.push((subject.into(), transitive));
            }
            "exports" | "opens" => {
                let (packages, metadata) = if kind == "exports" {
                    (&mut descriptor.exports, &mut descriptor.file.exports_flags)
                } else {
                    (&mut descriptor.opens, &mut descriptor.file.opens_flags)
                };
                packages.push((subject.into(), names(fields.next().unwrap_or_default())));
                let access = flags(fields.next());
                if access != 0 {
                    metadata.insert(subject.into(), access);
                }
            }
            "uses" => descriptor.uses.push(subject.into()),
            "provides" => descriptor
                .provides
                .push((subject.into(), names(fields.next().unwrap()))),
            "unnamed" => {
                system
                    .unnamed_opens
                    .entry(module)
                    .or_default()
                    .insert(subject);
            }
            _ => unreachable!("bundled JDK module record {kind}"),
        }
    }
    for row in packages.lines() {
        let mut fields = row.split('\t');
        let (package, module) = (fields.next().unwrap(), fields.next().unwrap());
        if !package.is_empty() {
            let descriptor = system
                .descriptors
                .get_mut(module)
                .expect("system package module");
            descriptor.file.packages_declared = true;
            descriptor.packages.insert(package.replace('/', "."));
        }
    }
    system.default_reads = readability(
        system
            .default_modules
            .iter()
            .map(|name| &system.descriptors[name]),
    );
    system
}

pub(crate) fn readability<'a>(
    modules: impl Iterator<Item = &'a ModuleDescriptor>,
) -> HashMap<String, HashSet<String>> {
    let by_name: HashMap<_, _> = modules
        .map(|module| (module.name.as_str(), module))
        .collect();
    let automatic: Vec<_> = by_name
        .values()
        .filter_map(|module| module.automatic.then_some(module.name.as_str()))
        .collect();
    by_name
        .values()
        .map(|module| {
            if module.automatic {
                return (
                    module.name.clone(),
                    by_name.keys().map(|name| (*name).to_owned()).collect(),
                );
            }
            let mut reads = HashSet::from([module.name.as_str()]);
            let mut pending: Vec<_> = module
                .requires
                .iter()
                .map(|(name, _)| name.as_str())
                .collect();
            if by_name.contains_key("java.base") {
                pending.push("java.base");
            }
            while let Some(name) = pending.pop() {
                let Some(dependency) = by_name.get(name).filter(|_| reads.insert(name)) else {
                    continue;
                };
                if dependency.automatic {
                    reads.extend(automatic.iter().copied());
                } else {
                    pending.extend(
                        dependency
                            .requires
                            .iter()
                            .filter(|(_, transitive)| *transitive)
                            .map(|(name, _)| name.as_str()),
                    );
                }
            }
            (
                module.name.clone(),
                reads.into_iter().map(str::to_owned).collect(),
            )
        })
        .collect()
}

fn read_platform_entry(name: &str) -> String {
    const ARCHIVE: &[u8] = include_bytes!("../runtime_data/platform-modules.zip");
    let mut zip =
        ZipArchive::new(Cursor::new(ARCHIVE)).expect("embedded OpenJDK platform modules archive");
    let mut file = zip
        .by_name(name)
        .expect("embedded OpenJDK platform modules entry");
    let mut text = String::with_capacity(file.size() as usize);
    file.read_to_string(&mut text)
        .expect("reading embedded OpenJDK platform modules");
    text
}

pub(crate) fn system_modules(release: u16) -> Option<&'static SystemModules> {
    static DESCRIPTORS: [OnceLock<String>; 5] = [const { OnceLock::new() }; 5];
    static TABLES: [OnceLock<SystemModules>; 5] = [const { OnceLock::new() }; 5];
    let index = super::JavaVersion::compiler_release(release)?.index().checked_sub(1)?;
    Some(TABLES[index].get_or_init(|| {
        let data = DESCRIPTORS[index]
            .get_or_init(|| read_platform_entry(&format!("module-descriptors-{release}.tsv")));
        read_descriptors(data.as_str(), module_packages(release).unwrap())
    }))
}

pub(crate) fn module_packages(release: u16) -> Option<&'static str> {
    static PACKAGES: [OnceLock<String>; 5] = [const { OnceLock::new() }; 5];
    let index = super::JavaVersion::compiler_release(release)?.index().checked_sub(1)?;
    Some(
        PACKAGES[index]
            .get_or_init(|| read_platform_entry(&format!("modules-{release}.tsv")))
            .as_str(),
    )
}

pub(crate) fn has_module(release: u16, name: &str) -> bool {
    system_modules(release).is_some_and(|modules| modules.descriptors.contains_key(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_release_specific_platform_exports() {
        for release in [11, 17, 21, 25] {
            let system = system_modules(release).unwrap();
            assert!(system.default_modules.contains("java.net.http"));
            assert!(system.exports_at_runtime("java.base", "java.lang", Some("probe.app")));
            assert!(!system.exports_at_runtime(
                "java.base",
                "sun.reflect.annotation",
                Some("probe.app")
            ));
            assert_eq!(
                system.exports_at_runtime("java.base", "sun.reflect.annotation", None),
                release == 11
            );
            assert_eq!(
                system.opens_at_runtime("java.base", "java.lang", None),
                release == 11
            );
        }
    }
}
