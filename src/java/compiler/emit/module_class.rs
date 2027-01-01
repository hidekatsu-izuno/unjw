//! Generation of a named module's JVM descriptor.

use std::collections::{HashMap, HashSet};

use crate::java::classfile::{
    ModuleDescriptor,
    module::{MANDATED, OPEN, STATIC_PHASE, TRANSITIVE},
};

use super::{
    super::{
        enter::Declarations,
        syntax::{Directive, Module, Name},
    },
    classfile::{put, put_count},
    *,
};

pub(super) fn emit(
    module: &Module,
    source: usize,
    release: JavaVersion,
    declarations: &Declarations<'_>,
    resolver: &Resolver<'_, '_>,
    annotations: &annotations::Declarations,
    source_file: bool,
) -> Result<ClassOutput> {
    let name = joined(&module.name, ".");
    let mut pool = Pool::default();
    let mut attribute = Attribute::default();
    for directive in &module.directives {
        attribute
            .add(
                &mut pool,
                &directive.directive,
                module.open,
                &name,
                &ContextForModule {
                    source,
                    release,
                    declarations,
                    resolver,
                },
            )
            .map_err(|error| source_error(source, Some(directive.span), format!("{error:#}")))?;
    }
    let module_index = pool.module(&name)?;
    if name != "java.base" {
        let base = pool.module("java.base")?;
        if !attribute.requires.iter().any(|entry| entry.name == base) {
            attribute.requires.insert(
                0,
                Requirement {
                    name: base,
                    flags: MANDATED,
                    version: 0,
                },
            );
        }
    }
    let body = attribute.encode(module_index, if module.open { OPEN } else { 0 }, 0)?;
    Ok(ClassOutput {
        header: false,
        internal_name: "module-info".into(),
        source_index: source,
        bytes: classfile::write_module(
            pool,
            44 + release.release(),
            &body,
            &[],
            None,
            annotations,
            source_file,
        )?,
    })
}

pub(crate) fn write_platform_module(module: &ModuleDescriptor, release: u16) -> Result<Vec<u8>> {
    let mut pool = Pool::default();
    let mut attribute = Attribute::default();
    for (name, transitive) in &module.requires {
        let metadata = module.file.requires.get(name);
        let mut flags = metadata.map_or(0, |metadata| metadata.flags);
        if *transitive {
            flags |= TRANSITIVE;
        }
        if module.static_requires.contains(name) {
            flags |= STATIC_PHASE;
        }
        attribute.requires.push(Requirement {
            name: pool.module(name)?,
            flags,
            version: version_index(
                &mut pool,
                metadata.and_then(|entry| entry.version.as_deref()),
            )?,
        });
    }
    attribute.exports = package_access(&mut pool, &module.exports, &module.file.exports_flags)?;
    attribute.opens = package_access(&mut pool, &module.opens, &module.file.opens_flags)?;
    for service in &module.uses {
        attribute.uses.push(pool.class(service)?);
    }
    for (service, implementations) in &module.provides {
        let providers = implementations
            .iter()
            .map(|name| pool.class(name))
            .collect::<Result<_>>()?;
        attribute.provides.push((pool.class(service)?, providers));
    }
    let name = pool.module(&module.name)?;
    let flags = module.file.flags | if module.open { OPEN } else { 0 };
    let version = version_index(&mut pool, module.file.version.as_deref())?;
    let bytes = attribute.encode(name, flags, version)?;
    let packages = module
        .packages
        .iter()
        .map(|package| pool.package(&package.replace('.', "/")))
        .collect::<Result<Vec<_>>>()?;
    classfile::write_module(
        pool,
        44 + release,
        &bytes,
        &packages,
        module.file.main_class.as_deref(),
        &annotations::Declarations::default(),
        true,
    )
}

fn version_index(pool: &mut Pool, version: Option<&str>) -> Result<u16> {
    Ok(version
        .map(|text| pool.utf8(text))
        .transpose()?
        .unwrap_or(0))
}

fn package_access(
    pool: &mut Pool,
    entries: &[(String, Vec<String>)],
    modifiers: &HashMap<String, u16>,
) -> Result<Vec<PackageAccess>> {
    entries
        .iter()
        .map(|(package, modules)| {
            Ok(PackageAccess {
                package: pool.package(&package.replace('.', "/"))?,
                flags: modifiers.get(package).copied().unwrap_or(0),
                targets: modules
                    .iter()
                    .map(|module| pool.module(module))
                    .collect::<Result<_>>()?,
            })
        })
        .collect()
}

struct Requirement {
    name: u16,
    flags: u16,
    version: u16,
}

struct PackageAccess {
    package: u16,
    flags: u16,
    targets: Vec<u16>,
}

