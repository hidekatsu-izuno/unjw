//! Run the compiler's archive probes with the same Wasmtime imports and
//! shared class state as the CLI. Only the observed I/O is test-specific.
use super::Runtime;
use unjw::{
    java::JavaVersion,
    wasm::{
        compile_binary_archive, compile_binary_command, compile_binary_entry,
        compile_binary_servlet,
    },
};
use wasmtime::{Engine, Instance, Linker, Module, Store};

#[path = "../../wasm/bytecode/test_archive.rs"]
mod test_archive;
use test_archive::*;

struct Host<T> {
    runtime: Runtime,
    output: T,
}

fn host_linker<T: 'static>(engine: &Engine) -> Linker<Host<T>> {
    let mut linker = Linker::new(engine);
    super::link(&mut linker, |host: &mut Host<T>| &mut host.runtime, None).unwrap();
    linker.allow_shadowing(true);
    linker
}

fn start<T: 'static>(
    mut linker: Linker<Host<T>>,
    module: &Module,
    bytes: &[u8],
    output: T,
) -> (Store<Host<T>>, Instance) {
    let mut runtime = Runtime::new(&[], &[], vec![], None);
    runtime
        .prepare_command(bytes, std::path::Path::new("test.jar"), &[])
        .unwrap();
    let mut store = Store::new(module.engine(), Host { runtime, output });
    linker.allow_shadowing(false);
    super::bind_class_linkage(
        &mut store,
        |host| &mut host.runtime,
        None,
        &mut linker,
        module,
    )
    .unwrap();
    linker.define_unknown_imports_as_traps(module).unwrap();
    let instance = linker.instantiate(&mut store, module).unwrap();
    super::bind_archive_resolvers(&mut store, instance, |host| &mut host.runtime);
    (store, instance)
}

fn instantiate(module: &Module, bytes: &[u8]) -> (Store<Host<()>>, Instance) {
    start(host_linker(module.engine()), module, bytes, ())
}

#[test]
fn package_queries_use_the_spring_boot_callers_loader() {
    use unjw::java::compiler::{
        classpath::ClassPath,
        emit::{SourceFile, compile},
    };

    let target = JavaVersion::Java25;
    let source: Vec<_> = r#"
        package probe;
        import java.lang.reflect.Method;
        public class Probe {
            public static boolean run() throws Exception {
                ClassLoader own = Probe.class.getClassLoader();
                ClassLoader system = ClassLoader.getSystemClassLoader();
                if (own == system || system.getDefinedPackage("probe") != null) return false;
                if (Probe.class.getPackageName() != "probe" || Probe[][].class.getPackageName() != "probe") return false;
                if (int[][].class.getPackageName() != "java.lang" || void.class.getPackageName() != "java.lang") return false;
                Package p = Package.getPackage("probe");
                if (p == null || p != Probe.class.getPackage()) return false;
                Method find = Package.class.getDeclaredMethod("getPackage", String.class);
                if (find.invoke(null, "probe") != p || find.invoke(null, "missing.pkg") != null) return false;
                Method list = Package.class.getDeclaredMethod("getPackages");
                for (Package candidate : (Package[]) list.invoke(null)) {
                    if (candidate == p) return true;
                }
                return false;
            }
        }
    "#.encode_utf16().collect();
    let classes = compile(
        &[SourceFile {
            file_name: "Probe.java",
            text: &source,
        }],
        target,
        &ClassPath::with_platform(target),
    )
    .unwrap();
    let archive = executable_jar(
        "org.springframework.boot.loader.launch.JarLauncher",
        [
            ("BOOT-INF/classes/", b"".as_slice()),
            (
                "BOOT-INF/classes/probe/Probe.class",
                classes[0].bytes.as_slice(),
            ),
        ],
    );
    let wasm = compile_binary_archive(archive, target, false, "probe.Probe.run()Z").unwrap();
    // Open reflective calls can link continuations even in a single-threaded
    // probe. Use the CLI's feature detection for the generated module.
    let engine = super::super::engine(unjw::wasm::uses_thread_scheduler(&wasm)).unwrap();
    let module = wasmtime::Module::new(&engine, &wasm).unwrap();
    let (mut store, instance) = instantiate(&module, &wasm);
    let run = instance
        .get_typed_func::<(), i32>(&mut store, "probe.Probe.run")
        .unwrap();
    assert_eq!(run.call(&mut store, ()).unwrap(), 1);
}

#[test]
fn looks_up_packages_in_their_defining_class_loader() {
    use unjw::java::compiler::{
        classpath::ClassPath,
        emit::{SourceFile, compile},
    };

    let target = JavaVersion::Java25;
    let source: Vec<_> = r#"
        package probe;
        public class Probe extends ClassLoader {
            Probe(ClassLoader parent) { super(parent); }
            Package install(String version) {
                return definePackage("explicit", null, null, null, null, version, null, null);
            }
            public static boolean run() {
                ClassLoader app = Probe.class.getClassLoader();
                Package archivePackage = app.getDefinedPackage("probe");
                if (archivePackage == null || archivePackage != Probe.class.getPackage()) return false;
                Probe parent = new Probe(app);
                Probe child = new Probe(parent);
                Package first = parent.install("parent");
                if (child.getDefinedPackage("explicit") != null || child.getPackage("explicit") != first) return false;
                Package second = child.install("child");
                Package[] own = child.getDefinedPackages();
                if (first == second || own.length != 1 || own[0] != second) return false;
                boolean sawParent = false, sawChild = false;
                for (Package item : child.getPackages()) {
                    sawParent = sawParent || item == first;
                    sawChild = sawChild || item == second;
                }
                return sawChild && sawParent && child.getDefinedPackage("explicit") == second
                    && second.getImplementationVersion().equals("child");
            }
        }
    "#.encode_utf16().collect();
    let classes = compile(
        &[SourceFile {
            file_name: "Probe.java",
            text: &source,
        }],
        target,
        &ClassPath::with_platform(target),
    )
    .unwrap();
    let archive = jar("probe/Probe.class", &classes[0].bytes);
    let wasm = compile_binary_archive(archive, target, false, "probe.Probe.run()Z").unwrap();
    let engine = wasmtime::Engine::default();
    let module = wasmtime::Module::new(&engine, &wasm).unwrap();
    let (mut store, instance) = instantiate(&module, &wasm);
    let run = instance
        .get_typed_func::<(), i32>(&mut store, "probe.Probe.run")
        .unwrap();
    assert_eq!(run.call(&mut store, ()).unwrap(), 1);
}

