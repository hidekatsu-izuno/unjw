//! Ahead-of-time compilation from verified JVM bytecode.

// Keep reflective declarations and bytecode linkage on the same runtime method table.
macro_rules! runtime_methods {
    (
        $class:ident, $name:ident, $descriptor:ident => $operation:ty;
        $(($classes:pat, $($names:literal)|+, $($descriptors:tt)|+ $(,)?) => $body:expr),* $(,)?
    ) => {
        runtime_methods! {
            [fn] $class, $name, $descriptor => $operation;
            $(($classes, $($names)|+, $($descriptors)|+) => $body,)*
        }
    };
    (
        [$visibility:vis fn] $class:ident, $name:ident, $descriptor:ident => $operation:ty;
        $(($classes:pat, $($names:literal)|+, $($descriptors:tt)|+ $(,)?) => $body:expr),* $(,)?
    ) => {
        $visibility fn operation($class: Class, $name: &str, $descriptor: &str) -> Option<$operation> {
            Some(match ($class, $name, $descriptor) {
                $(($classes, $($names)|+, $($descriptors)|+) => $body,)*
                _ => return None,
            })
        }

        pub(super) fn operation_signatures(class: Class) -> impl ::core::iter::Iterator<Item = (&'static str, &'static str)> {
            let entries: &[(bool, &[&str], &[&str])] = &[
                $((matches!(class, $classes), &[$($names),+], &[$($descriptors),+]),)*
            ];
            let mut signatures = Vec::new();
            for &(applies, names, descriptors) in entries {
                if applies {
                    signatures.extend(names.iter().flat_map(|&name| {
                        descriptors.iter().map(move |&descriptor| (name, descriptor))
                    }));
                }
            }
            signatures.into_iter()
        }
    };
}

mod annotation;
mod native;
#[cfg(feature = "native-access")]
mod native_access;
pub use native::select_native_classes;
mod arrays;
mod base64;
mod unsupported;
mod prefs;
mod beans;
mod body;
mod boxing;
mod builder;
mod calendar;
mod chrono;
mod class_file;
pub(super) use class_file::decoded;
mod classes;
mod collections;
pub use collections::compile_array_list_step;
mod command;
mod command_line;
mod compiler;
mod concat;
mod concurrent;
mod constant_dynamic;
mod crypto;
mod data;
mod date;
pub(super) mod declarations;
mod decode;
mod desktop;
pub(super) mod jgss;
pub(super) mod catalog;
pub(super) mod datatype;
pub(super) mod xpath;
mod xml_constants;
pub(super) mod auth;
pub(super) mod login;
pub(super) mod sasl;
pub(super) mod kerberos;
pub(super) mod legacycert;
pub(super) mod rowmeta;
pub(super) mod rowbase;
pub(super) mod rowserial;
pub(super) mod rowset;
pub(super) mod script;
pub(super) mod renderable;
pub(super) mod beancontext;
pub(super) mod opcodes;
pub(super) mod instruction;
pub(super) mod memberentry;
pub(super) mod imagespi;
mod rest;
pub(super) use rest::client_only_provider;
pub(super) mod rest_application;
pub(super) mod imagemeta;
pub(super) mod imagestream;
pub(super) mod accessibility;
pub(super) mod cdievent;
pub(super) mod websocket;
pub(super) mod websocket_server;
pub(super) mod transaction;
pub(super) mod cdiliteral;
mod jaxb;
mod bean_validation;
pub(super) mod cdi;
pub(super) mod jndiname;
pub(super) mod jndidir;
pub(super) mod jndi;
pub(super) mod jndievent;
pub(super) mod jndildap;
pub(super) mod printservice;
pub(super) mod printdoc;
pub(super) mod printattr;
pub(super) mod awtdesktop;
pub(super) mod awtprint;
pub(super) mod soundclip;
pub(super) mod sampled;
pub(super) mod midi;
mod foreign;
mod documents;
mod enums;
mod exceptions;
mod filesystem;
mod finalization;
mod form_url;
mod formatter;
mod http;
mod function_types;
mod identity;
mod compact_strings;
mod instant;
mod joiner;
mod lambda;
mod language;
mod legacy_time_zone;
pub(super) mod link;
mod local_date;
mod local_date_time;
mod local_time;
mod logging;
mod lower;
pub use lower::lifetime;
mod monitor;
mod naming;
mod nio;
mod period;
mod platform;
mod print_stream;
mod process;
mod proxy;
mod record;
mod references;
mod reflection;
mod resource;
mod sam;
mod security_domain;
mod services;
mod servlet;
mod signature_resolution;
mod sql;
mod stack_trace;
mod standard;
mod standard_io;
mod streams;
mod switch;
mod system_properties;
mod temporal;
mod text;
mod threads;
mod writers;
mod zip_reader;
mod zoned_date_time;

use anyhow::{Context, Result, bail, ensure};
use wasm_encoder::{Instruction as W, RefType, ValType};

use crate::java::classfile::Number;

use body::Body;
pub(super) use lower::{verification_errors, verify_class};
pub(in crate::wasm::bytecode) type Code = Vec<W<'static>>;
pub(in crate::wasm::bytecode) const NIL: W<'static> = W::RefNull(link::NULL_REF);

pub use link::{
    compile_binary_archive, compile_binary_archive_with_namespace, compile_binary_browser, compile_binary_display, compile_binary_command,
    compile_binary_command_with_namespace, compile_binary_entry, compile_binary_servlet,
    compile_binary_web_archive,
};

pub(super) fn runtime_parent(name: &str) -> Option<&'static str> {
    exceptions::Builtin::by_name(name)?
        .parent()
        .map(|parent| parent.name())
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Value {
    Int,
    Long,
    Float,
    Double,
    Ref(u32),
    Null,
    ReturnAddress(usize),
    Uninitialized {
        class: u32,
        allocation: Option<usize>,
    },
}

impl Value {
    fn from_descriptor(byte: u8) -> Result<Self> {
        Ok(match byte {
            b'Z' | b'B' | b'C' | b'S' | b'I' => Self::Int,
            b'J' => Self::Long,
            b'F' => Self::Float,
            b'D' => Self::Double,
            _ => bail!("unsupported primitive descriptor {byte:#x}"),
        })
    }