#[derive(Default)]
struct Attribute {
    requires: Vec<Requirement>,
    exports: Vec<PackageAccess>,
    opens: Vec<PackageAccess>,
    uses: Vec<u16>,
    provides: Vec<(u16, Vec<u16>)>,
}

struct ContextForModule<'a, 'tree> {
    source: usize,
    release: JavaVersion,
    declarations: &'a Declarations<'tree>,
    resolver: &'a Resolver<'a, 'tree>,
}

impl Attribute {
    fn add(
        &mut self,
        pool: &mut Pool,
        directive: &Directive,
        open: bool,
        name: &str,
        context: &ContextForModule<'_, '_>,
    ) -> Result<()> {
        match directive {
            Directive::Requires {
                module,
                static_phase,
                transitive,
            } => {
                let dependency = joined(module, ".");
                ensure!(
                    name != "java.base",
                    "java.base cannot require another module"
                );
                ensure!(
                    !context.resolver.module_depends_on(&dependency, name),
                    "cyclic module dependency on {dependency}"
                );
                ensure!(
                    context.resolver.has_module(&dependency)
                        || crate::java::platform::has_module(
                            context.release.release(),
                            &dependency
                        ),
                    "module not found: {dependency}"
                );
                if dependency == "java.base" {
                    ensure!(!static_phase, "requires static is invalid for java.base");
                    ensure!(
                        !transitive || context.release >= JavaVersion::Java25,
                        "requires transitive java.base is unavailable for this release"
                    );
                }
                let entry = pool.module(&dependency)?;
                ensure!(
                    !self.requires.iter().any(|other| entry == other.name),
                    "duplicate requires directive for {dependency}"
                );
                let mut flags = 0;
                if *transitive {
                    flags |= TRANSITIVE;
                }
                if *static_phase {
                    flags |= STATIC_PHASE;
                }
                self.requires.push(Requirement {
                    name: entry,
                    flags,
                    version: 0,
                });
            }
            Directive::Exports { package, targets } | Directive::Opens { package, targets } => {
                let package = joined(package, ".");
                let (directives, description) = if matches!(directive, Directive::Exports { .. }) {
                    ensure!(
                        context.declarations.sources().iter().any(|source| source
                            .module
                            .as_deref()
                            == Some(name)
                            && source.package.as_deref() == Some(&package)
                            && !source.top_level_types.is_empty())
                            || context.resolver.has_compiled_package(name, &package),
                        "exported package is empty or missing: {package}"
                    );
                    (&mut self.exports, "exports")
                } else {
                    ensure!(!open, "an open module cannot declare an opens directive");
                    (&mut self.opens, "opens")
                };
                let index = pool.package(&package.replace('.', "/"))?;
                ensure!(
                    !directives.iter().any(|other| index == other.package),
                    "duplicate {description} directive for {package}"
                );
                let mut seen = HashSet::new();
                let mut destinations = Vec::with_capacity(targets.len());
                for target in targets {
                    let target = joined(target, ".");
                    let entry = pool.module(&target)?;
                    ensure!(
                        seen.insert(entry),
                        "duplicate {description} target {target}"
                    );
                    destinations.push(entry);
                }
                directives.push(PackageAccess {
                    package: index,
                    flags: 0,
                    targets: destinations,
                });
            }
            Directive::Uses(service) => {
                let service = service_type(context, service)?;
                let name = context.resolver.binary_name(service);
                let index = pool.class(&name.replace('.', "/"))?;
                ensure!(
                    !self.uses.contains(&index),
                    "duplicate uses directive for {name}"
                );
                self.uses.push(index);
            }
            Directive::Provides {
                service,
                implementations,
            } => {
                let service = service_type(context, service)?;
                let name = context.resolver.binary_name(service);
                let index = pool.class(&name.replace('.', "/"))?;
                ensure!(
                    !self.provides.iter().any(|&(other, _)| index == other),
                    "duplicate provides directive for {name}"
                );
                let mut seen = HashSet::new();
                let mut providers = Vec::with_capacity(implementations.len());
                for implementation in implementations {
                    let implementation = resolve_type(context, implementation)?;
                    let name = context.resolver.binary_name(implementation);
                    let entry = pool.class(&name.replace('.', "/"))?;
                    ensure!(seen.insert(entry), "duplicate service provider {name}");
                    context
                        .resolver
                        .module_provider(context.source, service, implementation)?;
                    providers.push(entry);
                }
                self.provides.push((index, providers));
            }
        }
        Ok(())
    }