#[test]
fn enforces_package_sealing_at_the_first_archive_class_use() {
    use unjw::java::compiler::{
        classpath::ClassPath,
        emit::{SourceFile, compile},
    };

    let target = JavaVersion::Java25;
    let files = [
        (
            "Probe.java",
            r#"package probe;
            import mix.Plain;
            import mix.Locked;
            public class Probe {
                public static boolean run(boolean plainFirst) {
                    if (plainFirst) {
                        Plain.touch();
                        try { Locked.touch(); } catch (SecurityException expected) {
                            Package p = Plain.class.getPackage();
                            return !p.isSealed() && p.getImplementationVersion().equals("plain");
                        }
                    } else {
                        Locked.touch();
                        try { Plain.touch(); } catch (SecurityException expected) {
                            Package p = Locked.class.getPackage();
                            return p.isSealed() && p.getImplementationVersion().equals("locked");
                        }
                    }
                    return false;
                }
            }"#,
        ),
        (
            "Plain.java",
            "package mix; public class Plain { public static void touch() {} }",
        ),
        (
            "Locked.java",
            "package mix; public class Locked { public static void touch() {} }",
        ),
    ];
    let texts: Vec<Vec<u16>> = files
        .iter()
        .map(|(_, text)| text.encode_utf16().collect())
        .collect();
    let sources: Vec<_> = files
        .iter()
        .zip(&texts)
        .map(|(&(file_name, _), text)| SourceFile { file_name, text })
        .collect();
    let classes = compile(&sources, target, &ClassPath::with_platform(target)).unwrap();
    let bytes = |name| {
        classes
            .iter()
            .find(|class| class.internal_name == name)
            .unwrap()
            .bytes
            .as_slice()
    };
    let plain = class_archive([
        (
            "META-INF/MANIFEST.MF",
            b"Manifest-Version: 1.0\nImplementation-Version: plain\n\n".as_slice(),
        ),
        ("mix/Plain.class", bytes("mix/Plain")),
    ])
    .into_inner();
    let locked = class_archive([
        (
            "META-INF/MANIFEST.MF",
            b"Manifest-Version: 1.0\nImplementation-Version: locked\nSealed: true\n\n".as_slice(),
        ),
        ("mix/Locked.class", bytes("mix/Locked")),
    ])
    .into_inner();
    let archive = executable_jar(
        "org.springframework.boot.loader.launch.JarLauncher",
        [
            ("BOOT-INF/classes/", b"".as_slice()),
            ("BOOT-INF/classes/probe/Probe.class", bytes("probe/Probe")),
            ("BOOT-INF/lib/plain.jar", plain.as_slice()),
            ("BOOT-INF/lib/locked.jar", locked.as_slice()),
        ],
    );
    let wasm = compile_binary_archive(archive, target, false, "probe.Probe.run(Z)Z").unwrap();
    let engine = wasmtime::Engine::default();
    let module = wasmtime::Module::new(&engine, &wasm).unwrap();
    for plain_first in [0, 1] {
        let (mut store, instance) = instantiate(&module, &wasm);
        let run = instance
            .get_typed_func::<i32, i32>(&mut store, "probe.Probe.run")
            .unwrap();
        assert_eq!(run.call(&mut store, plain_first).unwrap(), 1);
    }
}

#[test]
fn reflects_annotations_from_package_and_module_descriptors() {
    use unjw::java::{
        binary_archive::BinaryArchive,
        compiler::{
            classpath::ClassPath,
            emit::{SourceFile, compile},
        },
    };

    let target = JavaVersion::Java25;
    let sources = [
        (
            "Tag.java",
            "package probe; import java.lang.annotation.*;\n\
         @Retention(RetentionPolicy.RUNTIME) public @interface Tag { int value(); }",
        ),
        ("package-info.java", "@Tag(7) package probe;"),
        (
            "module-info.java",
            "import probe.Tag; @Tag(13) module fixture { exports probe; }",
        ),
        (
            "Probe.java",
            "package probe; import java.lang.reflect.AnnotatedElement;\n\
         public class Probe {\n\
             public static int run() {\n\
                 Package p = Probe.class.getPackage();\n\
                 if (p != Tag.class.getPackage() || !p.getName().equals(\"probe\")) return -1;\n\
                 return value(p) + value(Probe.class.getModule());\n\
             }\n\
             static int value(AnnotatedElement element) {\n\
                 Tag tag = (Tag) element.getAnnotation(Tag.class);\n\
                 return tag == null ? 0 : tag.value();\n\
             }\n\
         }",
        ),
    ];
    let text: Vec<Vec<u16>> = sources
        .iter()
        .map(|(_, text)| text.encode_utf16().collect())
        .collect();
    let files: Vec<_> = sources
        .iter()
        .zip(&text)
        .map(|(&(file_name, _), text)| SourceFile { file_name, text })
        .collect();
    let classes = compile(&files, target, &ClassPath::with_platform(target)).unwrap();
    let paths: Vec<_> = classes
        .iter()
        .map(|class| format!("{}.class", class.internal_name))
        .collect();
    let jar = executable_jar(
        "probe.Probe",
        paths
            .iter()
            .zip(&classes)
            .map(|(path, class)| (path.as_str(), class.bytes.as_slice())),
    );
    let engine = wasmtime::Engine::default();
    for (named, expected) in [(false, 7), (true, 20)] {
        let mut archive = BinaryArchive::open(jar.clone(), target, false).unwrap();
        if named {
            archive
                .resolve_module_path([], target, false, true)
                .unwrap();
        }
        let wasm =
            compile_binary_entry(archive, target, false, "probe.Probe.run()I", true).unwrap();
        let module = wasmtime::Module::new(&engine, &wasm).unwrap();
        let (mut store, instance) = instantiate(&module, &wasm);
        let run = instance
            .get_typed_func::<(), i32>(&mut store, "probe.Probe.run")
            .unwrap();
        assert_eq!(run.call(&mut store, ()).unwrap(), expected);
    }
}

#[test]
fn instantiates_binary_classpath_providers_through_service_loader() {
    let mut class = class_with_constants(&[
        b"\x01\0\x05Probe",
        b"\x07\0\x01",
        b"\x01\0\x10java/lang/Object",
        b"\x07\0\x03",
        b"\x01\0\x06<init>",
        b"\x01\0\x03()V",
        b"\x0c\0\x05\0\x06",
        b"\x0a\0\x04\0\x07",
        b"\x01\0\x04Code",
        b"\x01\0\x03run",
        b"\x01\0\x03()I",
        b"\x01\0\x17java/util/ServiceLoader",
        b"\x07\0\x0c",
        b"\x01\0\x04load",
        b"\x01\0\x2c(Ljava/lang/Class;)Ljava/util/ServiceLoader;",
        b"\x0c\0\x0e\0\x0f",
        b"\x0a\0\x0d\0\x10",
        b"\x01\0\x08iterator",
        b"\x01\0\x16()Ljava/util/Iterator;",
        b"\x0c\0\x12\0\x13",
        b"\x0a\0\x0d\0\x14",
        b"\x01\0\x12java/util/Iterator",
        b"\x07\0\x16",
        b"\x01\0\x04next",
        b"\x01\0\x14()Ljava/lang/Object;",
        b"\x0c\0\x18\0\x19",
        b"\x0b\0\x17\0\x1a",
    ]);
    words(&mut class, &[0x21, 2, 4, 0, 0, 2]);
    let constructor = [0x2a, 0xb7, 0, 8, 0xb1];
    let run = [
        0x12, 2, 0xb8, 0, 17, // ServiceLoader.load(Probe.class)
        0xb6, 0, 21, // iterator()
        0xb9, 0, 27, 1, 0, // next()
        0xc1, 0, 2, 0xac, // return provider instanceof Probe
    ];
    for (flags, name, descriptor, locals, code) in [
        (1, 5, 6, 1, constructor.as_slice()),
        (9, 10, 11, 0, run.as_slice()),
    ] {
        words(
            &mut class,
            &[
                flags,
                name,
                descriptor,
                1,
                9,
                0,
                12 + code.len() as u16,
                1,
                locals,
                0,
                code.len() as u16,
            ],
        );
        class.extend(code);
        words(&mut class, &[0, 0]);
    }
    words(&mut class, &[0]);
    let archive = executable_jar(
        "Probe",
        [
            (
                "META-INF/services/Probe",
                b"# Test provider\n Probe\n".as_slice(),
            ),
            ("Probe.class", &class),
        ],
    );
    let wasm = compile_binary_archive(archive, JavaVersion::Java8, false, "Probe.run()I").unwrap();
    let engine = wasmtime::Engine::default();
    let module = wasmtime::Module::new(&engine, &wasm).unwrap();
    let (mut store, instance) = instantiate(&module, &wasm);
    let run = instance
        .get_typed_func::<(), i32>(&mut store, "Probe.run")
        .unwrap();
    assert_eq!(run.call(&mut store, ()).unwrap(), 1);
}