    fn literal(number: Number) -> (Self, W<'static>) {
        match number {
            Number::Int(value) => (Self::Int, W::I32Const(value)),
            Number::Long(value) => (Self::Long, W::I64Const(value)),
            Number::Float(value) => (Self::Float, W::F32Const(f32::from_bits(value).into())),
            Number::Double(value) => (Self::Double, W::F64Const(f64::from_bits(value).into())),
        }
    }

    fn wasm(self) -> ValType {
        match self {
            Self::Int | Self::ReturnAddress(_) => ValType::I32,
            Self::Long => ValType::I64,
            Self::Float => ValType::F32,
            Self::Double => ValType::F64,
            Self::Ref(_) | Self::Null | Self::Uninitialized { .. } => ValType::Ref(RefType::EQREF),
        }
    }

    fn is_reference(self) -> bool {
        matches!(self, Self::Ref(_) | Self::Null | Self::Uninitialized { .. })
    }

    fn slots(self) -> usize {
        if matches!(self, Self::Long | Self::Double) {
            2
        } else {
            1
        }
    }
}

#[derive(Clone)]
struct Signature {
    params: Vec<Value>,
    result: Option<Value>,
}

impl Signature {
    fn parse(descriptor: &str, mut class: impl FnMut(&str) -> Result<u32>) -> Result<Self> {
        let layout = descriptor
            .strip_prefix('(')
            .and_then(|descriptor| descriptor.split_once(')'));
        let (mut parameters, result) = layout.context("invalid JVM method descriptor")?;
        let mut params = Vec::new();
        while !parameters.is_empty() {
            params.push(read_value(&mut parameters, &mut class)?);
        }
        let result = if result == "V" {
            None
        } else {
            Some(field_type(result, class)?)
        };
        ensure!(
            params.iter().map(|param| param.slots()).sum::<usize>() <= 255,
            "too many JVM method parameter slots"
        );
        Ok(Self { params, result })
    }
}

pub fn descriptor_type_name(descriptor: &str) -> String {
    let component = descriptor.trim_start_matches('[');
    let dimensions = descriptor.len() - component.len();
    let name = if let Some(class) = component
        .strip_prefix('L')
        .and_then(|name| name.strip_suffix(';'))
    {
        class.replace('/', ".")
    } else {
        boxing::Primitive::of(component.as_bytes()[0])
            .unwrap()
            .name()
            .into()
    };
    name + &"[]".repeat(dimensions)
}

fn field_type(descriptor: &str, mut class: impl FnMut(&str) -> Result<u32>) -> Result<Value> {
    let mut remaining = descriptor;
    let value = read_value(&mut remaining, &mut class)?;
    ensure!(
        remaining.is_empty(),
        "trailing JVM descriptor data in {descriptor}"
    );
    Ok(value)
}

fn read_value(descriptor: &mut &str, class: &mut impl FnMut(&str) -> Result<u32>) -> Result<Value> {
    let original = *descriptor;
    let component = original.trim_start_matches('[');
    let rank = original.len() - component.len();
    ensure!(rank <= 255, "array descriptor exceeds 255 dimensions");
    if let Some(reference) = component.strip_prefix('L') {
        let (name, rest) = reference
            .split_once(';')
            .context("unterminated reference descriptor")?;
        ensure!(!name.is_empty(), "empty reference descriptor");
        *descriptor = rest;
        let name = if rank == 0 {
            name
        } else {
            &original[..original.len() - rest.len()]
        };
        return Ok(Value::Ref(class(name)?));
    }
    let byte = *component
        .as_bytes()
        .first()
        .context("missing JVM value descriptor")?;
    let ty = Value::from_descriptor(byte)?;
    *descriptor = &component[1..];
    if rank == 0 {
        Ok(ty)
    } else {
        Ok(Value::Ref(class(&original[..=rank])?))
    }
}

#[cfg(test)]
mod test_archive;
#[cfg(test)]
mod measure_aot;

#[cfg(test)]
mod tests {
    use super::test_archive::*;
    use std::io::Cursor;

    use super::*;
    use crate::java::JavaVersion;