    fn encode(self, module: u16, flags: u16, version: u16) -> Result<Vec<u8>> {
        let mut bytes = Vec::new();
        put(&mut bytes, module);
        put(&mut bytes, flags);
        put(&mut bytes, version);
        put_count(&mut bytes, self.requires.len())?;
        for entry in self.requires {
            put(&mut bytes, entry.name);
            put(&mut bytes, entry.flags);
            put(&mut bytes, entry.version);
        }
        for packages in [self.exports, self.opens] {
            put_count(&mut bytes, packages.len())?;
            for entry in packages {
                put(&mut bytes, entry.package);
                put(&mut bytes, entry.flags);
                table(&mut bytes, &entry.targets)?;
            }
        }
        table(&mut bytes, &self.uses)?;
        put_count(&mut bytes, self.provides.len())?;
        for (service, providers) in self.provides {
            put(&mut bytes, service);
            table(&mut bytes, &providers)?;
        }
        Ok(bytes)
    }
}

fn table(bytes: &mut Vec<u8>, indices: &[u16]) -> Result<()> {
    put_count(bytes, indices.len())?;
    for &index in indices {
        put(bytes, index);
    }
    Ok(())
}

fn service_type(context: &ContextForModule<'_, '_>, names: &[Name]) -> Result<Class> {
    let class = resolve_type(context, names)?;
    ensure!(
        !context.resolver.is_enum_class(class),
        "a service cannot be an enum"
    );
    Ok(class)
}

fn resolve_type(context: &ContextForModule<'_, '_>, names: &[Name]) -> Result<Class> {
    let names: Vec<_> = names.iter().map(|name| name.text.as_str()).collect();
    context.resolver.module_type(context.source, &names)
}

fn joined(names: &[Name], separator: &str) -> String {
    names
        .iter()
        .map(|name| name.text.as_str())
        .collect::<Vec<_>>()
        .join(separator)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::java::{classfile::ClassFile, platform::system_modules};

    #[test]
    fn resolves_nested_service_providers() {
        let registry: Vec<_> = r#"
            package p;
            public class Registry {
                public static class Direct implements Runnable {
                    public void run() {}
                }
                public interface Factory {
                    static Runnable provider() { return new Direct(); }
                }
                public enum EnumFactory {
                    VALUE;
                    public static Runnable provider() { return new Direct(); }
                }
                public class Inner implements Runnable { public void run() {} }
                public static abstract class Abstract implements Runnable {}
                public static class Varargs implements Runnable {
                    public Varargs(String... values) {}
                    public void run() {}
                }
                public static class WrongReturn {
                    public static Object provider() { return new Object(); }
                }
            }
        "#
        .encode_utf16()
        .collect();
        let release = JavaVersion::Java11;
        let classpath = ClassPath::with_platform(release);
        let compile_module = |directive: &str| {
            let module: Vec<_> = format!("module example {{ {directive} }}")
                .encode_utf16()
                .collect();
            compile(
                &[
                    SourceFile {
                        file_name: "module-info.java",
                        text: &module,
                    },
                    SourceFile {
                        file_name: "Registry.java",
                        text: &registry,
                    },
                ],
                release,
                &classpath,
            )
        };
        let output = compile_module(
            "provides java.lang.Runnable with p.Registry.Direct, p.Registry.Factory, p.Registry.EnumFactory;",
        )
        .unwrap();
        let module = output
            .iter()
            .find(|file| file.internal_name == "module-info")
            .unwrap();
        let descriptor = ClassFile::read(&module.bytes, release, false)
            .unwrap()
            .module
            .unwrap();
        assert_eq!(
            descriptor.provides,
            vec![(
                "java/lang/Runnable".into(),
                vec![
                    "p/Registry$Direct".into(),
                    "p/Registry$Factory".into(),
                    "p/Registry$EnumFactory".into(),
                ]
            )]
        );
        for (provider, message) in [
            ("Inner", "requires an enclosing instance"),
            ("Abstract", "must be concrete"),
            ("Varargs", "must have a public no-argument constructor"),
            ("WrongReturn", "must return a subtype of the service"),
        ] {
            let directive = format!("provides java.lang.Runnable with p.Registry.{provider};");
            let error = compile_module(&directive).unwrap_err();
            assert!(error.to_string().contains(message), "{error}");
        }
        let error = compile_module("uses p.Registry.EnumFactory;").unwrap_err();
        assert!(error.to_string().contains("a service cannot be an enum"));
    }

    #[test]
    fn round_trips_system_module_descriptors() {
        for target in [
            JavaVersion::Java11,
            JavaVersion::Java17,
            JavaVersion::Java21,
            JavaVersion::Java25,
        ] {
            let system = system_modules(target.release()).unwrap();
            assert!(system.descriptors["java.base"].file.version.is_some());
            for descriptor in system.descriptors.values() {
                let bytes = write_platform_module(descriptor, target.release()).unwrap();
                let file = ClassFile::read(&bytes, target, false).unwrap();
                assert_eq!(file.name, "module-info");
                assert_eq!(file.module.as_ref(), Some(descriptor));
            }
        }
    }
}