#[test]
fn shares_a_guest_reference_across_request_and_context_attribute_events() {
    use unjw::{java::binary_archive::BinaryArchive, wasm::archive_runtime as abi};

    let mut class = class_with_constants(&[
            b"\x01\0\x0bFilterProbe",
            b"\x07\0\x01",
            b"\x01\0\x1ejakarta/servlet/GenericServlet",
            b"\x07\0\x03",
            b"\x01\0\x16jakarta/servlet/Filter",
            b"\x07\0\x05",
            b"\x01\0\x06<init>",
            b"\x01\0\x03()V",
            b"\x0c\0\x07\0\x08",
            b"\x0a\0\x04\0\x09",
            b"\x01\0\x04Code",
            b"\x01\0\x07service",
            b"\x01\0\x44(Ljakarta/servlet/ServletRequest;Ljakarta/servlet/ServletResponse;)V",
            b"\x01\0\x08doFilter",
            b"\x01\0\x61(Ljakarta/servlet/ServletRequest;Ljakarta/servlet/ServletResponse;Ljakarta/servlet/FilterChain;)V",
            b"\x01\0\x1bjakarta/servlet/FilterChain",
            b"\x07\0\x10",
            b"\x0c\0\x0e\0\x0d",
            b"\x0b\0\x11\0\x12",
            b"\x01\0\x28jakarta/servlet/http/HttpServletResponse",
            b"\x07\0\x14",
            b"\x01\0\x09setStatus",
            b"\x01\0\x04(I)V",
            b"\x0c\0\x16\0\x17",
            b"\x0b\0\x15\0\x18",
            b"\x01\0\x0fprobe.attribute",
            b"\x08\0\x1a",
            b"\x01\0\x1ejakarta/servlet/ServletRequest",
            b"\x07\0\x1c",
            b"\x01\0\x0csetAttribute",
            b"\x01\0\x27(Ljava/lang/String;Ljava/lang/Object;)V",
            b"\x0c\0\x1e\0\x1f",
            b"\x0b\0\x1d\0\x20",
            b"\x01\0\x0cgetAttribute",
            b"\x01\0\x26(Ljava/lang/String;)Ljava/lang/Object;",
            b"\x0c\0\x22\0\x23",
            b"\x0b\0\x1d\0\x24",
            b"\x01\0\x11getAttributeNames",
            b"\x01\0\x19()Ljava/util/Enumeration;",
            b"\x0c\0\x26\0\x27",
            b"\x0b\0\x1d\0\x28",
            b"\x01\0\x15java/util/Enumeration",
            b"\x07\0\x2a",
            b"\x01\0\x0bnextElement",
            b"\x01\0\x14()Ljava/lang/Object;",
            b"\x0c\0\x2c\0\x2d",
            b"\x0b\0\x2b\0\x2e",
            b"\x01\0\x10java/lang/String",
            b"\x07\0\x30",
            b"\x01\0\x2fjakarta/servlet/ServletRequestAttributeListener",
            b"\x07\0\x32",
            b"\x01\0\x0eattributeAdded",
            b"\x01\0\x31(Ljakarta/servlet/ServletRequestAttributeEvent;)V",
            b"\x01\0\x2cjakarta/servlet/ServletRequestAttributeEvent",
            b"\x07\0\x36",
            b"\x01\0\x08getValue",
            b"\x0c\0\x38\0\x2d",
            b"\x0a\0\x37\0\x39",
            b"\x01\0\x26jakarta/servlet/ServletRequestListener",
            b"\x07\0\x3b",
            b"\x01\0\x2fjakarta/servlet/ServletContextAttributeListener",
            b"\x07\0\x3d",
            b"\x01\0\x31(Ljakarta/servlet/ServletContextAttributeEvent;)V",
            b"\x01\0\x2cjakarta/servlet/ServletContextAttributeEvent",
            b"\x07\0\x40",
            b"\x0a\0\x41\0\x39",
            b"\x01\0\x11getServletContext",
            b"\x01\0\x22()Ljakarta/servlet/ServletContext;",
            b"\x0c\0\x43\0\x44",
            b"\x0a\0\x37\0\x45",
            b"\x01\0\x1ejakarta/servlet/ServletContext",
            b"\x07\0\x47",
            b"\x0b\0\x48\0\x20",
            b"\x01\0\x26jakarta/servlet/ServletContextListener",
            b"\x07\0\x4a",
        ]);
    let constructor = [0x2a, 0xb7, 0, 10, 0xb1];
    let service = [
        0x2b, 0x2b, 0xb9, 0, 41, 1, 0, 0xb9, 0, 47, 1,
        0, // request.getAttributeNames().nextElement()
        0xc0, 0, 49, 0xb9, 0, 37, 2, 0, // request.getAttribute((String) name)
        0xc0, 0, 21, 0x11, 0, 201, 0xb9, 0, 25, 2, 0, 0xb1, // update the stored response
    ];
    let filter = [
        0x2b, 0x12, 27, 0x2c, 0xb9, 0, 33, 3,
        0, // request.setAttribute("probe.attribute", response)
        0x2d, 0x2b, 0x2c, 0xb9, 0, 19, 3, 0, // chain.doFilter(request, response)
        0x2c, 0xc0, 0, 21, 0x11, 0, 202, 0xb9, 0, 25, 2, 0, 0xb1,
    ];
    let request_listener = [
        0x2b, 0xb6, 0, 70, 0x12, 27, 0x2b, 0xb6, 0, 58, // context, name and event value
        0xb9, 0, 73, 3, 0, 0xb1, // context.setAttribute(name, value)
    ];
    let context_listener = [
        0x2b, 0xb6, 0, 66, // event.getValue()
        0xc0, 0, 21, 0x11, 0, 200, 0xb9, 0, 25, 2, 0,
        0xb1, // update the response during notification
    ];
    words(&mut class, &[0x21, 2, 4, 5, 6, 51, 60, 62, 75, 0, 5]);
    for (name, descriptor, locals, code) in [
        (7, 8, 1, constructor.as_slice()),
        (12, 13, 3, service.as_slice()),
        (14, 15, 4, filter.as_slice()),
        (52, 53, 2, request_listener.as_slice()),
        (52, 63, 2, context_listener.as_slice()),
    ] {
        words(
            &mut class,
            &[
                1,
                name,
                descriptor,
                1,
                11,
                0,
                12 + code.len() as u16,
                3,
                locals,
                0,
                code.len() as u16,
            ],
        );
        class.extend(code);
        words(&mut class, &[0, 0]);
    }
    words(&mut class, &[0]);

    let web = b"<web-app>
            <listener><listener-class>FilterProbe</listener-class></listener>
            <filter><filter-name>probe-filter</filter-name><filter-class>FilterProbe</filter-class></filter>
            <filter-mapping><filter-name>probe-filter</filter-name><url-pattern>/*</url-pattern></filter-mapping>
            <servlet><servlet-name>probe</servlet-name><servlet-class>FilterProbe</servlet-class></servlet>
            <servlet-mapping><servlet-name>probe</servlet-name><url-pattern>/</url-pattern></servlet-mapping>
        </web-app>";
    let archive = class_archive([
        ("WEB-INF/classes/FilterProbe.class", class.as_slice()),
        ("WEB-INF/web.xml", web.as_slice()),
    ]);
    let target = JavaVersion::Java8;
    let archive = BinaryArchive::open(archive, target, false).unwrap();
    let wasm = compile_binary_servlet(archive, target, false, "FilterProbe", true).unwrap();
    let engine = super::super::engine(unjw::wasm::uses_thread_scheduler(&wasm)).unwrap();
    let module = wasmtime::Module::new(&engine, &wasm).unwrap();
    let mut linker = host_linker(&engine);
    // The only registration is lazy. No listener should have added an
    // eager servlet before the request arrives.
    linker
        .func_wrap(
            abi::MODULE,
            abi::Import::ServletStartupOrder.name(),
            |mut caller: wasmtime::Caller<'_, Host<Vec<i32>>>,
             priorities: wasmtime::Rooted<wasmtime::ArrayRef>|
             -> wasmtime::Result<i32> {
                assert_eq!(priorities.len(&caller)?, 1);
                assert!(priorities.get(&mut caller, 0)?.unwrap_i32() < 0);
                Ok(0)
            },
        )
        .unwrap();
    // This fixture represents a plain HTTP request without TLS attributes.
    linker
        .func_wrap(
            abi::MODULE,
            abi::Import::ServletRequestPort.name(),
            |token: i64, query: i32| {
                assert_eq!(token, 42);
                assert_eq!(query, abi::servlet_request_tls::KEY_SIZE);
                0_i32
            },
        )
        .unwrap();
    // Synchronous request completion checks for an outstanding async context.
    linker
        .func_wrap(
            abi::MODULE,
            abi::Import::ServletAsync.name(),
            |token: i64,
             _: i64,
             operation: i32,
             _: i64,
             argument: Option<wasmtime::Rooted<wasmtime::EqRef>>| {
                assert_eq!(token, 42);
                assert_eq!(operation, abi::ASYNC_HAS_CONTEXT);
                assert!(argument.is_none());
                0_i64
            },
        )
        .unwrap();
    // No dispatch mapping exists on this direct request.
    linker
        .func_wrap(
            abi::MODULE,
            abi::Import::ServletMapping.name(),
            |token: i64, _: i32, value: Option<wasmtime::Rooted<wasmtime::EqRef>>| {
                assert_eq!(token, 42);
                value
            },
        )
        .unwrap();
    // A direct request adds no forward/include attributes to the guest list.
    linker
        .func_wrap(
            abi::MODULE,
            abi::Import::ServletLegacyDispatchAttributeNames.name(),
            |token: i64,
             names: wasmtime::Rooted<wasmtime::ArrayRef>,
             _: wasmtime::Rooted<wasmtime::StructRef>,
             _: wasmtime::Rooted<wasmtime::ArrayRef>| {
                assert_eq!(token, 42);
                names
            },
        )
        .unwrap();
    linker
        .func_wrap(abi::MODULE, abi::Import::ServletDispatchMethod.name(), |_: i64| 0i32)
        .unwrap();
    linker
        .func_wrap(
            abi::MODULE,
            abi::Import::ServletText.name(),
            |_: i64,
             _: i32,
             _: Option<wasmtime::Rooted<wasmtime::ArrayRef>>,
             _: wasmtime::Rooted<wasmtime::ArrayRef>| {
                None::<wasmtime::Rooted<wasmtime::ArrayRef>>
            },
        )
        .unwrap();
    linker
        .func_wrap(
            abi::MODULE,
            abi::Import::ServletFilterAt.name(),
            |token: i64, index: i32| {
                assert_eq!(token, 42);
                if index == 0 {
                    0
                } else {
                    abi::SERVLET_FILTER_END
                }
            },
        )
        .unwrap();
    linker
        .func_wrap(
            abi::MODULE,
            abi::Import::ServletStatus.name(),
            |mut caller: wasmtime::Caller<'_, Host<Vec<i32>>>, token: i64, status: i32| {
                assert_eq!(token, 42);
                caller.data_mut().output.push(status);
                1_i32
            },
        )
        .unwrap();
    let (mut store, instance) = start(linker, &module, &wasm, Vec::new());
    let start = instance
        .get_typed_func::<(), ()>(&mut store, abi::SERVLET_START)
        .unwrap();
    let handle = instance
        .get_typed_func::<(i32, i64), ()>(&mut store, abi::SERVLET_HANDLE)
        .unwrap();
    let stop = instance
        .get_typed_func::<(), ()>(&mut store, abi::SERVLET_STOP)
        .unwrap();
    start.call(&mut store, ()).unwrap();
    handle.call(&mut store, (0, 42)).unwrap();
    assert_eq!(store.data().output, [200, 201, 202]);
    stop.call(&mut store, ()).unwrap();
}

#[test]
fn dispatches_direct_and_reflective_calls_to_the_runtime_duration() {
    let mut class = class_with_constants(&[
        b"\x01\0\x09TimeProbe",
        b"\x07\0\x01",
        b"\x01\0\x10java/lang/Object",
        b"\x07\0\x03",
        b"\x01\0\x03run",
        b"\x01\0\x04(J)J",
        b"\x01\0\x04Code",
        b"\x01\0\x12java/time/Duration",
        b"\x07\0\x08",
        b"\x01\0\x08ofMillis",
        b"\x01\0\x17(J)Ljava/time/Duration;",
        b"\x0c\0\x0a\0\x0b",
        b"\x0a\0\x09\0\x0c",
        b"\x01\0\x0agetSeconds",
        b"\x01\0\x03()J",
        b"\x0c\0\x0e\0\x0f",
        b"\x0a\0\x09\0\x10",
        b"\x01\0\x09reflected",
        b"\x01\0\x0fjava/lang/Class",
        b"\x07\0\x13",
        b"\x01\0\x09getMethod",
        b"\x01\0\x40(Ljava/lang/String;[Ljava/lang/Class;)Ljava/lang/reflect/Method;",
        b"\x0c\0\x15\0\x16",
        b"\x0a\0\x14\0\x17",
        b"\x01\0\x18java/lang/reflect/Method",
        b"\x07\0\x19",
        b"\x01\0\x06invoke",
        b"\x01\0\x39(Ljava/lang/Object;[Ljava/lang/Object;)Ljava/lang/Object;",
        b"\x0c\0\x1b\0\x1c",
        b"\x0a\0\x1a\0\x1d",
        b"\x08\0\x0e",
        b"\x01\0\x0ejava/lang/Long",
        b"\x07\0\x20",
        b"\x01\0\x09longValue",
        b"\x0c\0\x22\0\x0f",
        b"\x0a\0\x21\0\x23",
    ]);
    let code = [0x1e, 0xb8, 0, 13, 0xb6, 0, 17, 0xad];
    let reflected = [
        0x12, 9, 0x12, 31, 0x03, 0xbd, 0, 20, 0xb6, 0,
        24, // Duration.class.getMethod("getSeconds")
        0x1e, 0xb8, 0, 13, 0x01, 0xb6, 0, 30, // method.invoke(Duration.ofMillis(ms), null)
        0xc0, 0, 33, 0xb6, 0, 36, 0xad, // ((Long) result).longValue()
    ];
    words(&mut class, &[0x21, 2, 4, 0, 0, 2]);
    for (name, code) in [(5, code.as_slice()), (18, reflected.as_slice())] {
        words(&mut class, &[0x09, name, 6, 1, 7]);
        words(
            &mut class,
            &[0, 12 + code.len() as u16, 3, 2, 0, code.len() as u16],
        );
        class.extend(code);
        words(&mut class, &[0, 0]);
    }
    words(&mut class, &[0]);

    let engine = wasmtime::Engine::default();
    for entry in ["TimeProbe.run", "TimeProbe.reflected"] {
        let wasm = compile_binary_archive(
            jar("TimeProbe.class", &class),
            JavaVersion::Java11,
            false,
            &format!("{entry}(J)J"),
        )
        .unwrap();
        let module = wasmtime::Module::new(&engine, &wasm).unwrap();
        let (mut store, instance) = instantiate(&module, &wasm);
        let run = instance
            .get_typed_func::<i64, i64>(&mut store, entry)
            .unwrap();
        for milliseconds in [i64::MIN, -1_001, -1, 0, 1_999, i64::MAX] {
            assert_eq!(
                run.call(&mut store, milliseconds).unwrap(),
                milliseconds.div_euclid(1_000)
            );
        }
    }
}

#[test]
fn concatenates_an_invokedynamic_recipe_with_numeric_and_static_arguments() {
    let mut class = class_with_constants(&[
        b"\x01\0\x03Dyn",
        b"\x07\0\x01",
        b"\x01\0\x10java/lang/Object",
        b"\x07\0\x03",
        b"\x01\0\x03run",
        b"\x01\0\x04(I)I",
        b"\x01\0\x04Code",
        b"\x01\0\x17makeConcatWithConstants",
        b"\x01\0\x98(Ljava/lang/invoke/MethodHandles$Lookup;Ljava/lang/String;Ljava/lang/invoke/MethodType;Ljava/lang/String;[Ljava/lang/Object;)Ljava/lang/invoke/CallSite;",
        b"\x0c\0\x08\0\x09",
        b"\x01\0\x24java/lang/invoke/StringConcatFactory",
        b"\x07\0\x0b",
        b"\x0a\0\x0c\0\x0a",
        b"\x0f\x06\0\x0d",
        b"\x01\0\x15(I)Ljava/lang/String;",
        b"\x0c\0\x08\0\x0f",
        b"\x12\0\0\0\x10",
        b"\x01\0\x10BootstrapMethods",
        b"\x01\0\x03\x02\x2d\x01",
        b"\x08\0\x13",
        b"\x01\0\x01!",
        b"\x08\0\x15",
        b"\x01\0\x10java/lang/String",
        b"\x07\0\x17",
        b"\x01\0\x08hashCode",
        b"\x01\0\x03()I",
        b"\x0c\0\x19\0\x1a",
        b"\x0a\0\x18\0\x1b",
    ]);
    // return makeConcatWithConstants(x, "\u0002-\u0001", "!").hashCode()
    let code = [0x1a, 0xba, 0, 17, 0, 0, 0xb6, 0, 28, 0xac];
    words(&mut class, &[0x21, 2, 4, 0, 0, 1, 0x09, 5, 6, 1, 7]);
    words(
        &mut class,
        &[0, 12 + code.len() as u16, 1, 1, 0, code.len() as u16],
    );
    class.extend(code);
    words(&mut class, &[0, 0, 1, 18, 0, 10, 1, 14, 2, 20, 22]);

    let wasm = compile_binary_archive(
        jar("Dyn.class", &class),
        JavaVersion::Java11,
        false,
        "Dyn.run(I)I",
    )
    .unwrap();
    let engine = wasmtime::Engine::default();
    let module = wasmtime::Module::new(&engine, &wasm).unwrap();
    let (mut store, instance) = instantiate(&module, &wasm);
    let run = instance
        .get_typed_func::<i32, i32>(&mut store, "Dyn.run")
        .unwrap();
    for input in [i32::MIN, 0, i32::MAX] {
        let expected = format!("!-{input}")
            .encode_utf16()
            .fold(0i32, |hash, unit| {
                hash.wrapping_mul(31).wrapping_add(i32::from(unit))
            });
        assert_eq!(run.call(&mut store, input).unwrap(), expected);
    }
}

#[test]
fn stack_trace_maps_the_throwable_construction_site() {
    use unjw::wasm::archive_runtime::{Import, MODULE, stack_trace};
    use wasmtime::{ArrayRef, Caller, Rooted, StructRef, WasmBacktrace};

    let mut class = class_with_constants(&[
        b"\x01\0\x05Probe",
        b"\x07\0\x01",
        b"\x01\0\x10java/lang/Object",
        b"\x07\0\x03",
        b"\x01\0\x03run",
        b"\x01\0\x03()I",
        b"\x01\0\x04Code",
        b"\x01\0\x13java/lang/Throwable",
        b"\x07\0\x08",
        b"\x01\0\x06<init>",
        b"\x01\0\x03()V",
        b"\x0c\0\x0a\0\x0b",
        b"\x0a\0\x09\0\x0c",
        b"\x01\0\x0dgetStackTrace",
        b"\x01\0\x20()[Ljava/lang/StackTraceElement;",
        b"\x0c\0\x0e\0\x0f",
        b"\x0a\0\x09\0\x10",
        b"\x01\0\x0fLineNumberTable",
        b"\x01\0\x0aSourceFile",
        b"\x01\0\x0aProbe.java",
    ]);
    let code = [
        0xbb, 0, 9, 0x59, 0xb7, 0, 13, // new Throwable() at line 40
        0xb6, 0, 17, 0xbe, 0xac, // return getStackTrace().length at line 90
    ];
    words(&mut class, &[0x21, 2, 4, 0, 0, 1, 0x09, 5, 6, 1, 7]);
    words(
        &mut class,
        &[0, 28 + code.len() as u16, 2, 0, 0, code.len() as u16],
    );
    class.extend(code);
    words(
        &mut class,
        &[0, 1, 18, 0, 10, 2, 0, 40, 7, 90, 1, 19, 0, 2, 20],
    );
    let bytes = compile_binary_archive(
        jar("Probe.class", &class),
        JavaVersion::Java8,
        false,
        "Probe.run()I",
    )
    .unwrap();
    let locations = wasmparser::Parser::new(0)
        .parse_all(&bytes)
        .map(|payload| payload.unwrap())
        .find_map(|payload| match payload {
            wasmparser::Payload::CustomSection(section)
                if section.name() == stack_trace::SECTION =>
            {
                Some(stack_trace::decode(section.data()).unwrap())
            }
            _ => None,
        })
        .unwrap();
    let engine = wasmtime::Engine::default();
    let module = wasmtime::Module::new(&engine, &bytes).unwrap();
    let mut linker = host_linker(&engine);
    linker
        .func_wrap(
            MODULE,
            Import::CaptureStackTrace.name(),
            move |mut caller: Caller<'_, Host<usize>>,
                  output: Rooted<ArrayRef>,
                  _: Rooted<StructRef>,
                  _: Rooted<StructRef>,
                  _: Rooted<ArrayRef>|
                  -> wasmtime::Result<Rooted<ArrayRef>> {
                let trace = WasmBacktrace::force_capture(&caller);
                let (wasm, java) = trace
                    .frames()
                    .iter()
                    .find_map(|frame| {
                        locations
                            .frames
                            .get(&frame.func_index())
                            .map(|origin| (frame, origin))
                    })
                    .unwrap();
                let offset = wasm.func_offset().unwrap();
                let next = java.lines.partition_point(|&(start, _)| start <= offset);
                assert_eq!(
                    (&*java.class, &*java.method, java.file.as_deref()),
                    ("Probe", "run", Some("Probe.java"))
                );
                assert_eq!(java.lines[next - 1].1, 40);
                caller.data_mut().output += 1;
                Ok(output)
            },
        )
        .unwrap();
    let (mut store, instance) = start(linker, &module, &bytes, 0);
    let run = instance
        .get_typed_func::<(), i32>(&mut store, "Probe.run")
        .unwrap();
    assert_eq!(run.call(&mut store, ()).unwrap(), 0);
    assert_eq!(store.data().output, 1);
}

#[test]
fn reflection_calls_the_runtime_string_body_and_boxes_its_result() {
    let class = native_reflection_probe();
    let wasm = compile_binary_archive(
        jar("NativeProbe.class", &class),
        JavaVersion::Java8,
        false,
        "NativeProbe.run()I",
    )
    .unwrap();
    let engine = wasmtime::Engine::default();
    let module = wasmtime::Module::new(&engine, &wasm).unwrap();
    let (mut store, instance) = instantiate(&module, &wasm);
    let run = instance
        .get_typed_func::<(), i32>(&mut store, "NativeProbe.run")
        .unwrap();
    assert_eq!(run.call(&mut store, ()).unwrap(), 7);
}

#[test]
fn reflective_append_mutates_and_returns_the_runtime_builder() {
    let mut class = class_with_constants(&[
        b"\x01\0\x05Probe",
        b"\x07\0\x01",
        b"\x01\0\x10java/lang/Object",
        b"\x07\0\x03",
        b"\x01\0\x03run",
        b"\x01\0\x03()I",
        b"\x01\0\x04Code",
        b"\x01\0\x17java/lang/StringBuilder",
        b"\x07\0\x08",
        b"\x01\0\x06<init>",
        b"\x01\0\x03()V",
        b"\x0c\0\x0a\0\x0b",
        b"\x0a\0\x09\0\x0c",
        b"\x01\0\x06append",
        b"\x08\0\x0e",
        b"\x01\0\x0fjava/lang/Class",
        b"\x07\0\x10",
        b"\x01\0\x09getMethod",
        b"\x01\0\x40(Ljava/lang/String;[Ljava/lang/Class;)Ljava/lang/reflect/Method;",
        b"\x0c\0\x12\0\x13",
        b"\x0a\0\x11\0\x14",
        b"\x01\0\x11java/lang/Integer",
        b"\x07\0\x16",
        b"\x01\0\x04TYPE",
        b"\x01\0\x11Ljava/lang/Class;",
        b"\x0c\0\x18\0\x19",
        b"\x09\0\x17\0\x1a",
        b"\x01\0\x07valueOf",
        b"\x01\0\x16(I)Ljava/lang/Integer;",
        b"\x0c\0\x1c\0\x1d",
        b"\x0a\0\x17\0\x1e",
        b"\x01\0\x18java/lang/reflect/Method",
        b"\x07\0\x20",
        b"\x01\0\x06invoke",
        b"\x01\0\x39(Ljava/lang/Object;[Ljava/lang/Object;)Ljava/lang/Object;",
        b"\x0c\0\x22\0\x23",
        b"\x0a\0\x21\0\x24",
        b"\x01\0\x06equals",
        b"\x01\0\x15(Ljava/lang/Object;)Z",
        b"\x0c\0\x26\0\x27",
        b"\x0a\0\x04\0\x28",
        b"\x01\0\x06length",
        b"\x0c\0\x2a\0\x06",
        b"\x0a\0\x09\0\x2b",
    ]);
    let code = [
        0xbb, 0, 9, 0x59, 0xb7, 0, 13, 0x4b, // builder = new StringBuilder()
        0x12, 9, 0x12, 15, 0x04, 0xbd, 0, 17, 0x59, 0x03, 0xb2, 0, 27, 0x53, 0xb6, 0,
        21, // StringBuilder.class.getMethod("append", int.class)
        0x2a, 0x04, 0xbd, 0, 4, 0x59, 0x03, 0x10, 42, 0xb8, 0, 31, 0x53, 0xb6, 0,
        37, // result = method.invoke(builder, Integer.valueOf(42))
        0x2a, 0xb6, 0, 41, 0x2a, 0xb6, 0, 44, 0x68, 0xac,
    ]; // return result.equals(builder) * builder.length()
    words(&mut class, &[0x21, 2, 4, 0, 0, 1, 0x09, 5, 6, 1, 7]);
    words(
        &mut class,
        &[0, 12 + code.len() as u16, 6, 1, 0, code.len() as u16],
    );
    class.extend(code);
    words(&mut class, &[0, 0, 0]);

    let wasm = compile_binary_archive(
        jar("Probe.class", &class),
        JavaVersion::Java8,
        false,
        "Probe.run()I",
    )
    .unwrap();
    let engine = wasmtime::Engine::default();
    let module = wasmtime::Module::new(&engine, &wasm).unwrap();
    let (mut store, instance) = instantiate(&module, &wasm);
    let run = instance
        .get_typed_func::<(), i32>(&mut store, "Probe.run")
        .unwrap();
    assert_eq!(run.call(&mut store, ()).unwrap(), 2);
}

fn link_unexpected_exit<T: 'static>(linker: &mut wasmtime::Linker<T>) {
    use unjw::wasm::archive_runtime::{Import, MODULE};

    linker
        .func_wrap(
            MODULE,
            Import::Exit.name(),
            |_: i32| -> wasmtime::Result<()> { wasmtime::bail!("unexpected process exit") },
        )
        .unwrap();
}

fn link_unexpected_stack_capture<T: 'static>(linker: &mut wasmtime::Linker<T>) {
    use unjw::wasm::archive_runtime::{Import, MODULE};
    use wasmtime::{ArrayRef, Rooted, StructRef};

    linker
        .func_wrap(
            MODULE,
            Import::CaptureStackTrace.name(),
            |_: Rooted<ArrayRef>,
             _: Rooted<StructRef>,
             _: Rooted<StructRef>,
             _: Rooted<ArrayRef>|
             -> wasmtime::Result<Rooted<ArrayRef>> {
                wasmtime::bail!("unexpected stack trace capture")
            },
        )
        .unwrap();
}

#[test]
fn reflection_uses_the_backing_constructor_and_field_storage_of_a_virtual_class() {
    let implementation = member_reflection_probe();
    let declaration = unjw::java::bound_declaration_stub(&implementation).unwrap();
    let backing = class_archive([("Probe.class", implementation.as_slice())]).into_inner();
    let archive = class_archive([
        ("WEB-INF/classes/Probe.class", declaration.as_slice()),
        ("WEB-INF/lib/implementation.jar", backing.as_slice()),
    ]);
    let wasm = compile_binary_archive(archive, JavaVersion::Java8, false, "Probe.run()I").unwrap();
    let engine = wasmtime::Engine::default();
    let module = wasmtime::Module::new(&engine, &wasm).unwrap();
    let (mut store, instance) = instantiate(&module, &wasm);
    let run = instance
        .get_typed_func::<(), i32>(&mut store, "Probe.run")
        .unwrap();
    assert_eq!(run.call(&mut store, ()).unwrap(), 43);
}

fn member_reflection_probe() -> Vec<u8> {
    let mut bytes = class_with_constants(&[
        b"\x01\0\x05Probe",
        b"\x07\0\x01",
        b"\x01\0\x10java/lang/Object",
        b"\x07\0\x03",
        b"\x01\0\x06<init>",
        b"\x01\0\x03()V",
        b"\x0c\0\x05\0\x06",
        b"\x0a\0\x04\0\x07",
        b"\x01\0\x01v",
        b"\x01\0\x01I",
        b"\x0c\0\x09\0\x0a",
        b"\x09\0\x02\0\x0b",
        b"\x01\0\x04Code",
        b"\x01\0\x03run",
        b"\x01\0\x03()I",
        b"\x01\0\x0fjava/lang/Class",
        b"\x07\0\x10",
        b"\x01\0\x0egetConstructor",
        b"\x01\0\x33([Ljava/lang/Class;)Ljava/lang/reflect/Constructor;",
        b"\x0c\0\x12\0\x13",
        b"\x0a\0\x11\0\x14",
        b"\x01\0\x1djava/lang/reflect/Constructor",
        b"\x07\0\x16",
        b"\x01\0\x0bnewInstance",
        b"\x01\0\x27([Ljava/lang/Object;)Ljava/lang/Object;",
        b"\x0c\0\x18\0\x19",
        b"\x0a\0\x17\0\x1a",
        b"\x01\0\x08getField",
        b"\x01\0\x2d(Ljava/lang/String;)Ljava/lang/reflect/Field;",
        b"\x0c\0\x1c\0\x1d",
        b"\x0a\0\x11\0\x1e",
        b"\x08\0\x09",
        b"\x01\0\x17java/lang/reflect/Field",
        b"\x07\0\x21",
        b"\x01\0\x06getInt",
        b"\x01\0\x15(Ljava/lang/Object;)I",
        b"\x0c\0\x23\0\x24",
        b"\x0a\0\x22\0\x25",
        b"\x01\0\x06setInt",
        b"\x01\0\x16(Ljava/lang/Object;I)V",
        b"\x0c\0\x27\0\x28",
        b"\x0a\0\x22\0\x29",
    ]);
    // Public class with one public int field and two methods.
    words(&mut bytes, &[0x21, 2, 4, 0, 1, 1, 9, 10, 0, 2]);
    let constructor = [0x2a, 0xb7, 0, 8, 0x2a, 0x10, 42, 0xb5, 0, 12, 0xb1];
    let run = [
        0x12, 2, 0x01, 0xb6, 0, 21, // Probe.class.getConstructor(null)
        0x01, 0xb6, 0, 27, 0xc0, 0, 2, 0x4b, // (Probe) ctor.newInstance(null)
        0x12, 2, 0x12, 32, 0xb6, 0, 31, 0x4c, // Probe.class.getField("v")
        0x2b, 0x2a, 0x2b, 0x2a, 0xb6, 0, 38, 0x04, 0x60, 0xb6, 0,
        42, // setInt(obj, getInt(obj) + 1)
        0x2a, 0xb4, 0, 12, 0xac, // return obj.v
    ];
    for (flags, name, descriptor, stack, locals, code) in [
        (1, 5, 6, 2, 1, constructor.as_slice()),
        (9, 14, 15, 4, 2, run.as_slice()),
    ] {
        words(
            &mut bytes,
            &[
                flags,
                name,
                descriptor,
                1,
                13,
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

fn native_reflection_probe() -> Vec<u8> {
    let mut bytes = class_with_constants(&[
        b"\x01\0\x0bNativeProbe",
        b"\x07\0\x01",
        b"\x01\0\x10java/lang/Object",
        b"\x07\0\x03",
        b"\x01\0\x03run",
        b"\x01\0\x03()I",
        b"\x01\0\x04Code",
        b"\x01\0\x10java/lang/String",
        b"\x07\0\x08",
        b"\x01\0\x0fjava/lang/Class",
        b"\x07\0\x0a",
        b"\x01\0\x06length",
        b"\x08\0\x0c",
        b"\x01\0\x09getMethod",
        b"\x01\0\x40(Ljava/lang/String;[Ljava/lang/Class;)Ljava/lang/reflect/Method;",
        b"\x0c\0\x0e\0\x0f",
        b"\x0a\0\x0b\0\x10",
        b"\x01\0\x07reflect",
        b"\x08\0\x12",
        b"\x01\0\x18java/lang/reflect/Method",
        b"\x07\0\x14",
        b"\x01\0\x06invoke",
        b"\x01\0\x39(Ljava/lang/Object;[Ljava/lang/Object;)Ljava/lang/Object;",
        b"\x0c\0\x16\0\x17",
        b"\x0a\0\x15\0\x18",
        b"\x01\0\x11java/lang/Integer",
        b"\x07\0\x1a",
        b"\x01\0\x08intValue",
        b"\x0c\0\x1c\0\x06",
        b"\x0a\0\x1b\0\x1d",
    ]);
    let code = [
        0x12, 9, 0x12, 13, 0x03, 0xbd, 0, 11, 0xb6, 0, 17, // String.class.getMethod("length")
        0x12, 19, 0x03, 0xbd, 0, 4, 0xb6, 0, 25, // method.invoke("reflect")
        0xc0, 0, 27, 0xb6, 0, 30, 0xac, // ((Integer) result).intValue()
    ];
    words(&mut bytes, &[0x21, 2, 4, 0, 0, 1, 0x09, 5, 6, 1, 7]);
    words(
        &mut bytes,
        &[0, 12 + code.len() as u16, 3, 0, 0, code.len() as u16],
    );
    bytes.extend_from_slice(&code);
    words(&mut bytes, &[0, 0, 0]);
    bytes
}

#[test]
fn launches_manifest_main_with_gc_arguments_and_string_literals() {
    use unjw::wasm::archive_runtime::{self, Import};
    use wasmtime::{ArrayRef, Caller, Rooted, Val};

    let app = launch_class();
    let manifest = b"Manifest-Version: 1.0\r\nMain-Class: App\r\n\r\n";
    let input = class_archive([
        ("App.class", app.as_slice()),
        ("META-INF/MANIFEST.MF", manifest.as_slice()),
    ]);
    let version = JavaVersion::Java8;
    let archive = unjw::java::binary_archive::BinaryArchive::open(input, version, false).unwrap();
    let bytes = compile_binary_command(archive, version, false).unwrap();
    let engine = wasmtime::Engine::default();
    let module = wasmtime::Module::new(&engine, &bytes).unwrap();
    let mut linker = host_linker(&engine);
    let host = archive_runtime::MODULE;
    linker
        .func_wrap(host, Import::ArgumentCount.name(), || 1_i32)
        .unwrap();
    linker
        .func_wrap(host, Import::ArgumentLength.name(), |argument: i32| {
            assert_eq!(argument, 0);
            2_i32
        })
        .unwrap();
    linker
        .func_wrap(
            host,
            Import::ReadArgument.name(),
            |mut caller: Caller<'_, Host<Vec<Vec<u16>>>>,
             index: i32,
             chars: Rooted<ArrayRef>|
             -> wasmtime::Result<()> {
                assert_eq!(index, 0);
                chars.set(&mut caller, 0, Val::I32(0xd83c))?;
                chars.set(&mut caller, 1, Val::I32(0xdf38))?;
                Ok(())
            },
        )
        .unwrap();
    linker
        .func_wrap(
            host,
            Import::PrintText.name(),
            |mut caller: Caller<'_, Host<Vec<Vec<u16>>>>,
             fd: i32,
             chars: Option<Rooted<ArrayRef>>,
             mode: i32|
             -> wasmtime::Result<()> {
                assert_eq!(fd, 1);
                assert_eq!(mode, archive_runtime::TEXT_LINE);
                let units = chars
                    .unwrap()
                    .elems(&mut caller)?
                    .map(|unit| unit.unwrap_i32() as u16)
                    .collect();
                caller.data_mut().output.push(units);
                Ok(())
            },
        )
        .unwrap();
    link_unexpected_exit(&mut linker);
    link_unexpected_stack_capture(&mut linker);
    // The console case should never enter the guest OutputStream path.

    let (mut store, instance) = start(linker, &module, &bytes, Vec::new());
    let start = instance
        .get_typed_func::<(), ()>(&mut store, "_start")
        .unwrap();
    start.call(&mut store, ()).unwrap();
    assert_eq!(
        &store.data().output,
        &[vec![0xd83c, 0xdf38], vec![b'A' as u16, 0, b'B' as u16]]
    );
}

fn launch_class() -> Vec<u8> {
    let mut bytes = class_with_constants(&[
        b"\x01\0\x03App",
        b"\x07\0\x01",
        b"\x01\0\x10java/lang/Object",
        b"\x07\0\x03",
        b"\x01\0\x04main",
        b"\x01\0\x16([Ljava/lang/String;)V",
        b"\x01\0\x04Code",
        b"\x01\0\x10java/lang/System",
        b"\x07\0\x08",
        b"\x01\0\x03out",
        b"\x01\0\x15Ljava/io/PrintStream;",
        b"\x0c\0\x0a\0\x0b",
        b"\x09\0\x09\0\x0c",
        b"\x01\0\x13java/io/PrintStream",
        b"\x07\0\x0e",
        b"\x01\0\x07println",
        b"\x01\0\x15(Ljava/lang/String;)V",
        b"\x0c\0\x10\0\x11",
        b"\x0a\0\x0f\0\x12",
        b"\x01\0\x04A\xc0\x80B",
        b"\x08\0\x14",
    ]);
    let code = [
        0xb2, 0, 13, 0x2a, 0x03, 0x32, 0xb6, 0, 19, // System.out.println(args[0]);
        0xb2, 0, 13, 0x12, 21, 0xb6, 0, 19, // System.out.println("A\0B");
        0xb1,
    ];
    words(&mut bytes, &[0x21, 2, 4, 0, 0, 1, 0x09, 5, 6, 1, 7]);
    words(
        &mut bytes,
        &[0, 12 + code.len() as u16, 3, 1, 0, code.len() as u16],
    );
    bytes.extend_from_slice(&code);
    words(&mut bytes, &[0, 0, 0]);
    bytes
}

#[test]
fn regex_uses_packed_guest_strings() {
    use unjw::{
        java::compiler::{
            classpath::ClassPath,
            emit::{SourceFile, compile},
        },
        wasm::archive_runtime::{Import, MODULE},
    };
    use wasmtime::{ArrayRef, Caller, Rooted, StorageType};

    // Observe the actual arrays passed by generated code. Every input and
    // every result is created by the regular String and regex implementation.
    let target = JavaVersion::Java25;
    let source: Vec<_> = r#"
        import java.util.regex.Matcher;
        import java.util.regex.Pattern;
        public class PackedRegex {
            public static int run() {
                String text = Matcher.quoteReplacement("é42ÿ");
                String expr = Matcher.quoteReplacement("([0-9]+)");
                Matcher m = Pattern.compile(expr).matcher(text);
                if (!m.find() || m.start() != 1 || m.end() != 3) return 1;
                if (m.group(1).length() != 2 || m.group(1).toCharArray()[1] != '2') return 2;
                if (m.toMatchResult().group().toCharArray()[0] != '4') return 3;
                if (text.split(expr)[1].toCharArray()[0] != 255) return 4;
                StringBuffer b = new StringBuffer();
                m.appendReplacement(b, "猫");
                m.appendTail(b);
                if (!"é猫ÿ".equals(b.toString())) return 5;
                if (!"é猫42ÿ".equals(m.replaceAll("猫$1"))) return 6;
                if (!m.reset().find() || Integer.parseInt(m.group()) != 42) return 7;
                if (text.charAt(3) != 255 || text.codePointAt(0) != 233) return 8;
                if (text.substring(1, 3).hashCode() != "42".hashCode()) return 9;
                Pattern digit = Pattern.compile(expr);
                char[] units = text.toCharArray();
                String copy = new String(units);
                units[0] = '猫';
                String wide = new String(units);
                if (digit.split(copy).length != 2 || digit.split(wide).length != 2) return 10;
                if (digit.split("猫42ÿ").length != 2) return 11;
                if (digit.split(new StringBuilder(copy).toString()).length != 2) return 12;
                if (digit.split(wide.substring(1)).length != 2) return 13;
                if (digit.split(m.group()).length != 0) return 14;
                if (digit.split(m.replaceAll("猫$1")).length != 2) return 15;
                if (copy.equals(wide) || !copy.equals(text) || copy.compareTo(wide) != 'é' - '猫') return 16;
                if (copy.intern() != text.intern()) return 17;
                return 0;
            }
        }"#
    .encode_utf16()
    .collect();
    let classes = compile(
        &[SourceFile {
            file_name: "PackedRegex.java",
            text: &source,
        }],
        target,
        &ClassPath::with_platform(target),
    )
    .unwrap();
    let wasm = compile_binary_archive(
        jar("PackedRegex.class", &classes[0].bytes),
        target,
        false,
        "PackedRegex.run()I",
    )
    .unwrap();
    let engine = super::super::engine(unjw::wasm::uses_thread_scheduler(&wasm)).unwrap();
    let module = Module::new(&engine, &wasm).unwrap();
    type State = Host<Vec<(usize, usize)>>;
    let mut linker = host_linker(&engine);
    linker
        .func_wrap(
            MODULE,
            Import::RegexSplitOffsets.name(),
            |mut caller: Caller<'_, State>,
             pattern: super::Handle,
             input: Rooted<ArrayRef>,
             limit: i32,
             delimiters: i32,
             template: Rooted<ArrayRef>| {
                let width = match input.ty(&caller)?.element_type() {
                    StorageType::I8 => 1,
                    StorageType::I16 => 2,
                    _ => panic!("unexpected string storage"),
                };
                let len = input.len(&caller)? as usize;
                caller.data_mut().output.push((len, width));
                super::regex::split_offsets(caller, pattern, input, limit, delimiters, template)
            },
        )
        .unwrap();
    let (mut store, instance) = start(linker, &module, &wasm, Vec::new());
    let run = instance
        .get_typed_func::<(), i32>(&mut store, "PackedRegex.run")
        .unwrap();
    assert_eq!(run.call(&mut store, ()).unwrap(), 0);
    assert_eq!(
        store.data().output,
        [
            (4, 1),
            (4, 1),
            (4, 2),
            (4, 2),
            (4, 1),
            (3, 1),
            (2, 1),
            (5, 2)
        ]
    );
}