    #[test]
    fn discovers_legacy_servlet_annotations_in_binary_web_libraries() {
        use crate::{java::binary_archive::BinaryArchive, wasm::archive_runtime as abi};

        let mut class = class_with_constants(&[
            b"\x01\0\x05Probe",
            b"\x07\0\x01",
            b"\x01\0\x1ejavax/servlet/http/HttpServlet",
            b"\x07\0\x03",
            b"\x01\0\x06<init>",
            b"\x01\0\x03()V",
            b"\x0c\0\x05\0\x06",
            b"\x0a\0\x04\0\x07",
            b"\x01\0\x04Code",
            b"\x01\0\x19RuntimeVisibleAnnotations",
            b"\x01\0\x25Ljavax/servlet/annotation/WebServlet;",
            b"\x01\0\x05value",
            b"\x01\0\x0a/annotated",
        ]);
        words(
            &mut class,
            &[0x21, 2, 4, 0, 0, 1, 1, 5, 6, 1, 9, 0, 17, 1, 1, 0, 5],
        );
        class.extend([0x2a, 0xb7, 0, 8, 0xb1]); // super()
        words(&mut class, &[0, 0, 1, 10, 0, 14, 1, 11, 1, 12]);
        class.extend([b'[', 0, 1, b's', 0, 13]);
        let library = class_archive([("Probe.class", class.as_slice())]).into_inner();

        for (descriptor, path) in [
            (r#"<web-app/>"#, "/annotated"),
            (r#"<web-app metadata-complete="true"/>"#, "/"),
        ] {
            let war = class_archive([
                ("WEB-INF/lib/probe.jar", library.as_slice()),
                ("WEB-INF/web.xml", descriptor.as_bytes()),
            ]);
            let target = JavaVersion::Java8;
            let archive = BinaryArchive::open(war, target, true).unwrap();
            let wasm = compile_binary_servlet(archive, target, false, "Probe", true).unwrap();
            let mappings = wasmparser::Parser::new(0)
                .parse_all(&wasm)
                .find_map(|payload| match payload.unwrap() {
                    wasmparser::Payload::CustomSection(section)
                        if section.name() == abi::SERVLET_SECTION =>
                    {
                        Some(abi::ServletMappings::decode(section.data()).unwrap())
                    }
                    _ => None,
                })
                .unwrap();
            assert_eq!(mappings.routes, [(0, path.into())]);
        }
    }

    #[test]
    fn war_class_resources_are_generated_from_declarations() {
        use crate::{
            java::binary_archive::BinaryArchive,
            wasm::archive_runtime::{resources, web},
        };
        let target = JavaVersion::Java21;
        let class = branch_class(1);
        let stub = crate::java::bound_declaration_stub(&class).unwrap();
        let library = class_archive([
            ("Probe.class", class.as_slice()),
            ("META-INF/resources/assets/Probe.class", class.as_slice()),
        ])
        .into_inner();
        let war = class_archive([
            ("WEB-INF/classes/Probe.class", &class[..]),
            ("WEB-INF/lib/example.jar", &library[..]),
            ("public.txt", &b"hello"[..]),
        ]);
        let archive = BinaryArchive::open(war, target, true).unwrap();
        let wasm = compile_binary_web_archive(archive, target, false, None, true).unwrap();
        let mut store = resources::Store::default();
        let mut metadata = None;
        for payload in wasmparser::Parser::new(0).parse_all(&wasm) {
            if let wasmparser::Payload::CustomSection(section) = payload.unwrap() {
                match section.name() {
                    resources::SECTION => store.register(section.data()).unwrap(),
                    web::SECTION => metadata = Some(section.data()),
                    "unjw.archive-classes" | "unjw-class-bindings" => {
                        panic!("raw class archive")
                    }
                    _ => {}
                }
            }
        }
        for raw in [&class, &stub, &library] {
            assert!(!wasm.windows(raw.len()).any(|w| w == raw));
        }
        let files = web::Resources::decode_index(metadata.unwrap(), &wasm)
            .unwrap()
            .files;
        let read = |name: &str, store: &mut resources::Store| {
            let file = &files[name];
            assert!(file.bytes.is_empty());
            file.range(store, 0..file.len()).unwrap()
        };
        assert_eq!(read("/WEB-INF/classes/Probe.class", &mut store), stub);
        assert_eq!(read("/assets/Probe.class", &mut store), stub);
        assert!(!files["/assets/Probe.class"].static_file);
        assert_eq!(&read("/public.txt", &mut store)[..], b"hello");
        let bytes = read("/WEB-INF/lib/example.jar", &mut store);
        let mut nested = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
        let mut member = Vec::new();
        std::io::Read::read_to_end(&mut nested.by_name("Probe.class").unwrap(), &mut member)
            .unwrap();
        assert_eq!(member, stub);
    }

    #[test]
    fn embeds_binary_war_resources_in_document_root_order() {
        use crate::{java::binary_archive::BinaryArchive, wasm::archive_runtime::web};

        let library = class_archive([
            ("META-INF/resources/dir/asset.dat", &b"shadowed"[..]),
            ("META-INF/resources/dir/nested.txt", &b"nested"[..]),
            ("META-INF/resources/template.jsp", &b"JSP source"[..]),
        ])
        .into_inner();
        let descriptor = b"<web-app>
            <mime-mapping><extension>dat</extension><mime-type>application/test</mime-type></mime-mapping>
            <jsp-config><jsp-property-group><url-pattern>*.view</url-pattern></jsp-property-group></jsp-config>
        </web-app>";
        let archive = class_archive([
            ("WEB-INF/lib/assets.jar", library.as_slice()),
            ("WEB-INF/web.xml", &descriptor[..]),
            ("dir/asset.dat", &[0, 255, 128][..]),
            ("dir/template.view", &b"configured JSP source"[..]),
        ]);
        let target = JavaVersion::Java21;
        let archive = BinaryArchive::open(archive, target, true).unwrap();
        let wasm = compile_binary_web_archive(archive, target, false, None, true).unwrap();
        let data = wasmparser::Parser::new(0)
            .parse_all(&wasm)
            .find_map(|payload| match payload.unwrap() {
                wasmparser::Payload::CustomSection(section) if section.name() == web::SECTION => {
                    Some(section.data())
                }
                _ => None,
            })
            .unwrap();
        let resources = web::Resources::decode(data, &wasm).unwrap();
        assert_eq!(resources.files["/dir/asset.dat"].bytes, [0, 255, 128]);
        assert_eq!(
            resources.files["/dir/asset.dat"].content_type,
            "application/test"
        );
        assert_eq!(resources.files["/dir/nested.txt"].bytes, b"nested");
        assert!(resources.directories.contains("/dir"));
        assert_eq!(resources.files["/template.jsp"].bytes, b"JSP source");
        assert!(resources.static_file("/template.jsp").is_none());
        assert!(resources.static_file("/dir/template.view").is_none());
        assert!(web::Resources::decode(&data[..data.len() - 1], &wasm).is_err());
    }

    #[test]
    fn passes_a_lambda_capture_to_a_private_body_through_invokeinterface() {
        let mut class = class_with_constants(&[
            b"\x01\0\x07Capture",
            b"\x07\0\x01",
            b"\x01\0\x10java/lang/Object",
            b"\x07\0\x03",
            b"\x01\0\x03run",
            b"\x01\0\x04(I)I",
            b"\x01\0\x04Code",
            b"\x01\0\x03add",
            b"\x01\0\x05(II)I",
            b"\x0c\0\x08\0\x09",
            b"\x0a\0\x02\0\x0a",
            b"\x0f\x06\0\x0b",
            b"\x10\0\x06",
            b"\x01\0\x23java/util/function/IntUnaryOperator",
            b"\x07\0\x0e",
            b"\x01\0\x0aapplyAsInt",
            b"\x0c\0\x10\0\x06",
            b"\x0b\0\x0f\0\x11",
            b"\x01\0\x28(I)Ljava/util/function/IntUnaryOperator;",
            b"\x0c\0\x10\0\x13",
            b"\x12\0\0\0\x14",
            b"\x01\0\x10BootstrapMethods",
            b"\x01\0\x22java/lang/invoke/LambdaMetafactory",
            b"\x07\0\x17",
            b"\x01\0\x0bmetafactory",
            b"\x01\0\xcc(Ljava/lang/invoke/MethodHandles$Lookup;Ljava/lang/String;Ljava/lang/invoke/MethodType;Ljava/lang/invoke/MethodType;Ljava/lang/invoke/MethodHandle;Ljava/lang/invoke/MethodType;)Ljava/lang/invoke/CallSite;",
            b"\x0c\0\x19\0\x1a",
            b"\x0a\0\x18\0\x1b",
            b"\x0f\x06\0\x1c",
        ]);
        let run = [0x1a, 0xba, 0, 21, 0, 0, 0x05, 0xb9, 0, 18, 2, 0, 0xac];
        let add = [0x1a, 0x1b, 0x60, 0xac];
        words(&mut class, &[0x21, 2, 4, 0, 0, 2]);
        for (access, name, descriptor, locals, code) in [
            (0x09, 5, 6, 1, run.as_slice()),
            (0x0a, 8, 9, 2, add.as_slice()),
        ] {
            words(
                &mut class,
                &[
                    access,
                    name,
                    descriptor,
                    1,
                    7,
                    0,
                    12 + code.len() as u16,
                    2,
                    locals,
                    0,
                    code.len() as u16,
                ],
            );
            class.extend_from_slice(code);
            words(&mut class, &[0, 0]);
        }
        words(&mut class, &[1, 22, 0, 12, 1, 29, 3, 13, 12, 13]);

        let wasm = compile_binary_archive(
            jar("Capture.class", &class),
            JavaVersion::Java8,
            false,
            "Capture.run(I)I",
        )
        .unwrap();
        let engine = wasmtime::Engine::default();
        let module = wasmtime::Module::new(&engine, wasm).unwrap();
        let mut store = wasmtime::Store::new(&engine, ());
        let instance = isolated_test_linker(&module)
            .instantiate(&mut store, &module)
            .unwrap();
        let run = instance
            .get_typed_func::<i32, i32>(&mut store, "Capture.run")
            .unwrap();
        assert_eq!(run.call(&mut store, 40).unwrap(), 42);
        assert_eq!(run.call(&mut store, -5).unwrap(), -3);
    }

    // Compile an independent caller against the malformed class's declarations.
    // Verification is deferred until Java first invokes the invalid method.
    fn assert_verify_error(input: Cursor<Vec<u8>>, invocation: &str, detail: &str) {
        use crate::java::{
            binary_archive::BinaryArchive,
            compiler::{
                classpath::{ClassPath, Location},
                emit::{SourceFile, compile},
            },
        };
        use std::io::Write;

        let target = JavaVersion::Java8;
        let mut path = ClassPath::with_platform(target);
        let archive = BinaryArchive::open(input.clone(), target, false).unwrap();
        path.add_archive(archive, Location::ClassPath, target, false)
            .unwrap();
        let source: Vec<_> = format!(
            r#"
            public class VerifyProbe {{
                public static boolean run() {{
                    try {{
                        {invocation};
                        return false;
                    }} catch (VerifyError expected) {{
                        return expected.getMessage().contains("{detail}");
                    }}
                }}
            }}
        "#
        )
        .encode_utf16()
        .collect();
        let classes = compile(
            &[SourceFile {
                file_name: "VerifyProbe.java",
                text: &source,
            }],
            target,
            &path,
        )
        .unwrap();
        let mut archive = zip::ZipWriter::new_append(input).unwrap();
        archive
            .start_file(
                "VerifyProbe.class",
                zip::write::SimpleFileOptions::default(),
            )
            .unwrap();
        archive.write_all(&classes[0].bytes).unwrap();
        let bytes = compile_binary_archive(
            archive.finish().unwrap(),
            target,
            false,
            "VerifyProbe.run()Z",
        )
        .unwrap();
        let engine = wasmtime::Engine::default();
        let module = wasmtime::Module::new(&engine, bytes).unwrap();
        let mut store = wasmtime::Store::new(&engine, ());
        let instance = isolated_test_linker(&module)
            .instantiate(&mut store, &module)
            .unwrap();
        let run = instance
            .get_typed_func::<(), i32>(&mut store, "VerifyProbe.run")
            .unwrap();
        assert_eq!(
            run.call(&mut store, ()).unwrap(),
            1,
            "{invocation}: {detail}"
        );
    }

    #[test]
    fn compiles_primitive_branch_and_rejects_inconsistent_stack_maps() {
        let archive = |merged_type| jar("Probe.class", &branch_class(merged_type));
        let bytes =
            compile_binary_archive(archive(1), JavaVersion::Java8, false, "Probe.run(I)I").unwrap();
        let engine = wasmtime::Engine::default();
        let module = wasmtime::Module::new(&engine, bytes).unwrap();
        let mut store = wasmtime::Store::new(&engine, ());
        let instance = isolated_test_linker(&module)
            .instantiate(&mut store, &module)
            .unwrap();
        let run = instance
            .get_typed_func::<i32, i32>(&mut store, "Probe.run")
            .unwrap();
        assert_eq!(run.call(&mut store, 42).unwrap(), 1);
        assert_eq!(run.call(&mut store, -1).unwrap(), 2);

        assert_verify_error(
            archive(2),
            "Probe.run(42)",
            "inconsistent operand stack at control-flow merge",
        );
    }

    #[test]
    fn requires_main_class_for_jar_compilation_even_with_an_explicit_entry() {
        use crate::java::binary_archive::BinaryArchive;

        let target = JavaVersion::Java8;
        let class = branch_class(1);
        for path in ["Probe.class", "BOOT-INF/classes/Probe.class"] {
            let input = class_archive([(path, class.as_slice())]);
            let open = || BinaryArchive::open(input.clone(), target, false).unwrap();
            for result in [
                compile_binary_archive(input.clone(), target, false, "Probe.run(I)I"),
                compile_binary_command(open(), target, false),
                compile_binary_servlet(open(), target, false, "Probe", true),
            ] {
                let error = result.unwrap_err();
                assert!(
                    error.to_string().contains("Main-Class"),
                    "{path}: {error:#}"
                );
            }
        }
    }

    #[test]
    fn compiles_classfiles_even_when_a_jar_also_contains_java_sources() {
        use crate::java::binary_archive::BinaryArchive;

        let target = JavaVersion::Java8;
        let class = branch_class(1);
        let source = b"public class Probe { public static int run(int n) { return 9; } }";
        let mixed = executable_jar(
            "Probe",
            [
                ("Probe.java", source.as_slice()),
                ("Probe.class", class.as_slice()),
            ],
        );
        let wasm = compile_binary_archive(mixed, target, false, "Probe.run(I)I").unwrap();
        let engine = wasmtime::Engine::default();
        let module = wasmtime::Module::new(&engine, wasm).unwrap();
        let mut store = wasmtime::Store::new(&engine, ());
        let instance = isolated_test_linker(&module)
            .instantiate(&mut store, &module)
            .unwrap();
        let run = instance
            .get_typed_func::<i32, i32>(&mut store, "Probe.run")
            .unwrap();
        assert_eq!(run.call(&mut store, 42).unwrap(), 1);

        let source_only = jar("Probe.java", source);
        let error =
            compile_binary_archive(source_only, target, false, "Probe.run(I)I").unwrap_err();
        assert_eq!(
            error.to_string(),
            "archive contains no compiled Java classes"
        );

        let source_only = jar("Probe.java", source);
        let archive = BinaryArchive::open(source_only, target, false).unwrap();
        let error = compile_binary_command(archive, target, false).unwrap_err();
        assert_eq!(
            error.to_string(),
            "archive contains no compiled Java classes"
        );

        let source_only = class_archive([("WEB-INF/classes/Probe.java", source.as_slice())]);
        let archive = BinaryArchive::open(source_only, target, true).unwrap();
        let error = compile_binary_web_archive(archive, target, false, None, true).unwrap_err();
        assert_eq!(
            error.to_string(),
            "archive contains no compiled Java classes"
        );
    }

    #[test]
    fn missing_method_throws_at_the_call_site_and_can_be_caught() {
        let mut class = class_with_constants(&[
            b"\x01\0\x05Probe",
            b"\x07\0\x01",
            b"\x01\0\x10java/lang/Object",
            b"\x07\0\x03",
            b"\x01\0\x03run",
            b"\x01\0\x04(I)I",
            b"\x01\0\x04Code",
            b"\x01\0\x06absent",
            b"\x01\0\x03()I",
            b"\x0c\0\x08\0\x09",
            b"\x0a\0\x02\0\x0a",
            b"\x01\0\x1bjava/lang/NoSuchMethodError",
            b"\x07\0\x0c",
            b"\x01\0\x0dStackMapTable",
        ]);
        let code = [
            0x1a, 0x9a, 0, 6, // if (argument != 0) jump to call
            0x10, 13, 0xac, // return 13
            0xb8, 0, 11, 0xac, // return Probe.absent()
            0x57, 0x10, 42, 0xac, // catch NoSuchMethodError and return 42
        ];
        let stack_map = [0, 2, 7, 67, 7, 0, 13]; // call target and catch handler
        words(&mut class, &[0x21, 2, 4, 0, 0, 1, 0x09, 5, 6, 1, 7]);
        let length = 12 + code.len() + 8 + 6 + stack_map.len();
        words(&mut class, &[0, length as u16, 1, 1, 0, code.len() as u16]);
        class.extend(code);
        words(
            &mut class,
            &[1, 7, 10, 11, 13, 1, 14, 0, stack_map.len() as u16],
        );
        class.extend(stack_map);
        words(&mut class, &[0]);

        let wasm = compile_binary_archive(
            jar("Probe.class", &class),
            JavaVersion::Java8,
            false,
            "Probe.run(I)I",
        )
        .unwrap();
        let engine = wasmtime::Engine::default();
        let module = wasmtime::Module::new(&engine, wasm).unwrap();
        let mut store = wasmtime::Store::new(&engine, ());
        let instance = isolated_test_linker(&module)
            .instantiate(&mut store, &module)
            .unwrap();
        let run = instance
            .get_typed_func::<i32, i32>(&mut store, "Probe.run")
            .unwrap();
        assert_eq!(run.call(&mut store, 0).unwrap(), 13);
        assert_eq!(run.call(&mut store, 1).unwrap(), 42);
    }

    #[test]
    fn binds_virtual_class_declarations_to_their_linked_implementation() {
        let implementation = branch_class(1);
        let declaration = crate::java::classfile::declaration_stub(&implementation).unwrap();
        let version = JavaVersion::Java8;
        let metadata =
            crate::java::classfile::ClassFile::read(&declaration, version, false).unwrap();
        assert!(metadata.runtime_binding);
        assert_eq!(metadata.methods[0].name, "run");
        assert_eq!(metadata.methods[0].descriptor, "(I)I");
        assert_eq!(
            metadata.methods[0].code.as_ref().unwrap().bytes,
            [0x01, 0xbf]
        );

        let backing = class_archive([("Probe.class", implementation.as_slice())]).into_inner();
        let deployment = class_archive([
            ("WEB-INF/classes/Probe.class", declaration.as_slice()),
            ("WEB-INF/lib/implementation.jar", backing.as_slice()),
        ]);
        let wasm = compile_binary_archive(deployment, version, false, "Probe.run(I)I").unwrap();
        let engine = wasmtime::Engine::default();
        let module = wasmtime::Module::new(&engine, wasm).unwrap();
        let mut store = wasmtime::Store::new(&engine, ());
        let instance = isolated_test_linker(&module)
            .instantiate(&mut store, &module)
            .unwrap();
        let run = instance
            .get_typed_func::<i32, i32>(&mut store, "Probe.run")
            .unwrap();
        assert_eq!(run.call(&mut store, 42).unwrap(), 1);
        assert_eq!(run.call(&mut store, -1).unwrap(), 2);

        let error = compile_binary_archive(
            jar("Probe.class", &declaration),
            version,
            false,
            "Probe.run(I)I",
        )
        .unwrap_err();
        assert!(format!("{error:#}").contains("requires its linked unjw implementation"));
    }

    fn isolated_test_linker(module: &wasmtime::Module) -> wasmtime::Linker<()> {
        // No host calls are expected on these paths. Trap any that run.
        let mut linker = wasmtime::Linker::new(module.engine());
        linker.define_unknown_imports_as_traps(module).unwrap();
        linker
    }

    #[test]
    fn initializes_static_fields_once_per_instance() {
        let bytes = compile_binary_archive(
            jar("State.class", &state_class()),
            JavaVersion::Java8,
            false,
            "State.increment()I",
        )
        .unwrap();
        let engine = wasmtime::Engine::default();
        let module = wasmtime::Module::new(&engine, bytes).unwrap();
        let mut store = wasmtime::Store::new(&engine, ());
        for _ in 0..2 {
            let instance = isolated_test_linker(&module)
                .instantiate(&mut store, &module)
                .unwrap();
            let increment = instance
                .get_typed_func::<(), i32>(&mut store, "State.increment")
                .unwrap();
            assert_eq!(increment.call(&mut store, ()).unwrap(), 41);
            assert_eq!(increment.call(&mut store, ()).unwrap(), 42);
        }
    }

    #[test]
    fn constructs_gc_objects_and_rejects_calls_before_initialization() {
        let archive = |initialize| jar("Box.class", &box_class(initialize));
        let bytes =
            compile_binary_archive(archive(true), JavaVersion::Java8, false, "Box.exercise(I)I")
                .unwrap();
        let engine = wasmtime::Engine::default();
        let module = wasmtime::Module::new(&engine, bytes).unwrap();
        let mut store = wasmtime::Store::new(&engine, ());
        let instance = isolated_test_linker(&module)
            .instantiate(&mut store, &module)
            .unwrap();
        let exercise = instance
            .get_typed_func::<i32, i32>(&mut store, "Box.exercise")
            .unwrap();
        assert_eq!(exercise.call(&mut store, 41).unwrap(), 42);
        assert_verify_error(archive(false), "Box.exercise(41)", "Uninitialized");
    }

    #[test]
    fn catches_checked_integer_division_with_its_message_and_validates_handler_type() {
        let archive = |class| jar("Divide.class", &division_class(class));
        let bytes =
            compile_binary_archive(archive(10), JavaVersion::Java8, false, "Divide.run(I)I")
                .unwrap();
        let engine = wasmtime::Engine::default();
        let module = wasmtime::Module::new(&engine, bytes).unwrap();
        let mut store = wasmtime::Store::new(&engine, ());
        let instance = isolated_test_linker(&module)
            .instantiate(&mut store, &module)
            .unwrap();
        let run = instance
            .get_typed_func::<i32, i32>(&mut store, "Divide.run")
            .unwrap();
        assert_eq!(run.call(&mut store, 2).unwrap(), 42);
        assert_eq!(run.call(&mut store, 0).unwrap(), 1);
        assert_verify_error(
            archive(4),
            "Divide.run(2)",
            "java/lang/Object is not a subclass of java.lang.Throwable",
        );
    }

    #[test]
    fn copies_overlapping_primitive_array_ranges() {
        let bytes = compile_binary_archive(
            jar("Copy.class", &copy_class()),
            JavaVersion::Java8,
            false,
            "Copy.run(I)I",
        )
        .unwrap();
        let engine = wasmtime::Engine::default();
        let module = wasmtime::Module::new(&engine, bytes).unwrap();
        let mut store = wasmtime::Store::new(&engine, ());
        let instance = isolated_test_linker(&module)
            .instantiate(&mut store, &module)
            .unwrap();
        let run = instance
            .get_typed_func::<i32, i32>(&mut store, "Copy.run")
            .unwrap();
        assert_eq!(run.call(&mut store, 41).unwrap(), 41);
        assert_eq!(run.call(&mut store, -1).unwrap(), -1);
    }

    fn copy_class() -> Vec<u8> {
        let mut bytes = vec![0xca, 0xfe, 0xba, 0xbe, 0, 0, 0, 52, 0, 14];
        for constant in [
            &b"\x01\0\x04Copy"[..],
            b"\x07\0\x01",
            b"\x01\0\x10java/lang/Object",
            b"\x07\0\x03",
            b"\x01\0\x03run",
            b"\x01\0\x04(I)I",
            b"\x01\0\x04Code",
            b"\x01\0\x10java/lang/System",
            b"\x07\0\x08",
            b"\x01\0\x09arraycopy",
            b"\x01\0\x2a(Ljava/lang/Object;ILjava/lang/Object;II)V",
            b"\x0c\0\x0a\0\x0b",
            b"\x0a\0\x09\0\x0c",
        ] {
            bytes.extend_from_slice(constant);
        }
        let code = [
            0x06, 0xbc, 10, 0x4c, // int[] a = new int[3];
            0x2b, 0x04, 0x1a, 0x4f, // a[1] = argument;
            0x2b, 0x03, 0x2b, 0x04, 0x05, 0xb8, 0, 13, // System.arraycopy(a, 0, a, 1, 2);
            0x2b, 0x05, 0x2e, 0xac, // return a[2];
        ];
        for word in [
            0x21_u16,
            2,
            4,
            0,
            0,
            1, // Class with one method.
            0x09,
            5,
            6,
            1,
            7,
            0,
            12 + code.len() as u16, // Method and Code attribute.
            5,
            2,
            0,
            code.len() as u16, // max_stack, max_locals, code_length.
        ] {
            bytes.extend_from_slice(&word.to_be_bytes());
        }
        bytes.extend_from_slice(&code);
        bytes.extend([0; 6]);
        bytes
    }

    #[test]
    fn invokes_interface_defaults_and_checks_the_runtime_receiver() {
        let archive = |count| {
            let caller = interface_caller(count);
            let interface = default_interface();
            let implementation = interface_implementation();
            executable_jar(
                "Caller",
                [
                    ("Caller.class", caller.as_slice()),
                    ("Default.class", interface.as_slice()),
                    ("Impl.class", implementation.as_slice()),
                ],
            )
        };
        let bytes = compile_binary_archive(archive(1), JavaVersion::Java8, false, "Caller.run(I)I")
            .unwrap();
        let engine = wasmtime::Engine::default();
        let module = wasmtime::Module::new(&engine, bytes).unwrap();
        let mut store = wasmtime::Store::new(&engine, ());
        let instance = isolated_test_linker(&module)
            .instantiate(&mut store, &module)
            .unwrap();
        let run = instance
            .get_typed_func::<i32, i32>(&mut store, "Caller.run")
            .unwrap();
        assert_eq!(run.call(&mut store, 1).unwrap(), 42);
        assert_eq!(run.call(&mut store, 0).unwrap(), -1);
        assert_verify_error(
            archive(2),
            "Caller.run(1)",
            "invokeinterface count does not match its descriptor",
        );
    }

    fn interface_caller(count: u8) -> Vec<u8> {
        let constants: &[&[u8]] = &[
            b"\x01\0\x06Caller",
            b"\x07\0\x01",
            b"\x01\0\x10java/lang/Object",
            b"\x07\0\x03",
            b"\x01\0\x04Impl",
            b"\x07\0\x05",
            b"\x01\0\x06<init>",
            b"\x01\0\x03()V",
            b"\x0c\0\x07\0\x08",
            b"\x0a\0\x06\0\x09", // Impl.<init>
            b"\x0a\0\x04\0\x09", // Object.<init>
            b"\x01\0\x07Default",
            b"\x07\0\x0c",
            b"\x01\0\x04call",
            b"\x01\0\x03()I",
            b"\x0c\0\x0e\0\x0f",
            b"\x0b\0\x0d\0\x10", // Default.call
            b"\x01\0\x03run",
            b"\x01\0\x04(I)I",
            b"\x01\0\x04Code",
            b"\x01\0\x0dStackMapTable",
            b"\x01\0\x26java/lang/IncompatibleClassChangeError",
            b"\x07\0\x16",
        ];
        let mut bytes = class_with_constants(constants);
        let code = [
            0x1a, 0x99, 0, 13, // if (mode == 0) go to 14
            0xbb, 0, 6, 0x59, 0xb7, 0, 10, // new Impl()
            0xa7, 0, 10, // go to 21
            0xbb, 0, 4, 0x59, 0xb7, 0, 11, // new Object()
            0xb9, 0, 17, count, 0, 0xac, // Default.call()
            0x4c, 0x02, 0xac, // catch IncompatibleClassChangeError and return -1
        ];
        words(&mut bytes, &[0x21, 2, 4, 0, 0, 1, 0x09, 18, 19, 1, 20]);
        words(
            &mut bytes,
            &[0, 37 + code.len() as u16, 2, 2, 0, code.len() as u16],
        );
        bytes.extend_from_slice(&code);
        words(&mut bytes, &[1, 21, 26, 27, 23, 1, 21, 0, 11]);
        bytes.extend_from_slice(&[0, 3, 14, 70, 7, 0, 4, 69, 7, 0, 23]);
        words(&mut bytes, &[0]);
        bytes
    }

    fn default_interface() -> Vec<u8> {
        let mut bytes = class_with_constants(&[
            b"\x01\0\x07Default",
            b"\x07\0\x01",
            b"\x01\0\x10java/lang/Object",
            b"\x07\0\x03",
            b"\x01\0\x04call",
            b"\x01\0\x03()I",
            b"\x01\0\x04Code",
        ]);
        words(
            &mut bytes,
            &[0x0601, 2, 4, 0, 0, 1, 1, 5, 6, 1, 7, 0, 15, 1, 1, 0, 3],
        );
        bytes.extend_from_slice(&[0x10, 42, 0xac]);
        words(&mut bytes, &[0, 0, 0]);
        bytes
    }

    fn interface_implementation() -> Vec<u8> {
        let mut bytes = class_with_constants(&[
            b"\x01\0\x04Impl",
            b"\x07\0\x01",
            b"\x01\0\x10java/lang/Object",
            b"\x07\0\x03",
            b"\x01\0\x07Default",
            b"\x07\0\x05",
            b"\x01\0\x06<init>",
            b"\x01\0\x03()V",
            b"\x0c\0\x07\0\x08",
            b"\x0a\0\x04\0\x09",
            b"\x01\0\x04Code",
        ]);
        words(
            &mut bytes,
            &[0x21, 2, 4, 1, 6, 0, 1, 1, 7, 8, 1, 11, 0, 17, 1, 1, 0, 5],
        );
        bytes.extend_from_slice(&[0x2a, 0xb7, 0, 10, 0xb1]);
        words(&mut bytes, &[0, 0, 0]);
        bytes
    }

    fn division_class(catch_type: u16) -> Vec<u8> {
        let mut bytes = class_with_constants(&[
            b"\x01\0\x06Divide",
            b"\x07\0\x01",
            b"\x01\0\x10java/lang/Object",
            b"\x07\0\x03",
            b"\x01\0\x03run",
            b"\x01\0\x04(I)I",
            b"\x01\0\x04Code",
            b"\x01\0\x0dStackMapTable",
            b"\x01\0\x1djava/lang/ArithmeticException",
            b"\x07\0\x09",
            b"\x01\0\x0agetMessage",
            b"\x01\0\x14()Ljava/lang/String;",
            b"\x0c\0\x0b\0\x0c",
            b"\x0a\0\x0a\0\x0d",
            b"\x01\0\x10java/lang/String",
            b"\x07\0\x0f",
            b"\x01\0\x09/ by zero",
            b"\x08\0\x11",
            b"\x01\0\x06equals",
            b"\x01\0\x15(Ljava/lang/Object;)Z",
            b"\x0c\0\x13\0\x14",
            b"\x0a\0\x10\0\x15",
        ]);
        let code = [
            0x10, 84, 0x1a, 0x6c, 0xac, // return 84 / argument
            0xb6, 0, 14, 0x12, 18, 0xb6, 0, 22,
            0xac, // return caught.getMessage().equals("/ by zero")
        ];
        words(&mut bytes, &[0x21, 2, 4, 0, 0, 1, 0x09, 5, 6, 1, 7]);
        words(
            &mut bytes,
            &[0, 32 + code.len() as u16, 2, 1, 0, code.len() as u16],
        );
        bytes.extend_from_slice(&code);
        for number in [
            1_u16,
            0,
            4,
            5,
            catch_type, // One handler.
            1,
            8,
            0,
            6, // StackMapTable attribute.
            1,
            u16::from_be_bytes([69, 7]),
            10, // Frame at offset five with the caught exception.
            0,  // No class attributes.
        ] {
            bytes.extend_from_slice(&number.to_be_bytes());
        }
        bytes
    }

    fn box_class(initialize: bool) -> Vec<u8> {
        let mut bytes = vec![0xca, 0xfe, 0xba, 0xbe, 0, 0, 0, 52, 0, 23];
        for constant in [
            &b"\x01\0\x03Box"[..],
            b"\x07\0\x01",
            b"\x01\0\x10java/lang/Object",
            b"\x07\0\x03",
            b"\x01\0\x06<init>",
            b"\x01\0\x03()V",
            b"\x01\0\x04(I)V",
            b"\x01\0\x03get",
            b"\x01\0\x03()I",
            b"\x01\0\x08exercise",
            b"\x01\0\x04(I)I",
            b"\x01\0\x04Code",
            b"\x01\0\x05value",
            b"\x01\0\x01I",
            b"\x0c\0\x05\0\x06",
            b"\x0a\0\x04\0\x0f", // Object constructor.
            b"\x0c\0\x0d\0\x0e",
            b"\x09\0\x02\0\x11", // Box.value.
            b"\x0c\0\x05\0\x07",
            b"\x0a\0\x02\0\x13", // Box constructor.
            b"\x0c\0\x08\0\x09",
            b"\x0a\0\x02\0\x15", // Box.get.
        ] {
            bytes.extend_from_slice(constant);
        }
        let words = |bytes: &mut Vec<u8>, words: &[u16]| {
            for word in words {
                bytes.extend_from_slice(&word.to_be_bytes());
            }
        };
        words(&mut bytes, &[0x21, 2, 4, 0, 1, 0, 13, 14, 0, 3]);
        let mut entry = vec![0xbb, 0, 2];
        entry.extend(if initialize {
            [0x59, 0x1a, 0xb7, 0, 20]
        } else {
            [0; 5]
        });
        entry.extend([0xb6, 0, 22, 0x04, 0x60, 0xac]);
        for (flags, name, descriptor, stack, locals, code) in [
            (
                0,
                5,
                7,
                2,
                2,
                &[0x2a, 0xb7, 0, 16, 0x2a, 0x1b, 0xb5, 0, 18, 0xb1][..],
            ),
            (0, 8, 9, 1, 1, &[0x2a, 0xb4, 0, 18, 0xac]),
            (0x09, 10, 11, 3, 1, &entry),
        ] {
            words(
                &mut bytes,
                &[
                    flags,
                    name,
                    descriptor,
                    1,
                    12,
                    0,
                    12 + code.len() as u16,
                    stack,
                    locals,
                    0,
                    code.len() as u16,
                ],
            );
            bytes.extend_from_slice(code);
            words(&mut bytes, &[0, 0]);
        }
        words(&mut bytes, &[0]);
        bytes
    }

    fn state_class() -> Vec<u8> {
        let mut bytes = vec![0xca, 0xfe, 0xba, 0xbe, 0, 0, 0, 52, 0, 14];
        for constant in [
            &b"\x01\0\x05State"[..],
            b"\x07\0\x01",
            b"\x01\0\x10java/lang/Object",
            b"\x07\0\x03",
            b"\x01\0\x09increment",
            b"\x01\0\x03()I",
            b"\x01\0\x04Code",
            b"\x01\0\x08<clinit>",
            b"\x01\0\x03()V",
            b"\x01\0\x07counter",
            b"\x01\0\x01I",
            b"\x0c\0\x0a\0\x0b",
            b"\x09\0\x02\0\x0c",
        ] {
            bytes.extend_from_slice(constant);
        }
        for number in [
            0x21_u16, 2, 4, 0, 1, // Public class, no interfaces and one field.
            0x0a, 10, 11, 0, 2, // Private static counter and two methods.
        ] {
            bytes.extend_from_slice(&number.to_be_bytes());
        }
        for (flags, name, descriptor, stack, code) in [
            (0x08_u16, 8, 9, 1, &[0x10, 40, 0xb3, 0, 13, 0xb1][..]),
            (
                0x09,
                5,
                6,
                2,
                &[0xb2, 0, 13, 0x04, 0x60, 0x59, 0xb3, 0, 13, 0xac],
            ),
        ] {
            for number in [
                flags,
                name,
                descriptor,
                1,
                7,
                0,
                12 + code.len() as u16,
                stack,
                0,
                0,
                code.len() as u16,
            ] {
                bytes.extend_from_slice(&number.to_be_bytes());
            }
            bytes.extend_from_slice(code);
            bytes.extend_from_slice(&[0; 4]); // Empty handler and Code attribute tables.
        }
        bytes.extend_from_slice(&[0; 2]); // No class attributes.
        bytes
    }

    fn branch_class(merged_type: u8) -> Vec<u8> {
        let mut bytes = vec![0xca, 0xfe, 0xba, 0xbe, 0, 0, 0, 52, 0, 9];
        for constant in [
            &b"\x01\0\x05Probe"[..],
            b"\x07\0\x01",
            b"\x01\0\x10java/lang/Object",
            b"\x07\0\x03",
            b"\x01\0\x03run",
            b"\x01\0\x04(I)I",
            b"\x01\0\x04Code",
            b"\x01\0\x0dStackMapTable",
        ] {
            bytes.extend_from_slice(constant);
        }
        for number in [
            0x21_u16, 2, 4, 0, 0, 1, // Public class, no interfaces or fields, one method.
            0x09, 5, 6, 1, 7, 0, 33, // Public static method, Code attribute.
            1, 1, 0, 10, // Stack, locals and instruction length.
        ] {
            bytes.extend_from_slice(&number.to_be_bytes());
        }
        bytes.extend_from_slice(&[0x1a, 0x9e, 0, 7, 0x04, 0xa7, 0, 4, 0x05, 0xac]);
        bytes.extend_from_slice(&[
            0,
            0,
            0,
            1, // No exception handlers, one Code attribute.
            0,
            8,
            0,
            0,
            0,
            5, // StackMapTable.
            0,
            2,
            8,
            64,
            merged_type, // Frames for offsets eight and nine.
            0,
            0, // No class attributes.
        ]);
        bytes
    }
}
