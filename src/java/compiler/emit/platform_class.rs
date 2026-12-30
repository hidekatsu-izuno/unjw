//! Classfile declarations for Rust implementations registered by the runtime.

use std::collections::HashMap;

use anyhow::{Context, Result};

use crate::{
    java::{
        classfile::{
            ABSTRACT, ANNOTATION, ENUM, FINAL, INTERFACE, NATIVE, PRIVATE, PROTECTED, PUBLIC,
            STATIC, SYNTHETIC,
        },
        compiler::constants::Constant,
    },
    wasm::PlatformClass,
};

use super::{
    body::slots,
    classfile::{ClassHeader, Code, InnerClass, Member, Pool, write},
    method_signature,
};

pub(crate) fn write_platform_class(class: PlatformClass, release: u16) -> Result<Vec<u8>> {
    let is_interface = class.access & INTERFACE != 0;
    const CLASS_FLAGS: u16 = PUBLIC | FINAL | INTERFACE | ABSTRACT | SYNTHETIC | ANNOTATION | ENUM;
    let inner_class = class.name.rsplit_once('$').map(|(owner, name)| InnerClass {
        class: class.name.to_owned(),
        owner: (!name.starts_with(|ch: char| ch.is_ascii_digit())).then(|| owner.to_owned()),
        simple_name: (!name.starts_with(|ch: char| ch.is_ascii_digit())).then(|| name.to_owned()),
        access: (class.access & (CLASS_FLAGS | PRIVATE | PROTECTED | STATIC))
            | if class.access & (INTERFACE | ENUM) != 0 {
                STATIC
            } else {
                0
            },
    });
    let mut access = class.access & CLASS_FLAGS;
    if !is_interface {
        access |= 0x0020; // ACC_SUPER
    }
    let superclass = if is_interface {
        Some("java/lang/Object")
    } else {
        class.parent
    };
    let interfaces: Vec<_> = class.interfaces.into_iter().map(str::to_owned).collect();
    let mut pool = Pool::default();
    let mut field_constants = HashMap::new();
    let fields: Vec<_> = class
        .fields
        .into_iter()
        .map(|field| {
            let reference = field.reference;
            if let Some(literal) = field.constant {
                let constant = Constant::from_classfile(literal, &reference.descriptor)
                    .context("invalid platform ConstantValue descriptor")?;
                field_constants.insert(reference.name.clone(), pool.constant_value(&constant)?);
            }
            Ok(Member {
                annotations: Default::default(),
                exceptions: Vec::new(),
                signature: crate::wasm::platform_field_signature(
                    class.name,
                    &reference.name,
                    &reference.descriptor,
                    release,
                )
                .map(str::to_owned),
                access: field.access,
                name: reference.name,
                descriptor: reference.descriptor,
                body: None,
                parameters: Vec::new(),
            })
        })
        .collect::<Result<_>>()?;
    let methods = class
        .methods
        .into_iter()
        .map(|(access, reference)| {
            let body = if access & (ABSTRACT | NATIVE) == 0 {
                let (parameters, _) = method_signature(&reference.descriptor)
                    .context("invalid runtime method descriptor")?;
                let max_locals = u16::from(access & STATIC == 0)
                    + parameters.into_iter().map(slots).sum::<u16>();
                let mut code = Code::default();
                code.op(&[0x01], 0, 1)?; // aconst_null
                code.op(&[0xbf], 1, 0)?; // athrow
                Some(code.body(max_locals, Vec::new(), Vec::new())?)
            } else {
                None
            };
            Ok(Member {
                annotations: Default::default(),
                exceptions: crate::wasm::platform_method_exceptions(
                    class.name,
                    &reference.name,
                    &reference.descriptor,
                    release,
                )
                .iter()
                .map(|name| (*name).to_owned())
                .collect(),
                signature: crate::wasm::platform_method_signature(
                    class.name,
                    &reference.name,
                    &reference.descriptor,
                    release,
                )
                .map(str::to_owned),
                access,
                name: reference.name,
                descriptor: reference.descriptor,
                body,
                parameters: Vec::new(),
            })
        })
        .collect::<Result<Vec<_>>>()?;
    write(
        pool,
        ClassHeader {
            source_file: None,
            name: class.name,
            superclass,
            interfaces: &interfaces,
            signature: crate::wasm::platform_class_signature(class.name, release),
            record: None,
            permits: None,
            inner_classes: inner_class.as_slice(),
            enclosing: None,
            nest_host: None,
            nest_members: &[],
            major: 44 + release,
            access,
            runtime_binding: true,
            field_constants: Some(&field_constants),
            visible_annotations: &class.annotations,
            invisible_annotations: &[],
            annotation_defaults: Some(&class.annotation_defaults),
            type_annotations: None,
        },
        &fields,
        &methods,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        java::{
            JavaVersion,
            classfile::{ClassFile, ClassNesting, Literal, Number},
        },
        wasm::platform_classes,
    };

    /// Export the application-loader API without linking the reference JARs.
    #[test]
    #[ignore = "invoked by tests/compare-jakarta-api.sh with a temporary output directory"]
    fn export_jakarta_declarations() {
        let root = std::path::PathBuf::from(std::env::var_os("UNJW_API_OUTPUT").unwrap());
        for declaration in platform_classes(25).filter(|ty| ty.name.starts_with("jakarta/")) {
            assert!(declaration.application);
            let file = root.join(format!("{}.class", declaration.name));
            let bytes = write_platform_class(declaration, 25).unwrap();
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, bytes).unwrap();
        }
    }

    /// Generate the same virtual classfiles used for runtime resource lookup.
    #[test]
    #[ignore = "invoked by tests/compare-java-se.sh with a temporary output directory"]
    fn export_java_se_declarations() {
        let root = std::path::PathBuf::from(std::env::var_os("UNJW_API_OUTPUT").unwrap());
        for declaration in platform_classes(25) {
            if declaration.application || declaration.module.is_empty() {
                continue;
            }
            let file = root
                .join(declaration.module)
                .join(format!("{}.class", declaration.name));
            let bytes = write_platform_class(declaration, 25).unwrap();
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, bytes).unwrap();
        }
    }

    #[test]
    fn all_runtime_jakarta_types_have_javax_aliases() {
        use crate::wasm::archive_runtime::jakarta_alias;

        for release in [8, 11, 17, 21, 25] {
            let mut count = 0;
            for class in platform_classes(release) {
                let Some(suffix) = class.name.strip_prefix("jakarta/") else {
                    continue;
                };
                count += 1;
                let legacy = format!("javax/{suffix}");
                assert!(crate::wasm::runtime_jakarta_alias(&legacy), "{legacy}");
                assert!(
                    crate::wasm::runtime_jakarta_alias(&legacy.replace('/', ".")),
                    "{legacy}"
                );
                assert_eq!(
                    crate::java::classfile::jakarta_suffix(&legacy, '/'),
                    Some(suffix),
                    "Java {release} {}",
                    class.name
                );
                assert_eq!(
                    jakarta_alias(&legacy.replace('/', "."), false),
                    Some(class.name.replace('/', ".")),
                    "Java {release} {}",
                    class.name
                );
                assert_eq!(
                    jakarta_alias(&format!("{legacy}.class"), true),
                    Some(format!("{}.class", class.name)),
                    "Java {release} {}",
                    class.name
                );
            }
            assert!(count > 0, "no Jakarta types registered for Java {release}");
        }
    }

    fn assert_runtime_binding(class: &ClassFile) {
        assert!(class.runtime_binding);
        assert!(class.methods.iter().all(|method| match &method.code {
            Some(code) => code.bytes == [0x01, 0xbf],
            None => method.access & (ABSTRACT | NATIVE) != 0,
        }));
    }

    #[test]
    fn emits_runtime_binding_declarations_for_registered_types() {
        for release in [JavaVersion::Java8, JavaVersion::Java25] {
            let mut count = 0;
            for declaration in platform_classes(release.release()) {
                let name = declaration.name;
                let bytes = write_platform_class(declaration, release.release()).unwrap();
                let class = ClassFile::read(&bytes, release, false)
                    .unwrap_or_else(|error| panic!("{name}: {error:#}"));
                assert_eq!(class.name, name);
                assert_runtime_binding(&class);
                assert_eq!(class.version.major, 44 + release.release());
                if name == "java/lang/String" {
                    assert!(class.methods.iter().any(|method| {
                        method.name == "substring" && method.descriptor == "(I)Ljava/lang/String;"
                    }));
                    assert!(
                        class
                            .interfaces
                            .iter()
                            .any(|name| name == "java/lang/CharSequence")
                    );
                }
                if name == "java/net/http/HttpClient$Builder" {
                    assert_eq!(class.simple_name, "Builder");
                    assert!(
                        matches!(class.nesting, ClassNesting::Member { owner, access }
                        if owner == "java/net/http/HttpClient" && access & STATIC != 0)
                    );
                }
                count += 1;
            }
            assert!(count > 0);
        }
    }

    #[test]
    fn retains_constant_values_and_release_specific_field_availability() {
        for release in [
            JavaVersion::Java8,
            JavaVersion::Java17,
            JavaVersion::Java21,
            JavaVersion::Java25,
        ] {
            let read = |name| {
                let declaration = platform_classes(release.release())
                    .find(|class| class.name == name)
                    .unwrap();
                let bytes = write_platform_class(declaration, release.release()).unwrap();
                ClassFile::read(&bytes, release, false).unwrap()
            };
            let float = read("java/lang/Float");
            let min = float
                .fields
                .iter()
                .find(|field| field.name == "MIN_VALUE")
                .unwrap();
            assert!(matches!(
                float.literal(min.constant.unwrap()),
                Ok(Literal::Number(Number::Float(1)))
            ));
            assert_eq!(
                float.fields.iter().any(|field| field.name == "PRECISION"),
                release >= JavaVersion::Java21
            );

            let file = read("java/io/File");
            let separator = file
                .fields
                .iter()
                .find(|field| field.name == "separator")
                .unwrap();
            assert!(separator.constant.is_none());

            let class = read("java/lang/Class");
            assert!(class.methods.iter().any(|method| method.name == "getField"));
            for lookup in [
                "getMethod",
                "getDeclaredMethod",
                "getConstructor",
                "getDeclaredConstructor",
            ] {
                let method = class
                    .methods
                    .iter()
                    .find(|method| method.name == lookup)
                    .unwrap();
                assert_ne!(method.access & crate::java::classfile::VARARGS, 0);
                assert_eq!(method.exceptions, ["java/lang/NoSuchMethodException"]);
            }
            let field = read("java/lang/reflect/Field");
            let get_long = field
                .methods
                .iter()
                .find(|method| method.name == "getLong")
                .unwrap();
            assert_eq!(get_long.exceptions, ["java/lang/IllegalAccessException"]);

            for executable in ["java/lang/reflect/Method", "java/lang/reflect/Constructor"] {
                let class = read(executable);
                for (name, descriptor) in [
                    ("getDeclaringClass", "()Ljava/lang/Class;"),
                    ("getParameterTypes", "()[Ljava/lang/Class;"),
                ] {
                    assert!(
                        class.methods.iter().any(|method| {
                            method.name == name && method.descriptor == descriptor
                        })
                    );
                }
            }
        }
    }

    #[test]
    fn virtual_http_classes_preserve_generic_signatures() {
        use crate::java::classfile::signatures;
        use crate::wasm::{platform_class, platform_class_names};

        for (version, expected) in [
            (JavaVersion::Java11, 79),
            (JavaVersion::Java17, 80),
            (JavaVersion::Java21, 80),
            (JavaVersion::Java25, 83),
        ] {
            let release = version.release();
            let mut count = 0;
            for name in platform_class_names(release, "java.net.http") {
                if !name.starts_with("java/net/http/") {
                    continue;
                }
                let declaration = platform_class(release, "java.net.http", name).unwrap();
                let bytes = write_platform_class(declaration, release).unwrap();
                let class = ClassFile::read(&bytes, version, false).unwrap();
                assert_runtime_binding(&class);
                if let Some(signature) = class.signature {
                    assert!(signatures::class(&signature).is_some(), "{name}");
                    count += 1;
                }
                for method in class.methods {
                    if let Some(signature) = method.signature {
                        assert!(
                            signatures::method(&signature).is_some(),
                            "{name}.{}",
                            method.name
                        );
                        count += 1;
                    }
                }
            }
            assert_eq!(count, expected, "Java {release}");
        }
    }

    #[test]
    fn declares_servlet_types_with_application_scope_and_api_signatures() {
        for release in [JavaVersion::Java8, JavaVersion::Java25] {
            let read = |name| {
                let declaration = platform_classes(release.release())
                    .find(|class| class.name == name)
                    .unwrap();
                assert!(declaration.application);
                assert_eq!(declaration.module, "");
                let bytes = write_platform_class(declaration, release.release()).unwrap();
                ClassFile::read(&bytes, release, false).unwrap()
            };
            let resource = read("jakarta/annotation/Resource");
            assert_ne!(resource.access & ANNOTATION, 0);
            let ty = resource.methods.iter().find(|m| m.name == "type").unwrap();
            assert_eq!(ty.signature.as_deref(), Some("()Ljava/lang/Class<*>;"));
            assert!(matches!(resource.annotation_default(ty).unwrap(),
                Some(crate::java::classfile::AnnotationValue::Class(name)) if name == "Ljava/lang/Object;"));
            let provider = read("jakarta/inject/Provider");
            assert_eq!(provider.access & ANNOTATION, 0);
            let get = provider.methods.iter().find(|m| m.name == "get").unwrap();
            assert_eq!(get.signature.as_deref(), Some("()TT;"));
            assert!(get.code.is_none());
            let request = read("jakarta/servlet/http/HttpServletRequest");
            let parts = request
                .methods
                .iter()
                .find(|method| method.name == "getParts")
                .unwrap();
            assert_eq!(
                parts.signature.as_deref(),
                Some("()Ljava/util/Collection<Ljakarta/servlet/http/Part;>;")
            );
            assert_eq!(
                parts.exceptions,
                ["java/io/IOException", "jakarta/servlet/ServletException"]
            );
            assert!(parts.code.is_none());
            let servlet = read("jakarta/servlet/http/HttpServlet");
            let get = servlet
                .methods
                .iter()
                .find(|method| method.name == "doGet")
                .unwrap();
            assert_eq!(get.access & (PUBLIC | PROTECTED), PROTECTED);
            assert_eq!(get.code.as_ref().unwrap().bytes, [0x01, 0xbf]);

            let annotation = read("jakarta/servlet/annotation/WebFilter");
            assert!(annotation.access & ANNOTATION != 0);
            assert_eq!(annotation.interfaces, ["java/lang/annotation/Annotation"]);
            let meta = annotation.runtime_annotations(|_| true).unwrap();
            assert!(crate::java::classfile::AnnotationMetadata::read(meta).runtime);
            let method = annotation
                .methods
                .iter()
                .find(|method| method.name == "dispatcherTypes")
                .unwrap();
            let value = annotation.annotation_default(method).unwrap();
            assert!(
                matches!(value, Some(crate::java::classfile::AnnotationValue::Array(values))
                if matches!(values.as_slice(), [crate::java::classfile::AnnotationValue::Enum { name, descriptor }]
                    if name == "REQUEST" && descriptor == "Ljakarta/servlet/DispatcherType;"))
            );
        }
    }
}
