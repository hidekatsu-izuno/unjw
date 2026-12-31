use super::*;
use crate::java::classfile::{ClassFile, ClassNesting, SYNTHETIC};

fn compile_demo(text: &str, release: JavaVersion) -> Result<Vec<ClassOutput>> {
    compile(
        &[SourceFile {
            file_name: "Example.java",
            text: &text.encode_utf16().collect::<Vec<_>>(),
        }],
        release,
        &ClassPath::default(),
    )
}

#[test]
fn source_file_attribute_obeys_debug_option() {
    let release = JavaVersion::Java25;
    let text = "class Example { static class Inner {} }"
        .encode_utf16()
        .collect::<Vec<_>>();
    let classpath = ClassPath::with_platform(release);
    for source_file in [true, false] {
        let output = compile_with_options(
            &[SourceFile {
                file_name: "src/Example.java",
                text: &text,
            }],
            release,
            &classpath,
            Options {
                compiler_release: release,
                parameter_names: false,
                source_file,
            },
        )
        .unwrap();
        assert_eq!(output.len(), 2);
        for class in output {
            let file = ClassFile::read(&class.bytes, release, false).unwrap();
            assert_eq!(
                file.source_file.as_deref(),
                source_file.then_some("Example.java")
            );
        }
    }
}

#[test]
fn emits_local_classes_with_the_exact_enclosing_method() {
    let text: Vec<u16> = r#"
        public class Example {
            private int outer = 3;
            static Class<?> pick(int value) {
                class Local {}
                return Local.class;
            }
            Class<?> pick(String value) {
                class Local { int read() { return outer; } }
                return Local.class;
            }
            static <T extends Number> Class<?> generic(T value) {
                class GenericLocal { T field; }
                return GenericLocal.class;
            }
        }
    "#
    .encode_utf16()
    .collect();
    let source = [SourceFile {
        file_name: "Example.java",
        text: &text,
    }];
    for release in [
        JavaVersion::Java8,
        JavaVersion::Java11,
        JavaVersion::Java17,
        JavaVersion::Java21,
        JavaVersion::Java25,
    ] {
        let output = compile(&source, release, &ClassPath::with_platform(release)).unwrap();
        for (name, enclosing, constructor) in [
            ("Example$1Local", "(I)Ljava/lang/Class;", "()V"),
            (
                "Example$2Local",
                "(Ljava/lang/String;)Ljava/lang/Class;",
                "(LExample;)V",
            ),
        ] {
            let class = output
                .iter()
                .find(|class| class.internal_name == name)
                .unwrap();
            let file = ClassFile::read(&class.bytes, release, false).unwrap();
            assert_eq!(file.simple_name, "Local");
            assert!(matches!(file.nesting, ClassNesting::LocalOrAnonymous));
            let enclosing_method = file.enclosing_method.unwrap();
            assert_eq!(enclosing_method.class, "Example");
            assert_eq!(
                enclosing_method
                    .method
                    .as_ref()
                    .map(|(name, descriptor)| (name.as_str(), descriptor.as_str())),
                Some(("pick", enclosing))
            );
            assert!(
                file.methods
                    .iter()
                    .any(|method| method.name == "<init>" && method.descriptor == constructor)
            );
            if release >= JavaVersion::Java11 {
                assert_eq!(file.nest_host.as_deref(), Some("Example"));
            }
        }
        let generic = output
            .iter()
            .find(|class| class.internal_name == "Example$1GenericLocal")
            .unwrap();
        let generic = ClassFile::read(&generic.bytes, release, false).unwrap();
        let field = generic
            .fields
            .iter()
            .find(|field| field.name == "field")
            .unwrap();
        assert_eq!(field.descriptor, "Ljava/lang/Number;");
        assert_eq!(field.signature.as_deref(), Some("TT;"));
        assert_eq!(
            generic.enclosing_method.unwrap().method,
            Some((
                "generic".into(),
                "(Ljava/lang/Number;)Ljava/lang/Class;".into()
            ))
        );
    }
    for source in [
        "class Example { Object test() { { class Local {} } return Local.class; } }",
        "class Example { void test() { class Local {} { class Local {} } } }",
        "class Example { void test() { @interface Local {} } }",
    ] {
        assert!(compile_demo(source, JavaVersion::Java25).is_err());
    }

    let source = "class Example { void test() { interface Local {} } }";
    assert!(compile_demo(source, JavaVersion::Java11).is_err());
    let output = compile_demo(source, JavaVersion::Java17).unwrap();
    let local = output
        .iter()
        .find(|class| class.internal_name == "Example$1Local")
        .unwrap();
    let file = ClassFile::read(&local.bytes, JavaVersion::Java17, false).unwrap();
    assert_ne!(file.access & INTERFACE, 0);
    assert_eq!(
        file.enclosing_method.unwrap().method,
        Some(("test".into(), "()V".into()))
    );
}

#[test]
fn captures_only_referenced_locals_and_forwards_them_to_super() {
    let source = r#"
        class Example {
            static int read(int input) {
                int ignored = 0;
                ignored++;
                final int constant = 2;
                class Base {
                    int value() { return input + constant; }
                }
                class Child extends Base {
                    Child() { this(10L); }
                    private Child(long choice) {}
                }
                return new Child().value();
            }
        }
    "#;
    for release in [JavaVersion::Java8, JavaVersion::Java25] {
        let output = compile_demo(source, release).unwrap();
        for (name, constructors) in [
            ("Example$1Base", &["(I)V"][..]),
            ("Example$1Child", &["(I)V", "(JI)V"][..]),
        ] {
            let class = output
                .iter()
                .find(|class| class.internal_name == name)
                .unwrap();
            let file = ClassFile::read(&class.bytes, release, false).unwrap();
            assert_eq!(file.fields.len(), 1);
            assert_eq!(file.fields[0].name, "val$input");
            assert_eq!(
                file.fields[0].access & (FINAL | SYNTHETIC),
                FINAL | SYNTHETIC
            );
            for &constructor in constructors {
                let method = file
                    .methods
                    .iter()
                    .find(|method| method.name == "<init>" && method.descriptor == constructor)
                    .unwrap();
                assert_eq!(
                    method.signature.as_deref(),
                    Some(if constructor == "(JI)V" {
                        "(J)V"
                    } else {
                        "()V"
                    })
                );
            }
        }
    }
    for (body, error) in [
        (
            "int x; class Local { int get() { return x; } } x = 0;",
            "may not have been initialized",
        ),
        (
            "int x = 0; class Local { int get() { return x; } } x++;",
            "final or effectively final",
        ),
        (
            "int x = 0; class Local { int get() { return x = 1; } }",
            "assignment to a final variable",
        ),
        (
            "final int x = 0; class Local { static int get() { return x; } }",
            "unavailable in a static context",
        ),
    ] {
        let source = format!("class Example {{ void test() {{ {body} }} }}");
        let result = compile_demo(&source, JavaVersion::Java25)
            .unwrap_err()
            .to_string();
        assert!(result.contains(error), "{result}");
    }
}

#[test]
fn passes_capture_parameters_to_lambdas_in_super_arguments() {
    let text: Vec<u16> = r#"
        import java.util.function.IntSupplier;
        class Example {
            static Object test(int input) {
                class Base { Base(IntSupplier deferred) {} }
                class Child extends Base {
                    Child() {
                        super(() -> {
                            IntSupplier nested = () -> input;
                            return nested.getAsInt();
                        });
                    }
                }
                return new Child();
            }
        }
    "#
    .encode_utf16()
    .collect();
    let release = JavaVersion::Java25;
    let output = compile(
        &[SourceFile {
            file_name: "Example.java",
            text: &text,
        }],
        release,
        &ClassPath::with_platform(release),
    )
    .unwrap();
    let child = output
        .iter()
        .find(|class| class.internal_name == "Example$1Child")
        .unwrap();
    let file = ClassFile::read(&child.bytes, release, false).unwrap();
    assert!(
        file.methods
            .iter()
            .any(|method| { method.name == "<init>" && method.descriptor == "(I)V" })
    );
    assert_eq!(
        file.methods
            .iter()
            .filter(|method| {
                method.access & (STATIC | SYNTHETIC) == STATIC | SYNTHETIC
                    && method.descriptor == "(I)I"
            })
            .count(),
        2
    );
}

#[test]
fn local_class_in_super_argument_uses_its_lexical_enclosing_instance() {
    let source = r#"class Example {
        Example() {}
        Example(Object argument) {}
        void run() {
            class One extends Example {}
            class Two extends Example {
                Two() { super(new One() { { new One(); } }); }
            }
        }
    }"#;
    let release = JavaVersion::Java25;
    let platform = ClassPath::with_platform(release);
    let check = |text: &str| {
        compile(
            &[SourceFile {
                file_name: "Example.java",
                text: &text.encode_utf16().collect::<Vec<_>>(),
            }],
            release,
            &platform,
        )
    };
    let output = check(source).unwrap();
    let read = |name: &str| {
        let class = output.iter().find(|c| c.internal_name == name).unwrap();
        ClassFile::read(&class.bytes, release, false).unwrap()
    };
    let two = read("Example$1Two");
    let constructor = two.methods.iter().find(|m| m.name == "<init>").unwrap();
    let code = &constructor.code.as_ref().unwrap().bytes;
    // Both the anonymous class and its superclass receive the initialized
    // outer argument (aload_1), never Two.this (aload_0).
    assert!(code.windows(3).any(|ops| ops == [0x2b, 0x2b, 0xbb]));
    let anonymous = read("Example$1Two$1");
    assert!(anonymous.methods.iter().any(|m| {
        m.name == "<init>" && m.descriptor == "(LExample;LExample;)V"
    }));
    assert!(check(&source.replace("new One() { { new One(); } }", "this")).is_err());
}

#[test]
fn anonymous_super_argument_captures_only_initialized_outer() {
    let source = r#"class Example {
        int outerValue;
        class Parent { Parent(Object arg) {} }
        class Child extends Parent {
            int childValue;
            Child() { super(new Object() { int value = outerValue; }); }
        }
    }"#;
    for release in [JavaVersion::Java8, JavaVersion::Java25] {
        let classpath = ClassPath::with_platform(release);
        let compile_example = |text: &str| {
            compile(
                &[SourceFile {
                    file_name: "Example.java",
                    text: &text.encode_utf16().collect::<Vec<_>>(),
                }],
                release,
                &classpath,
            )
        };
        let output = compile_example(source).unwrap();
        let anonymous = output
            .iter()
            .find(|class| class.internal_name == "Example$Child$1")
            .unwrap();
        let class = ClassFile::read(&anonymous.bytes, release, false).unwrap();
        assert!(class.methods.iter().any(|method| {
            method.name == "<init>" && method.descriptor == "(LExample;)V"
        }));
        let invalid = source.replace("value = outerValue", "value = childValue");
        assert!(compile_example(&invalid).is_err());
    }
}

#[test]
fn emits_anonymous_classes_with_capture_and_enclosing_metadata() {
    let text: Vec<u16> = r#"
        import java.io.IOException;
        class Example {
            static void checked() throws IOException {}
            static Object make(int input) {
                try {
                    return new Object() {
                        { checked(); }
                        public int hashCode() { return input; }
                    };
                } catch (IOException expected) {
                    return null;
                }
            }
            enum Variant implements java.util.function.IntSupplier {
                FIRST(3) { public int getAsInt() { return super.get() + 1; } };
                private final int mark;
                Variant(int m) { mark = m; }
                int get() { return mark; }
            }
        }
    "#
    .encode_utf16()
    .collect();
    for release in [JavaVersion::Java8, JavaVersion::Java25] {
        let output = compile(
            &[SourceFile {
                file_name: "Example.java",
                text: &text,
            }],
            release,
            &ClassPath::with_platform(release),
        )
        .unwrap();
        let read = |name| {
            let class = output
                .iter()
                .find(|class| class.internal_name == name)
                .unwrap();
            ClassFile::read(&class.bytes, release, false).unwrap()
        };
        let inner = read("Example$1");
        assert!(inner.simple_name.is_empty());
        let enclosing = inner.enclosing_method.unwrap();
        assert_eq!(enclosing.class, "Example");
        assert_eq!(
            enclosing.method,
            Some(("make".into(), "(I)Ljava/lang/Object;".into()))
        );
        let constructor = inner
            .methods
            .iter()
            .find(|method| method.name == "<init>")
            .unwrap();
        assert_eq!(constructor.descriptor, "(I)V");
        assert_eq!(constructor.exceptions, ["java/io/IOException"]);
        assert!(inner.fields.iter().any(|field| field.name == "val$input"));

        let variant = read("Example$Variant");
        assert_eq!(variant.access & FINAL, 0);
        assert_ne!(variant.access & ABSTRACT, 0);
        if release >= JavaVersion::Java17 {
            assert_eq!(variant.permitted_subclasses.unwrap(), ["Example$Variant$1"]);
        }
        let constant = read("Example$Variant$1");
        assert!(constant.simple_name.is_empty());
        assert_ne!(constant.access & FINAL, 0);
        assert_eq!(constant.enclosing_method.unwrap().method, None);
        assert!(constant.methods.iter().any(|method| {
            method.name == "<init>" && method.descriptor == "(Ljava/lang/String;II)V"
        }));
    }
    let invalid: Vec<u16> =
        "class Example { interface View { int size(); } Object o = new View() {}; }"
            .encode_utf16()
            .collect();
    let release = JavaVersion::Java25;
    let error = compile(
        &[SourceFile {
            file_name: "Example.java",
            text: &invalid,
        }],
        release,
        &ClassPath::with_platform(release),
    )
    .unwrap_err();
    assert!(
        error
            .to_string()
            .contains("must implement abstract method size")
    );
}

#[test]
fn emits_package_and_module_declaration_annotations() {
    let compile = |release, inputs: &[(&str, &str)]| {
        let texts: Vec<Vec<u16>> = inputs
            .iter()
            .map(|(_, source)| source.encode_utf16().collect())
            .collect();
        let files: Vec<_> = inputs
            .iter()
            .zip(&texts)
            .map(|(&(file_name, _), text)| SourceFile { file_name, text })
            .collect();
        super::compile(&files, release, &ClassPath::with_platform(release))
    };
    let annotation_types = (
        "Mark.java",
        "package p; import java.lang.annotation.*;\n\
         @Retention(RetentionPolicy.RUNTIME) public @interface Mark { int value(); }\n\
         @Retention(RetentionPolicy.CLASS) @interface Internal {}\n\
         @Target(ElementType.PACKAGE) @Retention(RetentionPolicy.SOURCE) @interface SourceMark {}",
    );
    for release in [JavaVersion::Java8, JavaVersion::Java25] {
        let mut inputs = vec![
            annotation_types,
            (
                "package-info.java",
                "@Mark(5) @Internal @SourceMark package p;",
            ),
            ("package-info.java", "package q;"),
        ];
        if release >= JavaVersion::Java11 {
            inputs.push((
                "module-info.java",
                "import p.Mark; @Mark(8) module example { exports p; }",
            ));
        }
        let output = compile(release, &inputs).unwrap();
        assert!(
            !output
                .iter()
                .any(|class| class.internal_name == "q/package-info")
        );
        for (name, file_name, value, access) in [
            (
                "p/package-info",
                "package-info.java",
                5,
                ABSTRACT | INTERFACE | SYNTHETIC,
            ),
            (
                "module-info",
                "module-info.java",
                8,
                crate::java::classfile::MODULE,
            ),
        ] {
            if name == "module-info" && release == JavaVersion::Java8 {
                continue;
            }
            let class = output
                .iter()
                .find(|class| class.internal_name == name)
                .unwrap();
            let file = ClassFile::read(&class.bytes, release, false).unwrap();
            assert_eq!(file.access, access);
            assert_eq!(file.source_file.as_deref(), Some(file_name));
            let annotations = file.runtime_annotations(|_| true).unwrap();
            assert_eq!(annotations.len(), 1);
            assert_eq!(annotations[0].descriptor, "Lp/Mark;");
            assert!(
                matches!(annotations[0].elements["value"], AnnotationValue::Integer(n) if n == value)
            );
            assert!(
                !class
                    .bytes
                    .windows(b"Lp/SourceMark;".len())
                    .any(|bytes| bytes == b"Lp/SourceMark;")
            );
            if file.module.is_none() {
                assert!(
                    class
                        .bytes
                        .windows(b"RuntimeInvisibleAnnotations".len())
                        .any(|bytes| bytes == b"RuntimeInvisibleAnnotations")
                );
            }
        }
    }
    let error = compile(
        JavaVersion::Java25,
        &[
            ("package-info.java", "@Deprecated package p;"),
            ("package-info.java", "@Deprecated package p;"),
        ],
    )
    .unwrap_err();
    assert!(
        error
            .to_string()
            .contains("package p has already been annotated")
    );
}

#[test]
fn emits_type_use_annotations_on_declaration_signatures() {
    let source = r#"
        import java.lang.annotation.*;
        import java.util.List;
        @Retention(RetentionPolicy.RUNTIME)
        @Target(ElementType.TYPE_USE)
        @interface Mark { int value(); }
        @Target(ElementType.TYPE_USE)
        @interface ClassOnly {}
        @Retention(RetentionPolicy.RUNTIME)
        @Target({ElementType.FIELD, ElementType.TYPE_USE})
        @interface Both {}
        class Example<@Mark(1) T extends @Mark(2) Runnable> implements @Mark(3) Runnable {
            @Both @Mark(4) String @Mark(5) [] items @Mark(6) [];
            @Mark(7) Example() {}
            @ClassOnly List<@Mark(8) ? extends @Mark(9) Number> read(
                @Mark(10) Example<T> this,
                @Mark(11) String @Mark(12) ... input
            ) throws java.io.@Mark(13) IOException { return null; }
            public void run() {}
        }
    "#;
    let compile = |source: &str, release| {
        super::compile(
            &[SourceFile {
                file_name: "Example.java",
                text: &source.encode_utf16().collect::<Vec<_>>(),
            }],
            release,
            &ClassPath::with_platform(release),
        )
    };
    for release in [JavaVersion::Java8, JavaVersion::Java25] {
        let output = compile(source, release).unwrap();
        let item = output
            .iter()
            .find(|item| item.internal_name == "Example")
            .unwrap();
        for attribute in [
            b"RuntimeVisibleTypeAnnotations".as_slice(),
            b"RuntimeInvisibleTypeAnnotations",
        ] {
            assert!(
                item.bytes
                    .windows(attribute.len())
                    .any(|window| window == attribute)
            );
        }
        let file = ClassFile::read(&item.bytes, release, false).unwrap();
        let field_annotations = file
            .runtime_member_annotations("items", "[[Ljava/lang/String;", true)
            .unwrap();
        assert_eq!(field_annotations.len(), 1);
        assert_eq!(field_annotations[0].descriptor, "LBoth;");
        let method = file
            .methods
            .iter()
            .find(|method| method.name == "read")
            .unwrap();
        assert_eq!(method.descriptor, "([Ljava/lang/String;)Ljava/util/List;");
        assert_eq!(method.exceptions, ["java/io/IOException"]);
    }
    for invalid in [
        "class Bad { @Mark(1) java.lang.String field; }",
        "class Bad { java.@Mark(1) lang.String field; }",
        "class Bad { @Mark(1) void f() {} }",
        "class Bad { static void f(Bad this) {} }",
    ] {
        assert!(
            compile(&format!("{source}{invalid}"), JavaVersion::Java25).is_err(),
            "{invalid}"
        );
    }
}

#[test]
fn subclass_of_member_type_retains_the_parameterized_enclosing_supertype() {
    let release = JavaVersion::Java25;
    let platform = ClassPath::with_platform(release);
    let source = r#"class A<T extends A<T>> {
            class C { T getT() { return null; } }
        }
        class B extends A<B> {
            class D extends A<B>.C {}
            class E extends D {}
        }
        class Other extends A<Other> {}
        class Example {
            B read(B.D d) { return d.getT(); }
            B indirect(B.E e) { return e.getT(); }
        }"#;
    let check = |text: &str| {
        compile(
            &[SourceFile {
                file_name: "Example.java",
                text: &text.encode_utf16().collect::<Vec<_>>(),
            }],
            release,
            &platform,
        )
    };
    let output = check(source).unwrap();
    let example = output.iter().find(|c| c.internal_name == "Example").unwrap();
    let file = ClassFile::read(&example.bytes, release, false).unwrap();
    for name in ["read", "indirect"] {
        let method = file.methods.iter().find(|m| m.name == name).unwrap();
        let [.., 0xc0, high, low, 0xb0] = method.code.as_ref().unwrap().bytes.as_slice() else {
            panic!("expected checkcast and areturn in {name}");
        };
        assert_eq!(file.class_ref(u16::from_be_bytes([*high, *low])).unwrap(), "B");
    }
    assert!(check(&source.replace("B read", "Other read")).is_err());
}

#[test]
fn inherited_inner_type_binds_the_enclosing_superclass_arguments() {
    let release = JavaVersion::Java25;
    let platform = ClassPath::with_platform(release);
    let source = r#"package example;
        class A<T> {
            class B {
                T read() { return null; }
                void write(T value) {}
            }
        }
        class C extends A<String> {
            static class D {
                B field;
                { B b = null; String s = b.read(); }
                String read(B b) { return b.read(); }
                void write(B b) { b.write("hello"); }
                Integer explicit(A<Integer>.B b) { return b.read(); }
            }
        }"#;
    let check = |text: &str| {
        compile(
            &[SourceFile {
                file_name: "Example.java",
                text: &text.encode_utf16().collect::<Vec<_>>(),
            }],
            release,
            &platform,
        )
    };
    let output = check(source).unwrap();
    let nested = output.iter().find(|c| c.internal_name == "example/C$D").unwrap();
    let file = ClassFile::read(&nested.bytes, release, false).unwrap();
    assert_eq!(
        file.fields[0].signature.as_deref(),
        Some("Lexample/A<Ljava/lang/String;>.B;")
    );
    for (name, expected) in [("read", "java/lang/String"), ("explicit", "java/lang/Integer")] {
        let method = file.methods.iter().find(|m| m.name == name).unwrap();
        let [.., 0xc0, high, low, 0xb0] = method.code.as_ref().unwrap().bytes.as_slice() else {
            panic!("expected checkcast and areturn in {name}");
        };
        assert_eq!(file.class_ref(u16::from_be_bytes([*high, *low])).unwrap(), expected);
    }
    assert!(check(&source.replace("String s", "Integer s")).is_err());
    assert!(check(&source.replace("\"hello\"", "1")).is_err());
}

#[test]
fn annotated_receiver_preserves_generic_enclosing_types() {
    use crate::java::classfile::{TypeAnnotationTarget, TypePathStep};

    let release = JavaVersion::Java25;
    let platform = ClassPath::with_platform(release);
    let source = r#"import java.lang.annotation.*;
        @Retention(RetentionPolicy.RUNTIME) @Target(ElementType.TYPE_USE) @interface Mark {}
        class Outer<S, T> {
            class Inner<U, V> {
                void both(@Mark Outer<S, T>.@Mark Inner<U, V> this) {}
                void simple(@Mark Inner<U, V> this) {}
                Inner(@Mark Outer<S, T> Outer.this) {}
            }
        }"#;
    let check = |text: &str| {
        compile(
            &[SourceFile {
                file_name: "Example.java",
                text: &text.encode_utf16().collect::<Vec<_>>(),
            }],
            release,
            &platform,
        )
    };
    let output = check(source).unwrap();
    let inner = output.iter().find(|c| c.internal_name == "Outer$Inner").unwrap();
    let file = ClassFile::read(&inner.bytes, release, false).unwrap();
    let paths = |name: &str| {
        let method = file.methods.iter().find(|m| m.name == name).unwrap();
        file.type_annotations(method.visible_type_annotations.as_deref())
            .unwrap()
            .into_iter()
            .map(|annotation| {
                assert_eq!(annotation.target, TypeAnnotationTarget::Receiver);
                annotation.path
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(paths("both"), [vec![], vec![TypePathStep::Inner]]);
    assert_eq!(paths("simple"), [vec![TypePathStep::Inner]]);
    assert_eq!(paths("<init>"), [vec![]]);
    for invalid in ["Outer<T, S>.Inner<U, V>", "Outer.Inner<U, V>", "Inner<V, U>"] {
        assert!(check(&source.replace("Outer<S, T>.@Mark Inner<U, V>", invalid)).is_err());
    }
}

#[test]
fn annotated_static_member_has_its_own_generic_signature() {
    let release = JavaVersion::Java25;
    let platform = ClassPath::with_platform(release);
    let emit = |parameter: &str| {
        let source = format!(
            "import java.lang.annotation.*;
             import java.util.Map;
             @Target(ElementType.TYPE_USE) @interface Mark {{}}
             class Example {{ void accept({parameter} entry) {{}} }}"
        );
        compile(
            &[SourceFile {
                file_name: "Example.java",
                text: &source.encode_utf16().collect::<Vec<_>>(),
            }],
            release,
            &platform,
        )
    };
    let output = emit("Map<String, String>.@Mark Entry<String, Integer>").unwrap();
    let example = output.iter().find(|c| c.internal_name == "Example").unwrap();
    let file = ClassFile::read(&example.bytes, release, false).unwrap();
    let method = file.methods.iter().find(|m| m.name == "accept").unwrap();
    assert_eq!(method.descriptor, "(Ljava/util/Map$Entry;)V");
    assert_eq!(
        method.signature.as_deref(),
        Some("(Ljava/util/Map$Entry<Ljava/lang/String;Ljava/lang/Integer;>;)V")
    );
    for invalid in [
        "Map<String, String>.Entry<String, Integer>",
        "Map<String, String>.@Mark Entry",
        "Map<String>.@Mark Entry<String, Integer>",
        "Map<String, String>.@Mark Entry<Integer>",
    ] {
        assert!(emit(invalid).is_err(), "{invalid}");
    }
}

#[test]
fn generic_method_annotations_after_type_parameters_use_their_declared_targets() {
    use crate::java::classfile::TypeAnnotationTarget;
    let release = JavaVersion::Java25;
    let platform = ClassPath::with_platform(release);
    let source = r#"import java.lang.annotation.*;
        @Retention(RetentionPolicy.RUNTIME) @interface Decl {}
        @Retention(RetentionPolicy.RUNTIME) @Target(ElementType.TYPE_USE) @interface Use {}
        @Retention(RetentionPolicy.RUNTIME)
        @Target({ElementType.TYPE_USE, ElementType.METHOD}) @interface Both {}
        class Example {
            <T> @Use @Decl String after(T x) { return null; }
            @Decl <T> @Use String split(T x) { return null; }
            <T> @Both String dual(T x) { return null; }
            <T> @Decl String plain(T x) { return null; }
        }"#;
    let check = |text: &str| {
        compile(
            &[SourceFile {
                file_name: "Example.java",
                text: &text.encode_utf16().collect::<Vec<_>>(),
            }],
            release,
            &platform,
        )
    };
    let output = check(source).unwrap();
    let example = output.iter().find(|c| c.internal_name == "Example").unwrap();
    let file = ClassFile::read(&example.bytes, release, false).unwrap();
    for name in ["after", "split", "dual", "plain"] {
        let method = file.methods.iter().find(|m| m.name == name).unwrap();
        let declared = file.runtime_member_annotations(name, &method.descriptor, false).unwrap();
        assert_eq!(declared.len(), 1);
        assert_eq!(declared[0].descriptor, if name == "dual" { "LBoth;" } else { "LDecl;" });
        let uses = file.type_annotations(method.visible_type_annotations.as_deref()).unwrap();
        if name == "plain" {
            assert!(uses.is_empty());
        } else {
            assert_eq!(uses.len(), 1);
            assert_eq!(uses[0].target, TypeAnnotationTarget::Return);
            assert_eq!(uses[0].annotation.descriptor, if name == "dual" { "LBoth;" } else { "LUse;" });
        }
    }
    assert!(check(&source.replace("@Decl <T> @Use", "@Decl <T> @Decl")).is_err());
    assert!(check(&source.replace("String plain", "String @Decl [] plain")).is_err());
}

#[test]
fn annotation_element_constants_validate_nested_cast_annotations() {
    use crate::java::classfile::AnnotationValue;
    let release = JavaVersion::Java25;
    let platform = ClassPath::with_platform(release);
    let source = r#"import java.lang.annotation.*;
        class Example {
            @Target(ElementType.TYPE_USE) @interface Inner {}
            @Retention(RetentionPolicy.RUNTIME)
            @Target(ElementType.TYPE_USE) @interface Outer { int i(); float f(); }
            @Outer(i = (@Inner() int) 2.5, f = (@Inner() float) 2.5) int field;
            int run(double value) {
                int[][] arr = new int[2] @Outer(i = (@Inner int) 1.2, f = 3f) [3];
                return (@Outer(i = (@Inner int) 2.5, f = (@Inner float) 2.5) int) value;
            }
        }"#;
    let check = |text: &str| {
        compile(
            &[SourceFile {
                file_name: "Example.java",
                text: &text.encode_utf16().collect::<Vec<_>>(),
            }],
            release,
            &platform,
        )
    };
    let output = check(source).unwrap();
    let example = output.iter().find(|c| c.internal_name == "Example").unwrap();
    let file = ClassFile::read(&example.bytes, release, false).unwrap();
    let annotations = file.type_annotations(file.fields[0].visible_type_annotations.as_deref()).unwrap();
    assert_eq!(annotations.len(), 1);
    let annotation = &annotations[0].annotation;
    assert_eq!(annotation.descriptor, "LExample$Outer;");
    assert!(matches!(annotation.elements["i"], AnnotationValue::Integer(2)));
    assert!(matches!(annotation.elements["f"], AnnotationValue::Float(bits) if bits == 2.5f32.to_bits()));
    assert!(check(&source.replacen("TYPE_USE", "FIELD", 1)).is_err());
    assert!(check(&source.replace("@Inner()", "@Inner @Inner")).is_err());
    assert!(check(&source.replace("@Inner()", "@Inner(5)")).is_err());
}

#[test]
fn emits_type_annotations_in_code_attributes() {
    let declarations = r#"
        import java.io.ByteArrayInputStream;
        import java.lang.annotation.*;
        @Retention(RetentionPolicy.RUNTIME)
        @Target(ElementType.TYPE_USE) @interface Mark { int value(); }
        @Target(ElementType.TYPE_USE) @interface ClassOnly {}
        @Target(ElementType.LOCAL_VARIABLE) @interface LocalOnly {}
    "#;
    let source = format!(
        r#"{declarations}
        class Example {{
            static int run(Object o, boolean test) {{
                final int tag = 1;
                @LocalOnly @Mark(tag) Object local;
                if (test) local = (@Mark(2) String) o;
                else local = new @Mark(3) Example();
                try {{
                    if (local instanceof @Mark(4) String)
                        return new @Mark(5) int @Mark(6) [] {{1}}.length;
                    return 0;
                }} catch (@Mark(7) IllegalArgumentException | @Mark(8) NullPointerException ex) {{
                    return -1;
                }}
            }}
            static int loop(int[] values) {{
                int result = 0;
                for (@ClassOnly int value : values) result += value;
                return result;
            }}
            static void resource() throws java.io.IOException {{
                try (@Mark(9) ByteArrayInputStream in = new ByteArrayInputStream(new byte[] {{1}}, 0, 1)) {{}}
            }}
        }}
    "#
    );
    let release = JavaVersion::Java25;
    let compile = |text: &str| {
        super::compile(
            &[SourceFile {
                file_name: "Example.java",
                text: &text.encode_utf16().collect::<Vec<_>>(),
            }],
            release,
            &ClassPath::with_platform(release),
        )
    };
    let outputs = compile(&source).unwrap();
    let class = outputs
        .iter()
        .find(|output| output.internal_name == "Example")
        .unwrap();
    for attribute in [
        b"RuntimeVisibleTypeAnnotations".as_slice(),
        b"RuntimeInvisibleTypeAnnotations",
    ] {
        assert!(
            class
                .bytes
                .windows(attribute.len())
                .any(|window| window == attribute)
        );
    }
    ClassFile::read(&class.bytes, release, false).unwrap();
    let invalid =
        format!("{declarations} class Example {{ void run() {{ @Mark(1) var value = 0; }} }}");
    assert!(compile(&invalid).is_err());
}

#[test]
fn method_handle_invocations_use_call_site_descriptors() {
    let source = r#"
        import java.lang.invoke.MethodHandle;
        class Example {
            static void test(MethodHandle handle) throws Throwable {
                handle.invokeExact("test", 42);
                Object a = handle.invoke((Object) 42, (String) null);
                Object b = handle.invoke(null, 1L);
                Object c = (int) (handle.invokeExact());
                String s = (String) handle.invokeExact(42);
                Object d = handle.invokeWithArguments("test", 42);
            }
        }
    "#;
    let release = JavaVersion::Java25;
    let classes = compile(
        &[SourceFile {
            file_name: "Example.java",
            text: &source.encode_utf16().collect::<Vec<_>>(),
        }],
        release,
        &ClassPath::with_platform(release),
    ).unwrap();
    let class = ClassFile::read(&classes[0].bytes, release, false).unwrap();
    let method = class.methods.iter().find(|m| m.name == "test").unwrap();
    let calls = method.code.as_ref().unwrap().bytes.windows(3)
        .filter(|bytes| bytes[0] == 0xb6)
        .map(|bytes| class.method_ref(u16::from_be_bytes([bytes[1], bytes[2]])).unwrap().0)
        .filter(|method| method.class == "java/lang/invoke/MethodHandle")
        .map(|method| method.descriptor)
        .collect::<Vec<_>>();
    assert_eq!(calls, [
        "(Ljava/lang/String;I)V",
        "(Ljava/lang/Object;Ljava/lang/String;)Ljava/lang/Object;",
        "(Ljava/lang/Void;J)Ljava/lang/Object;",
        "()I",
        "(I)Ljava/lang/String;",
        "([Ljava/lang/Object;)Ljava/lang/Object;",
    ]);
}

#[test]
fn casts_allow_boxing_followed_by_reference_widening() {
    for target in ["Integer", "Number", "Object", "java.io.Serializable"] {
        compile_inference_example(&format!(
            "class Example {{ static Object f(int n) {{ return ({target}) n; }} }}"
        )).unwrap();
    }
    for target in ["Long", "String", "Object[]"] {
        assert!(compile_inference_example(&format!(
            "class Example {{ static Object f(int n) {{ return ({target}) n; }} }}"
        )).is_err());
    }
}

#[test]
fn emits_intersection_casts_and_validates_their_bounds() {
    let definitions = r#"
        import java.lang.annotation.*;
        @Retention(RetentionPolicy.RUNTIME)
        @Target(ElementType.TYPE_USE) @interface RuntimeUse {}
        @Target(ElementType.TYPE_USE) @interface ClassUse {}
        interface Left { int a(); }
        interface Right { int b(); }
        interface Marker {}
        interface Generic<T> {}
        interface Strings extends Generic<String> {}
        interface Numbers extends Generic<Integer> {}
        interface DefaultA { default void work() {} }
        interface DefaultB { default void work() {} }
    "#;
    let release = JavaVersion::Java25;
    let compile = |body: &str| {
        let source = format!("{definitions} class Example {{ {body} }}");
        super::compile(
            &[SourceFile {
                file_name: "Example.java",
                text: &source.encode_utf16().collect::<Vec<_>>(),
            }],
            release,
            &ClassPath::with_platform(release),
        )
    };
    compile(
        r#"
        static class Base { int n() { return 1; } }
        abstract static class A extends Base implements Left, Right {}
        abstract static class B extends Base implements Left, Right {}
        static <T> T pick(T a, T b) { return a; }
        static class Holder<T extends Base & Right> {
            T item;
            int sum() { return item.n() + item.b(); }
        }
        int use(A a, B b) {
            return pick(a, b).n() + pick(a, b).a() + pick(a, b).b();
        }
    "#,
    )
    .unwrap();
    let output = compile(
        r#"
        static int cast(Object value) {
            var both = (@RuntimeUse Left & @ClassUse Right) value;
            return both.b();
        }
        static Left function() { return (Left & Marker) () -> 7; }
    "#,
    )
    .unwrap();
    let class = output
        .iter()
        .find(|item| item.internal_name == "Example")
        .unwrap();
    for attribute in [
        b"RuntimeVisibleTypeAnnotations".as_slice(),
        b"RuntimeInvisibleTypeAnnotations",
    ] {
        assert!(
            class
                .bytes
                .windows(attribute.len())
                .any(|window| window == attribute)
        );
    }
    let file = ClassFile::read(&class.bytes, release, false).unwrap();
    let function = file
        .methods
        .iter()
        .find(|method| method.name == "function")
        .unwrap();
    let bytes = &function.code.as_ref().unwrap().bytes;
    let [0xba, high, low, ..] = bytes[..] else {
        panic!("expected a functional object factory");
    };
    let call = file.dynamic_call(u16::from_be_bytes([high, low])).unwrap();
    assert_eq!(call.bootstrap.name, "altMetafactory");
    assert_eq!(file.class_ref(call.arguments[5]).unwrap(), "Marker");

    for (bounds, diagnostic) in [
        ("Left & Left", "duplicate erased intersection bound"),
        ("Left & String", "must be an interface"),
        (
            "int[] & Marker",
            "intersection casts require a class or interface",
        ),
        ("Strings & Numbers", "incompatible parameterizations"),
        ("DefaultA & DefaultB", "conflicting defaults"),
    ] {
        let error = compile(&format!(
            "static Object reject(Object value) {{ return ({bounds}) value; }}"
        ))
        .unwrap_err();
        assert!(format!("{error:#}").contains(diagnostic), "{error:#}");
    }
}

#[test]
fn preserves_annotations_on_explicit_type_arguments_and_reference_qualifiers() {
    let source = r#"
        import java.lang.annotation.*;
        @Retention(RetentionPolicy.RUNTIME)
        @Target(ElementType.TYPE_USE) @interface Mark {}
        @Target(ElementType.TYPE_USE) @interface ClassOnly {}

        class Example {
            interface Text { String apply(String value); }
            interface Factory { Item create(String value); }
            static class Item {
                <T> Item(T value) {}
            }
            static class Derived extends Item {
                <T> Derived(T value) { <@Mark T>super(value); }
                Derived() { <@ClassOnly String>this("x"); }
            }

            static <T> T id(T value) { return value; }
            <T> T echo(T value) { return value; }
            static String invoke(boolean flag) {
                return flag ? Example.<@Mark String>id("x") : Example.<@ClassOnly String>id("y");
            }
            static Text reference() { return @ClassOnly Example::<@Mark String>id; }
            static Factory factory() { return @Mark Item::<@ClassOnly String>new; }
            static Item create() { return new <@Mark String> @ClassOnly Item("z"); }
            static String platformInterface(Example receiver) {
                java.util.function.BiFunction<Example, String, String> call =
                    @Mark Example::<@ClassOnly String>echo;
                return call.apply(receiver, "value");
            }
        }
    "#;
    let text: Vec<_> = source.encode_utf16().collect();
    for release in [JavaVersion::Java8, JavaVersion::Java25] {
        let outputs = super::compile(
            &[SourceFile {
                file_name: "Example.java",
                text: &text,
            }],
            release,
            &ClassPath::with_platform(release),
        )
        .unwrap();
        for name in ["Example", "Example$Derived"] {
            let class = outputs
                .iter()
                .find(|output| output.internal_name == name)
                .unwrap();
            for attribute in [
                b"RuntimeVisibleTypeAnnotations".as_slice(),
                b"RuntimeInvisibleTypeAnnotations",
            ] {
                assert!(
                    class
                        .bytes
                        .windows(attribute.len())
                        .any(|window| window == attribute)
                );
            }
            ClassFile::read(&class.bytes, release, false).unwrap();
        }
    }
}

#[test]
fn emits_annotation_interfaces_and_binds_uses_before_their_declarations() {
    use crate::java::classfile::{ANNOTATION, AnnotationValue};

    let usage = r#"
        package app;
        import demo.Preference;
        @Preference("app") class Probe {}
    "#;
    let definitions = r#"
        package demo;
        import java.lang.annotation.Retention;
        import java.lang.annotation.Target;
        import static java.lang.annotation.RetentionPolicy.RUNTIME;
        import static java.lang.annotation.ElementType.ANNOTATION_TYPE;
        import static java.lang.annotation.ElementType.TYPE;

        @Retention(RUNTIME) @Target(ANNOTATION_TYPE) @Marker
        @interface Marker {}

        @Marker @Retention(RUNTIME) @Target(TYPE)
        public @interface Preference {
            String BASE = "base";
            String value();
            String title() default BASE + "-title";
            byte[] counts() default 7;
            Class<? extends Number> type() default int.class;
            Mode mode() default Mode.LIGHT;
            Note[] notes() default @Note("nested");
            @interface Note { String value(); }
            enum Mode { LIGHT, DARK }
        }
    "#;
    let compile_batch = |usage: &str, definitions: &str, release: JavaVersion| {
        super::compile(
            &[
                SourceFile {
                    file_name: "Probe.java",
                    text: &usage.encode_utf16().collect::<Vec<_>>(),
                },
                SourceFile {
                    file_name: "Preference.java",
                    text: &definitions.encode_utf16().collect::<Vec<_>>(),
                },
            ],
            release,
            &ClassPath::with_platform(release),
        )
    };
    for release in [JavaVersion::Java8, JavaVersion::Java25] {
        let output = compile_batch(usage, definitions, release).unwrap();
        let read = |name| {
            let output = output
                .iter()
                .find(|output| output.internal_name == name)
                .unwrap();
            ClassFile::read(&output.bytes, release, false).unwrap()
        };
        let preference = read("demo/Preference");
        assert_eq!(
            preference.access & (ANNOTATION | INTERFACE | ABSTRACT),
            ANNOTATION | INTERFACE | ABSTRACT
        );
        assert_eq!(preference.interfaces, ["java/lang/annotation/Annotation"]);
        assert!(
            preference
                .methods
                .iter()
                .all(|element| element.code.is_none())
        );
        let method = |name| {
            preference
                .methods
                .iter()
                .find(|method| method.name == name)
                .unwrap()
        };
        let value = |name| preference.annotation_default(method(name)).unwrap();
        assert!(value("value").is_none());
        assert!(
            matches!(value("title"), Some(AnnotationValue::String(units)) if String::from_utf16_lossy(&units) == "base-title")
        );
        assert!(
            matches!(value("counts"), Some(AnnotationValue::Array(values))
            if matches!(values.as_slice(), [AnnotationValue::Narrow(b'B', 7)]))
        );
        assert_eq!(
            method("type").signature.as_deref(),
            Some("()Ljava/lang/Class<+Ljava/lang/Number;>;")
        );
        assert!(
            matches!(value("type"), Some(AnnotationValue::Class(descriptor)) if descriptor == "I")
        );
        assert!(
            matches!(value("mode"), Some(AnnotationValue::Enum { descriptor, name })
            if descriptor == "Ldemo/Preference$Mode;" && name == "LIGHT")
        );
        assert!(
            matches!(value("notes"), Some(AnnotationValue::Array(values))
            if matches!(values.as_slice(), [AnnotationValue::Annotation(note)] if note.descriptor == "Ldemo/Preference$Note;"))
        );
        let probe = read("app/Probe").runtime_annotations(|_| true).unwrap();
        assert_eq!(probe.len(), 1);
        assert_eq!(probe[0].descriptor, "Ldemo/Preference;");
        assert!(
            matches!(probe[0].elements.get("value"), Some(AnnotationValue::String(units)) if String::from_utf16_lossy(units) == "app")
        );
        let marker = read("demo/Marker").runtime_annotations(|_| true).unwrap();
        assert!(
            marker
                .iter()
                .any(|annotation| annotation.descriptor == "Ldemo/Marker;")
        );
    }

    let release = JavaVersion::Java25;
    for (from, replacement) in [
        ("counts() default 7", "counts() default 800"),
        ("type() default int.class", "type() default String.class"),
        ("String value();", "Object value();"),
        ("String value();", "int[][] value();"),
        ("String value();", "String toString();"),
        ("String value();", "String value(); int value();"),
        ("String value();", "Preference value();"),
    ] {
        assert!(
            compile_batch(usage, &definitions.replace(from, replacement), release).is_err(),
            "{replacement}"
        );
    }
    assert!(
        compile_batch(
            &usage.replace(r#"@Preference("app")"#, "@Preference"),
            definitions,
            release
        )
        .is_err()
    );
    assert!(
        compile_batch(
            &usage.replace(
                r#"@Preference("app")"#,
                r#"@Preference(value="app", type=String.class)"#
            ),
            definitions,
            release
        )
        .is_err()
    );
    assert!(
        compile_batch(
            r#"package app; class Generic<T extends Number> {
                @demo.Preference(value="app", type=T.class) class Probe {}
            }"#,
            definitions,
            release
        )
        .unwrap_err()
        .to_string()
        .contains("class literals cannot name type variables")
    );
    assert!(
        compile_demo(
            "@interface One { Two[] next(); } @interface Two { One next(); }",
            release
        )
        .is_err()
    );
}

#[test]
fn packs_repeatable_annotations_in_source_order_at_each_declaration() {
    use crate::java::classfile::{AnnotationValue, RuntimeAnnotation};

    let source = r#"
        import java.lang.annotation.*;
        @Retention(RetentionPolicy.RUNTIME) @Inherited @Documented @Repeatable(Tags.class)
        @interface Tag { int value(); }
        @Retention(RetentionPolicy.RUNTIME) @Inherited @Documented
        @interface Tags { Tag[] value(); String label() default "group"; }
        @Retention(RetentionPolicy.SOURCE) @Repeatable(Stored.class)
        @interface Temporary { int value(); }
        @Retention(RetentionPolicy.RUNTIME)
        @interface Stored { Temporary[] value(); }
        @Tag(1) @Deprecated @Tag(2)
        class Example {
            @Tag(3) @Tag(4) int field;
            @Tag(5) @Tag(6) Example() {}
            @Tag(7) @Tag(8) void run(@Tag(9) @Tag(10) int n) {}
        }
        @Tag(11) @Tags({@Tag(12)}) class Explicit {}
        @Temporary(13) @Temporary(14) class Longer {}
    "#;
    let release = JavaVersion::Java25;
    let classpath = ClassPath::with_platform(release);
    let output = super::compile(
        &[SourceFile {
            file_name: "Example.java",
            text: &source.encode_utf16().collect::<Vec<_>>(),
        }],
        release,
        &classpath,
    )
    .unwrap();
    let read = |name| {
        let item = output
            .iter()
            .find(|item| item.internal_name == name)
            .unwrap();
        ClassFile::read(&item.bytes, release, false).unwrap()
    };
    let values = |annotation: &RuntimeAnnotation, container, base, expected: &[i32]| {
        assert_eq!(annotation.descriptor, container);
        let AnnotationValue::Array(elements) = &annotation.elements["value"] else {
            panic!("annotation container must have an array value");
        };
        assert_eq!(elements.len(), expected.len());
        for (element, &expected) in elements.iter().zip(expected) {
            let AnnotationValue::Annotation(element) = element else {
                panic!("container element must be an annotation");
            };
            assert_eq!(element.descriptor, base);
            assert!(
                matches!(element.elements["value"], AnnotationValue::Integer(value) if value == expected)
            );
        }
    };
    let tag_values = |annotation: &RuntimeAnnotation, expected: &[i32]| {
        values(annotation, "LTags;", "LTag;", expected)
    };
    let example = read("Example");
    let annotations = example.runtime_annotations(|_| true).unwrap();
    assert_eq!(annotations.len(), 2);
    tag_values(&annotations[0], &[1, 2]);
    assert_eq!(annotations[1].descriptor, "Ljava/lang/Deprecated;");
    for (name, descriptor, field, expected) in [
        ("field", "I", true, [3, 4]),
        ("<init>", "()V", false, [5, 6]),
        ("run", "(I)V", false, [7, 8]),
    ] {
        let annotations = example
            .runtime_member_annotations(name, descriptor, field)
            .unwrap();
        assert_eq!(annotations.len(), 1);
        tag_values(&annotations[0], &expected);
    }
    let parameters = example
        .runtime_parameter_annotations("run", "(I)V")
        .unwrap()
        .unwrap();
    assert_eq!(parameters[0].len(), 1);
    tag_values(&parameters[0][0], &[9, 10]);
    let explicit = read("Explicit").runtime_annotations(|_| true).unwrap();
    assert_eq!(explicit.len(), 2);
    assert_eq!(explicit[0].descriptor, "LTag;");
    tag_values(&explicit[1], &[12]);
    let longer = read("Longer").runtime_annotations(|_| true).unwrap();
    assert_eq!(longer.len(), 1);
    values(&longer[0], "LStored;", "LTemporary;", &[13, 14]);
}

#[test]
fn validates_repeatable_containers_and_rejects_conflicting_uses() {
    let definitions = r#"
        import java.lang.annotation.*;
        @Documented @Inherited @Retention(RetentionPolicy.RUNTIME) @Target(ElementType.TYPE)
        @Repeatable(Tags.class) @interface Tag {}
        @Documented @Inherited @Retention(RetentionPolicy.RUNTIME) @Target(ElementType.TYPE)
        @Repeatable(Groups.class) @interface Tags { Tag[] value(); int extra() default 0; }
        @Documented @Inherited @Retention(RetentionPolicy.RUNTIME) @Target(ElementType.TYPE)
        @interface Groups { Tags[] value(); }
    "#;
    let compile = |source: &str| {
        let release = JavaVersion::Java25;
        super::compile(
            &[SourceFile {
                file_name: "Example.java",
                text: &source.encode_utf16().collect::<Vec<_>>(),
            }],
            release,
            &ClassPath::with_platform(release),
        )
    };
    compile(definitions).unwrap();
    for (from, to, diagnostic) in [
        ("Tag[] value()", "String[] value()", "must return Tag[]"),
        (
            "int extra() default 0",
            "int extra()",
            "requires a default value",
        ),
        (
            "@Repeatable(Tags.class) @interface Tag",
            "@Repeatable(Tag.class) @interface Tag",
            "cannot be its own",
        ),
        (
            "@Documented @Inherited @Retention(RetentionPolicy.RUNTIME) @Target(ElementType.TYPE)\n        @Repeatable(Groups.class)",
            "@Documented @Inherited @Target(ElementType.TYPE) @Repeatable(Groups.class)",
            "shorter retention",
        ),
        (
            "@Documented @Inherited @Retention(RetentionPolicy.RUNTIME) @Target(ElementType.TYPE)\n        @Repeatable(Groups.class)",
            "@Inherited @Retention(RetentionPolicy.RUNTIME) @Target(ElementType.TYPE) @Repeatable(Groups.class)",
            "requires @Documented",
        ),
        (
            "@Documented @Inherited @Retention(RetentionPolicy.RUNTIME) @Target(ElementType.TYPE)\n        @Repeatable(Groups.class)",
            "@Documented @Retention(RetentionPolicy.RUNTIME) @Target(ElementType.TYPE) @Repeatable(Groups.class)",
            "requires @Inherited",
        ),
        (
            "@Target(ElementType.TYPE)\n        @Repeatable(Groups.class)",
            "@Target(ElementType.FIELD) @Repeatable(Groups.class)",
            "target FIELD",
        ),
    ] {
        let error = compile(&definitions.replace(from, to)).unwrap_err();
        assert!(error.to_string().contains(diagnostic), "{error}");
    }
    for usage in [
        "@Tag @Tag @Tags({@Tag}) class Example {}",
        "@Tag @Tags({@Tag}) @Tags({@Tag}) class Example {}",
        "@Deprecated @Deprecated class Example {}",
    ] {
        assert!(
            compile(&format!("{definitions}{usage}")).is_err(),
            "{usage}"
        );
    }
    let restricted = definitions.replace(
        "@Documented @Inherited @Retention(RetentionPolicy.RUNTIME) @Target(ElementType.TYPE)\n        @Repeatable(Groups.class) @interface Tags",
        "@Documented @Inherited @Retention(RetentionPolicy.RUNTIME) @Target(ElementType.ANNOTATION_TYPE) @interface Tags",
    );
    assert!(compile(&format!("{restricted}@Tag @Tag @interface Example {{}}")).is_ok());
    assert!(
        compile(&format!("{restricted}@Tag @Tag class Example {{}}"))
            .unwrap_err()
            .to_string()
            .contains("cannot annotate a type declaration")
    );

    let library = r#"
        package lib;
        @java.lang.annotation.Repeatable(PrivateContainer.class)
        public @interface PublicTag {}
        @interface PrivateContainer { PublicTag[] value(); }
    "#;
    let apply_from_other_package = |annotations| {
        let usage = format!("package app; {annotations} class Example {{}}");
        let release = JavaVersion::Java25;
        super::compile(
            &[
                SourceFile {
                    file_name: "Example.java",
                    text: &usage.encode_utf16().collect::<Vec<_>>(),
                },
                SourceFile {
                    file_name: "PublicTag.java",
                    text: &library.encode_utf16().collect::<Vec<_>>(),
                },
            ],
            release,
            &ClassPath::with_platform(release),
        )
    };
    apply_from_other_package("@lib.PublicTag").unwrap();
    assert!(
        apply_from_other_package("@lib.PublicTag @lib.PublicTag")
            .unwrap_err()
            .to_string()
            .contains("annotation container lib.PrivateContainer is inaccessible")
    );
}

#[test]
fn emits_servlet_declaration_annotations_with_validated_element_values() {
    use crate::java::classfile::AnnotationValue;

    let source = r#"
        import jakarta.servlet.annotation.*;
        import static jakarta.servlet.DispatcherType.FORWARD;
        import static jakarta.servlet.annotation.ServletSecurity.EmptyRoleSemantic.DENY;
        @WebServlet(value = "/pr" + "obe", initParams = @WebInitParam(name = "tag", value = "\0"))
        @WebFilter(urlPatterns = { "/probe", "/second" }, dispatcherTypes = FORWARD)
        @HandlesTypes({ String.class, int[].class })
        @ServletSecurity(@HttpConstraint(DENY))
        @MultipartConfig(maxFileSize = 100)
        @SuppressWarnings("unused")
        public class Example {
            static WebServlet read() { return Example.class.getAnnotation(WebServlet.class); }
            static WebServlet[] readAll() { return Example.class.getAnnotationsByType(WebServlet.class); }
            static WebServlet readType(java.lang.reflect.AnnotatedType type) {
                return type.getAnnotation(WebServlet.class);
            }
        }
    "#;
    let release = JavaVersion::Java25;
    let platform = ClassPath::with_platform(release);
    let emit = |text: &str| {
        compile(
            &[SourceFile {
                file_name: "Example.java",
                text: &text.encode_utf16().collect::<Vec<_>>(),
            }],
            release,
            &platform,
        )
    };
    let classes = emit(source).unwrap();
    let file = ClassFile::read(&classes[0].bytes, release, false).unwrap();
    let annotations = file.runtime_annotations(|_| true).unwrap();
    assert_eq!(annotations.len(), 5);
    let element = |annotation, name| {
        annotations
            .iter()
            .find(|value| value.descriptor == format!("Ljakarta/servlet/annotation/{annotation};"))
            .unwrap()
            .elements
            .get(name)
            .unwrap()
    };
    assert!(
        matches!(element("WebServlet", "value"), AnnotationValue::Array(values)
        if matches!(values.as_slice(), [AnnotationValue::String(path)] if path == &"/probe".encode_utf16().collect::<Vec<_>>()))
    );
    assert!(
        matches!(element("WebServlet", "initParams"), AnnotationValue::Array(values)
        if matches!(values.as_slice(), [AnnotationValue::Annotation(init)]
            if matches!(&init.elements["value"], AnnotationValue::String(value) if value == &[0])))
    );
    assert!(
        matches!(element("WebFilter", "dispatcherTypes"), AnnotationValue::Array(values)
        if matches!(values.as_slice(), [AnnotationValue::Enum { name, .. }] if name == "FORWARD"))
    );
    assert!(
        matches!(element("HandlesTypes", "value"), AnnotationValue::Array(values)
        if matches!(values.as_slice(), [AnnotationValue::Class(string), AnnotationValue::Class(ints)]
            if string == "Ljava/lang/String;" && ints == "[I"))
    );
    assert!(matches!(
        element("MultipartConfig", "maxFileSize"),
        AnnotationValue::Long(100)
    ));

    for (from, to) in [
        ("name = \"tag\", ", ""),
        ("dispatcherTypes = FORWARD", "dispatcherTypes = \"FORWARD\""),
        ("maxFileSize = 100", "maxFileSize = 100, maxFileSize = 200"),
        ("@SuppressWarnings(\"unused\")", "@Override"),
    ] {
        assert!(emit(&source.replace(from, to)).is_err(), "{to}");
    }
}

#[test]
fn validates_overrides_and_retains_member_and_parameter_annotations() {
    let source = r#"
        interface Reader<T> { T read(T text); }
        interface Equality { @Override boolean equals(Object other); }
        interface Left {}
        interface Right {}
        class Base {
            <T extends Number> T identity(T value) { return value; }
            <T extends Left & Right> T both(T value) { return value; }
        }
        class Example extends Base implements Reader<String> {
            @Deprecated int value, previous;
            @Deprecated Example(@Deprecated int state) { value = state; }
            @Override public <R extends Number> R identity(R value) { return value; }
            @Override public <R extends Right & Left> R both(R value) { return value; }
            @Override @Deprecated public String read(@Deprecated final String text) { return text; }
            @SafeVarargs static <T> int count(T... values) { return values.length; }
            class Nested { Nested(@Deprecated int state) {} }
            enum State { @Deprecated ON(1); State(@Deprecated int flag) {} }
        }
    "#;
    let compile = |source: &str, release| {
        super::compile(
            &[SourceFile {
                file_name: "Example.java",
                text: &source.encode_utf16().collect::<Vec<_>>(),
            }],
            release,
            &ClassPath::with_platform(release),
        )
    };
    let deprecated = |annotations: &[crate::java::classfile::RuntimeAnnotation]| {
        assert_eq!(annotations.len(), 1);
        assert_eq!(annotations[0].descriptor, "Ljava/lang/Deprecated;");
    };
    for release in [JavaVersion::Java8, JavaVersion::Java25] {
        let outputs = compile(source, release).unwrap();
        let read = |name| {
            let output = outputs
                .iter()
                .find(|class| class.internal_name == name)
                .unwrap();
            ClassFile::read(&output.bytes, release, false).unwrap()
        };
        let example = read("Example");
        let bridge = example
            .methods
            .iter()
            .find(|method| method.name == "both" && method.descriptor == "(LLeft;)LLeft;")
            .unwrap();
        assert_ne!(bridge.access & crate::java::classfile::BRIDGE, 0);
        assert!(matches!(
            bridge.code.as_ref().unwrap().bytes.as_slice(),
            [.., 0xc0, _, _, 0xb0]
        ));
        for field in ["value", "previous"] {
            deprecated(
                &example
                    .runtime_member_annotations(field, "I", true)
                    .unwrap(),
            );
        }
        deprecated(
            &example
                .runtime_member_annotations("<init>", "(I)V", false)
                .unwrap(),
        );
        for (file, method, descriptor) in [
            (&example, "read", "(Ljava/lang/String;)Ljava/lang/String;"),
            (&example, "read", "(Ljava/lang/Object;)Ljava/lang/Object;"),
            (&example, "<init>", "(I)V"),
            (&read("Example$Nested"), "<init>", "(LExample;I)V"),
            (&read("Example$State"), "<init>", "(Ljava/lang/String;II)V"),
        ] {
            let parameters = file
                .runtime_parameter_annotations(method, descriptor)
                .unwrap()
                .unwrap();
            assert_eq!(parameters.len(), 1);
            deprecated(&parameters[0]);
            if method == "read" {
                deprecated(
                    &file
                        .runtime_member_annotations(method, descriptor, false)
                        .unwrap(),
                );
            }
        }
        deprecated(
            &read("Example$State")
                .runtime_member_annotations("ON", "LExample$State;", true)
                .unwrap(),
        );
    }

    for (from, to) in [
        (
            "@Override public <R extends Number>",
            "@Override public <R extends Object>",
        ),
        (
            "@Override @Deprecated public String read",
            "@Override public static String read",
        ),
        (
            "@SafeVarargs static <T> int count",
            "@SafeVarargs <T> int count",
        ),
        ("count(T... values)", "count(T[] values)"),
        (
            "@Deprecated int value, previous",
            "@Override int value, previous",
        ),
    ] {
        assert!(
            compile(&source.replace(from, to), JavaVersion::Java25).is_err(),
            "{to}"
        );
    }
    let private = source.replace("@SafeVarargs static", "@SafeVarargs private");
    assert!(compile(&private, JavaVersion::Java25).is_ok());
    assert!(compile(&private, JavaVersion::Java8).is_err());
}

#[test]
fn folds_string_constants_and_links_dynamic_concatenation_by_release() {
    let source: Vec<_> = "class Example {
        static String constant() { return (String)\"b\" + (false ? 'a' : 65) + 0x1.4p1f; }
        static String decimal() { return \"value=\" + 1e23; }
        static String dynamic(long n, Object o, boolean b) { return n + \":\" + o + (b ? n : 0L); }
        static String update(String[] array, int i, boolean b) { return array[i] += b ? \"x\" : \"y\"; }
    }".encode_utf16().collect();
    for release in [JavaVersion::Java8, JavaVersion::Java11, JavaVersion::Java25] {
        let classes = compile(
            &[SourceFile {
                file_name: "Example.java",
                text: &source,
            }],
            release,
            &ClassPath::with_platform(release),
        )
        .unwrap();
        let class = ClassFile::read(&classes[0].bytes, release, false).unwrap();
        let bytes = |name| {
            &class
                .methods
                .iter()
                .find(|method| method.name == name)
                .unwrap()
                .code
                .as_ref()
                .unwrap()
                .bytes
        };
        let decimal = if release <= JavaVersion::Java17 {
            "value=9.999999999999999E22"
        } else {
            "value=1.0E23"
        };
        for (method, expected) in [("constant", "bA2.5"), ("decimal", decimal)] {
            let [0x13, high, low, 0xb0] = bytes(method).as_slice() else {
                panic!("a constant concatenation must load the interned result");
            };
            assert!(
                matches!(class.literal(u16::from_be_bytes([*high, *low])).unwrap(),
                crate::java::classfile::Literal::String(units) if units == expected.encode_utf16().collect::<Vec<_>>())
            );
        }
        let dynamic = bytes("dynamic");
        if release == JavaVersion::Java8 {
            assert_eq!(dynamic[..3], [0x16, 0, 0xbb]); // Load the long operand, then allocate a builder.
            assert!(
                !dynamic
                    .windows(5)
                    .any(|code| matches!(code, [0xba, _, _, 0, 0]))
            );
        } else {
            let [0xba, high, low, 0, 0, 0xb0] = &dynamic[dynamic.len() - 6..] else {
                panic!("a left-associated sequence must end in one invokedynamic");
            };
            let site = class
                .dynamic_call(u16::from_be_bytes([*high, *low]))
                .unwrap();
            assert_eq!(site.bootstrap.class, "java/lang/invoke/StringConcatFactory");
            assert_eq!(
                site.descriptor,
                "(JLjava/lang/String;Ljava/lang/String;J)Ljava/lang/String;"
            );
        }
        assert_eq!(bytes("update")[bytes("update").len() - 2..], [0x53, 0xb0]);
    }
}

#[test]
fn emits_java25_compact_units_with_a_launchable_main() {
    let release = JavaVersion::Java25;
    let platform = ClassPath::with_platform(release);
    let compile_compact = |source: &str| {
        compile(
            &[SourceFile {
                file_name: "Example.java",
                text: &source.encode_utf16().collect::<Vec<_>>(),
            }],
            release,
            &platform,
        )
    };
    let source = "
        int count = 40;
        static class Helper { static int increment(int value) { return value + 2; } }
        void main() { count = Helper.increment(count); }
    ";
    let classes = compile_compact(source).unwrap();
    let example = ClassFile::read(&classes[0].bytes, release, false).unwrap();
    assert_eq!(example.name, "Example");
    assert_eq!(example.access & (PUBLIC | FINAL), FINAL);
    assert_eq!(example.super_class.as_deref(), Some("java/lang/Object"));
    assert_eq!(example.nest_members, ["Example$Helper"]);
    assert!(example.methods.iter().any(|method| {
        method.name == "<init>" && method.descriptor == "()V" && method.access == 0
    }));
    assert!(example.methods.iter().any(|method| {
        method.name == "main" && method.descriptor == "()V" && method.access == 0
    }));
    compile_compact("static <T> void main(String... args) {}").unwrap();
    for source in [
        "void helper() {}",
        "private void main() {}",
        "int main() { return 0; }",
        "void main(int[] args) {}",
        "<T extends String> void main(T[] args) {}",
    ] {
        let error = compile_compact(source).unwrap_err();
        assert!(
            error.to_string().contains("candidate main method"),
            "{error:#}"
        );
    }
    assert!(compile_demo(source, JavaVersion::Java21).is_err());
}

#[test]
fn emits_static_member_classes_and_private_nestmate_access() {
    let source = "public class Example {
        private static int count = 1;
        static class Child {
            private int value;
            private Child(int initial) { value = initial; }
            private int ownValue() { return value; }
            protected static class Leaf {}
        }
        interface Shape { class Marker {} }
        static int run() {
            Child child = new Child(count);
            child.value++;
            return child.ownValue();
        }
    }";
    for release in [JavaVersion::Java8, JavaVersion::Java11, JavaVersion::Java25] {
        let output = compile_demo(source, release).unwrap();
        let read = |name: &str| {
            let item = output
                .iter()
                .find(|item| item.internal_name == name)
                .unwrap();
            assert_eq!(item.source_index, 0);
            ClassFile::read(&item.bytes, release, false).unwrap()
        };
        let outer = read("Example");
        let child = read("Example$Child");
        let leaf = read("Example$Child$Leaf");
        let marker = read("Example$Shape$Marker");
        assert_eq!(leaf.simple_name, "Leaf");
        assert_eq!(
            leaf.access & (PUBLIC | PRIVATE | PROTECTED | STATIC),
            PUBLIC
        );
        assert!(
            matches!(leaf.nesting, ClassNesting::Member { owner, access }
            if owner == "Example$Child" && access == (PROTECTED | STATIC))
        );
        assert!(
            matches!(marker.nesting, ClassNesting::Member { owner, access }
            if owner == "Example$Shape" && access == (PUBLIC | STATIC))
        );
        assert!(child.methods.iter().any(|method| {
            method.name == "<init>" && method.descriptor == "(I)V" && method.access == PRIVATE
        }));
        let synthetic: Vec<_> = child
            .methods
            .iter()
            .filter(|method| method.access & SYNTHETIC != 0)
            .collect();
        if release == JavaVersion::Java8 {
            assert!(leaf.nest_host.is_none() && outer.nest_members.is_empty());
            assert_eq!(synthetic.len(), 4);
            assert!(synthetic.iter().any(|method| {
                method.name == "<init>" && method.descriptor == "(ILjava/lang/Void;)V"
            }));
        } else {
            assert_eq!(
                outer.nest_members,
                [
                    "Example$Child",
                    "Example$Child$Leaf",
                    "Example$Shape",
                    "Example$Shape$Marker",
                ]
            );
            assert_eq!(leaf.nest_host.as_deref(), Some("Example"));
            assert_eq!(marker.nest_host.as_deref(), Some("Example"));
            assert!(synthetic.is_empty());
        }
    }

    let error = compile_demo(
        "class Example { private static int value; }
         class Other { static int bad() { return Example.value; } }",
        JavaVersion::Java25,
    )
    .unwrap_err();
    assert!(format!("{error:#}").contains("Inaccessible"));
}

#[test]
fn emits_enclosing_instance_fields_and_constructor_arguments() {
    let source = "
        class Example {
            private int count = 2;
            class Child<T> {
                int this$0;
                int value;
                Child(int this$1) { value = this$1; }
                Child() { this(Example.this.count); }
                int update() { return value + Example.this.count; }
                class Grandchild { int value() { return Example.this.count + Child.this.value; } }
            }
            static class Derived extends Example.Child<String> {
                Derived(Example owner) { owner.super(1); }
            }
            Child<String> implicit() { return new Child<>(); }
            static Child<String> explicit(Example owner) { return owner.new Child<>(3); }
        }";
    for release in [JavaVersion::Java8, JavaVersion::Java25] {
        let classes = compile(
            &[SourceFile {
                file_name: "Example.java",
                text: &source.encode_utf16().collect::<Vec<_>>(),
            }],
            release,
            &ClassPath::with_platform(release),
        )
        .unwrap();
        let child = classes
            .iter()
            .find(|class| class.internal_name == "Example$Child")
            .unwrap();
        let child = ClassFile::read(&child.bytes, release, false).unwrap();
        assert!(
            matches!(&child.nesting, ClassNesting::Member { owner, access }
            if owner == "Example" && access & STATIC == 0)
        );
        let enclosing = child
            .fields
            .iter()
            .find(|field| field.access & SYNTHETIC != 0)
            .unwrap();
        assert_eq!(enclosing.name, "this$1");
        assert_eq!(enclosing.descriptor, "LExample;");
        assert!(
            child
                .fields
                .iter()
                .any(|field| field.name == "this$0" && field.descriptor == "I")
        );
        assert!(
            child
                .methods
                .iter()
                .any(|method| method.name == "<init>" && method.descriptor == "(LExample;I)V")
        );
        assert!(
            child
                .methods
                .iter()
                .any(|method| method.name == "<init>" && method.descriptor == "(LExample;)V")
        );
    }

    for (source, message) in [
        (
            "class Example { class Child {} static Child f() { return new Child(); } }",
            "MissingEnclosingInstance",
        ),
        (
            "class Example { static class Child {} static Child f(Example e) { return e.new Child(); } }",
            "UnexpectedEnclosingInstance",
        ),
        (
            "class Example { class Child { int value; Child(int ignored) {} Child() { this(value); } } }",
            "this is unavailable before constructor delegation",
        ),
        (
            "class Example { class Child { static void f() {} } }",
            "static declarations in inner classes require Java 16",
        ),
    ] {
        let error = compile_demo(source, JavaVersion::Java8).unwrap_err();
        assert!(format!("{error:#}").contains(message), "{error:#}");
    }
}

#[test]
fn inner_subclass_reads_private_outer_field_before_super() {
    let source = "
        class Example {
            private int value;
            Example(int n) {}
            class Child extends Example {
                Child() { super(value); }
                int read() { return value; }
            }
        }";
    let release = JavaVersion::Java25;
    let classes = compile_demo(source, release).unwrap();
    let child = classes.iter().find(|c| c.internal_name == "Example$Child").unwrap();
    let file = ClassFile::read(&child.bytes, release, false).unwrap();
    let code = |name: &str| {
        file.methods.iter().find(|m| m.name == name).unwrap()
            .code.as_ref().unwrap().bytes.as_slice()
    };
    // The constructor reads through its enclosing-instance parameter. An
    // ordinary method follows the stored enclosing instance to the field.
    assert!(code("<init>").windows(2).any(|ops| ops == [0x2b, 0xb4]));
    assert!(matches!(code("read"), [0x2a, 0xb4, _, _, 0xb4, _, _, 0xac]));

    let inherited = source.replace("private int value", "protected int value");
    let error = compile_demo(&inherited, release).unwrap_err();
    assert!(format!("{error:#}").contains("this is unavailable before constructor delegation"));
}

#[test]
fn binds_qualified_super_to_the_enclosing_class_or_direct_interface() {
    let source = "
        import parent.Base;
        interface Root { default int value() { return 3; } }
        interface Direct extends Root {}
        interface Nominal {}
        class Example extends Base implements Direct, Nominal {
            long count = 10L;
            protected long value(long n) { return count + n; }
            public int value() { return 7; }
            class Inner {
                long read() {
                    Example.super.count++;
                    return Example.super.value(1L);
                }
            }
            int useDefault() { return Direct.super.value(); }
        }";
    for release in [JavaVersion::Java8, JavaVersion::Java25] {
        let base = r#"package parent;
            public class Base {
                protected long count = 2L;
                protected long value(long n) { return count + n; }
                public String toString() { return "parent"; }
            }"#;
        let compile_sources = |source: &str| {
            compile(
                &[
                    SourceFile {
                        file_name: "Base.java",
                        text: &base.encode_utf16().collect::<Vec<_>>(),
                    },
                    SourceFile {
                        file_name: "Example.java",
                        text: &source.encode_utf16().collect::<Vec<_>>(),
                    },
                ],
                release,
                &ClassPath::with_platform(release),
            )
        };
        let object_call = source.replace(
            "int useDefault()",
            "String useObject() { return Nominal.super.toString(); } int useDefault()",
        );
        if release == JavaVersion::Java8 {
            let error = compile_sources(&object_call).unwrap_err();
            assert!(format!("{error:#}").contains("OverriddenInterfaceSuper"));
        } else {
            compile_sources(&object_call).unwrap();
        }
        let output = compile_sources(source).unwrap();
        let class = output
            .iter()
            .find(|item| item.internal_name == "Example")
            .unwrap();
        let class = ClassFile::read(&class.bytes, release, false).unwrap();
        let mut bridges = class
            .methods
            .iter()
            .filter(|method| method.access & SYNTHETIC != 0);
        let getter = bridges
            .find(|method| method.descriptor == "(LExample;)J")
            .unwrap();
        let [0x19, 0, 0xb4, high, low, 0xad] = getter.code.as_ref().unwrap().bytes.as_slice()
        else {
            panic!("expected a protected field getter in the enclosing class");
        };
        let field = class.field_ref(u16::from_be_bytes([*high, *low])).unwrap();
        assert_eq!(field.class, "parent/Base");
        assert_eq!(field.name, "count");
        assert!(
            class.methods.iter().any(
                |method| method.access & SYNTHETIC != 0 && method.descriptor == "(LExample;J)V"
            )
        );
        let bridge = bridges
            .find(|method| method.descriptor == "(LExample;J)J")
            .unwrap();
        let [0x19, 0, 0x16, 1, 0xb7, high, low, 0xad] =
            bridge.code.as_ref().unwrap().bytes.as_slice()
        else {
            panic!("expected a nonvirtual call from the enclosing class");
        };
        let (parent, interface) = class.method_ref(u16::from_be_bytes([*high, *low])).unwrap();
        assert_eq!(parent.class, "parent/Base");
        assert_eq!(parent.name, "value");
        assert!(!interface);
        let default = class
            .methods
            .iter()
            .find(|method| method.name == "useDefault")
            .unwrap();
        let [0x2a, 0xb7, high, low, 0xac] = default.code.as_ref().unwrap().bytes.as_slice() else {
            panic!("expected a direct interface default call");
        };
        let (target, interface) = class.method_ref(u16::from_be_bytes([*high, *low])).unwrap();
        assert!(interface);
        assert_eq!(target.class, "Direct");
    }

    for (source, diagnostic) in [
        (
            "class Base { int f() { return 1; } } class Example extends Base {
            static class Inner { int f() { return Example.super.f(); } }
         }",
            "NoEnclosingInstance",
        ),
        (
            "interface A { default int f() { return 1; } } interface B extends A {}
         class Example implements B { int f2() { return A.super.f(); } }",
            "InvalidSuperinterface",
        ),
        (
            "interface A { default int f() { return 1; } } interface B extends A {}
         class Example implements A, B { int f2() { return A.super.f(); } }",
            "InvalidSuperinterface",
        ),
        (
            "interface A { default int f() { return 1; } } interface B extends A {}
         interface C extends A { default int f() { return 2; } }
         class Example implements B, C { int f2() { return B.super.f(); } }",
            "OverriddenInterfaceSuper",
        ),
        (
            "class Value {} interface A<T> { default T f(T value) { return value; } }
         interface B extends A<Value> {}
         interface C extends A<Value> { default Value f(Value value) { return value; } }
         class Example implements B, C { Value f2(Value value) { return B.super.f(value); } }",
            "OverriddenInterfaceSuper",
        ),
        (
            "interface A { static int f() { return 1; } }
         class Example implements A { int f2() { return A.super.f(); } }",
            "StaticInterfaceSuper",
        ),
        (
            "interface A { int f(); } abstract class Example implements A {
            int f2() { return A.super.f(); }
         }",
            "AbstractSuper",
        ),
    ] {
        let error = compile_demo(source, JavaVersion::Java8).unwrap_err();
        assert!(format!("{error:#}").contains(diagnostic), "{error:#}");
    }
}

#[test]
fn emits_method_reference_bootstraps_for_super_and_covariant_targets() {
    let source = r#"
        interface Task { int run(); }
        interface A { Number value(); }
        interface B { Integer value(); }
        interface Both extends A, B {}
        interface Generic<T> { T apply(T value); }
        interface TextTask extends Generic<String> { String apply(String value); }
        class Parent { int value() { return 1; } }
        class Example extends Parent {
            static Integer integer() { return 3; }
            Task method() { return super::value; }
            static Both covariant() { return Example::integer; }
            static String invoke(TextTask task) { return task.apply("text"); }
        }"#;
    let compile_text = |source: &str, release| {
        compile(
            &[SourceFile {
                file_name: "Example.java",
                text: &source.encode_utf16().collect::<Vec<_>>(),
            }],
            release,
            &ClassPath::with_platform(release),
        )
    };
    for release in [JavaVersion::Java8, JavaVersion::Java25] {
        let compiled = compile_text(source, release).unwrap();
        let class = compiled
            .iter()
            .find(|class| class.internal_name == "Example")
            .unwrap();
        let class = ClassFile::read(&class.bytes, release, false).unwrap();
        let method = class
            .methods
            .iter()
            .find(|method| method.name == "method")
            .unwrap();
        let [0x2a, 0xba, high, low, 0, 0, 0xb0] = method.code.as_ref().unwrap().bytes.as_slice()
        else {
            panic!("expected a captured superclass method reference");
        };
        let invocation = class
            .dynamic_call(u16::from_be_bytes([*high, *low]))
            .unwrap();
        assert_eq!(invocation.name, "run");
        assert_eq!(invocation.descriptor, "(LExample;)LTask;");
        assert_eq!(invocation.bootstrap.name, "metafactory");
        let adapter = class.method_handle(invocation.arguments[1]).unwrap();
        assert_eq!(adapter.kind, 6);
        let bridge = class
            .methods
            .iter()
            .find(|method| method.name == adapter.target.name)
            .unwrap();
        let [0x2a, 0xb7, high, low, 0xac] = bridge.code.as_ref().unwrap().bytes.as_slice() else {
            panic!("expected nonvirtual dispatch to the superclass");
        };
        let (target, _) = class.method_ref(u16::from_be_bytes([*high, *low])).unwrap();
        assert_eq!(target.class, "Parent");
        assert_eq!(target.name, "value");

        let method = class
            .methods
            .iter()
            .find(|method| method.name == "covariant")
            .unwrap();
        let [0xba, high, low, 0, 0, 0xb0] = method.code.as_ref().unwrap().bytes.as_slice() else {
            panic!("expected a covariant method reference");
        };
        let invocation = class
            .dynamic_call(u16::from_be_bytes([*high, *low]))
            .unwrap();
        assert_eq!(invocation.bootstrap.name, "altMetafactory");
        assert_eq!(
            class.method_type(invocation.arguments[5]).unwrap(),
            "()Ljava/lang/Number;"
        );
    }
    for (source, message) in [
        (
            "interface Task { int run(); int other(); }
         class Example { static int n() { return 1; } Task bad() { return Example::n; } }",
            "single abstract method",
        ),
        (
            "interface Task { int run(Example target); }
         class Example { static int f(Example target) { return 1; } int f() { return 0; }
            Task bad() { return Example::f; } }",
            "no unique applicable",
        ),
        (
            "interface Task { int run(); }
         class Example { static void f() {} Task bad() { return Example::f; } }",
            "result is incompatible",
        ),
        (
            "class Generic<T> { int apply(T value) { return 1; } }
         class Derived<T> extends Generic<T> { int apply(String value) { return 2; } }
         class Example { static int bad(Derived<String> value) { return value.apply(\"text\"); } }",
            "Ambiguous",
        ),
    ] {
        let error = compile_text(source, JavaVersion::Java8).unwrap_err();
        assert!(format!("{error:#}").contains(message), "{error:#}");
    }
}

#[test]
fn compiles_lambda_captures_and_rejects_later_writes() {
    let source = r#"
        interface Job { int run(); }
        class Example {
            private int value = 42;
            Job stateless(int unused) { return () -> 7; }
            class Parent { Parent(Job job) {} }
            class Child extends Parent { Child() { super(() -> Example.this.value); } }
            Job captures(long wide, int narrow) {
                return () -> {
                    if (wide > 0L) return this.value + (int) wide + narrow;
                    return 0;
                };
            }
        }"#;
    for release in [JavaVersion::Java8, JavaVersion::Java25] {
        let output = compile_demo(source, release).unwrap();
        let child = output
            .iter()
            .find(|class| class.internal_name == "Example$Child")
            .unwrap();
        let child = ClassFile::read(&child.bytes, release, false).unwrap();
        assert!(child.methods.iter().any(|method| method.access & SYNTHETIC != 0
            && method.descriptor == "(LExample;)I"));
        let class = output
            .iter()
            .find(|class| class.internal_name == "Example")
            .unwrap();
        let class = ClassFile::read(&class.bytes, release, false).unwrap();
        let stateless = class
            .methods
            .iter()
            .find(|method| method.name == "stateless")
            .unwrap();
        let [0xba, hi, lo, 0, 0, 0xb0] = stateless.code.as_ref().unwrap().bytes.as_slice() else {
            panic!("unused locals and receivers must not be captured");
        };
        assert_eq!(
            class
                .dynamic_call(u16::from_be_bytes([*hi, *lo]))
                .unwrap()
                .descriptor,
            "()LJob;"
        );
        let captured = class
            .methods
            .iter()
            .find(|method| method.name == "captures")
            .unwrap();
        let [0x2a, 0x15, 3, 0x16, 1, 0xba, hi, lo, 0, 0, 0xb0] =
            captured.code.as_ref().unwrap().bytes.as_slice()
        else {
            panic!("expected one receiver and two locals in the capture arguments");
        };
        assert_eq!(
            class
                .dynamic_call(u16::from_be_bytes([*hi, *lo]))
                .unwrap()
                .descriptor,
            "(LExample;IJ)LJob;"
        );
    }

    for (body, diagnostic) in [
        (
            "value++; return () -> value;",
            "must be final or effectively final",
        ),
        (
            "Job task = () -> value; value = 2; return task;",
            "assignment to a captured variable",
        ),
        ("return () -> ++value;", "assignment to a final variable"),
    ] {
        let source = format!(
            "interface Job {{ int run(); }} class Example {{ Job bad(int value) {{ {body} }} }}"
        );
        let error = compile_demo(&source, JavaVersion::Java8).unwrap_err();
        assert!(format!("{error:#}").contains(diagnostic), "{error:#}");
    }
}

#[test]
fn checks_local_assignment_at_joins_and_lambda_creation() {
    let source = "class Example {
        interface Job { int run(); }
        static int use(int value, Job job) { return value + job.run(); }
        static int run(boolean flag) {
            final long wide;
            if (flag) wide = 7L;
            else wide = 13L;
            int probe;
            if (flag && (probe = 17) > 0) return probe;
            int narrow;
            return use(narrow = (int) wide, () -> narrow);
        }
        static int loop(boolean flag) {
            final int value;
            do {
                if (flag) { value = 11; continue; }
                value = 17;
            } while (false);
            return value;
        }
        static int emptyBranch(boolean flag) {
            long wide;
            int live = 23;
            if (flag && (wide = 29L) > 0L) {}
            return live;
        }
    }";
    for release in [JavaVersion::Java8, JavaVersion::Java25] {
        let output = compile_demo(source, release).unwrap();
        for class in output {
            ClassFile::read(&class.bytes, release, false).unwrap();
        }
    }

    for (body, diagnostic) in [
        (
            "int x; if (flag) x = 1; return x;",
            "may not have been initialized",
        ),
        (
            "int x; return x += (x = 1);",
            "may not have been initialized",
        ),
        (
            "final int x; return x = (x = 1);",
            "assignment to a final variable",
        ),
        (
            "final int x; while (flag) { x = 1; } return 0;",
            "assignment to a final variable",
        ),
        (
            "int x; while (flag) { x = 1; } return x;",
            "may not have been initialized",
        ),
        (
            "int x; if (flag) x = 1; x = 2; return use(() -> x, 0);",
            "NoApplicableMethod",
        ),
        ("int x; return use(() -> x, x = 1);", "NoApplicableMethod"),
    ] {
        let source = format!(
            "class Example {{
            interface Job {{ int run(); }}
            static int use(Job job, int value) {{ return job.run() + value; }}
            static int run(boolean flag) {{ {body} }}
        }}"
        );
        let error = compile_demo(&source, JavaVersion::Java8).unwrap_err();
        assert!(format!("{error:#}").contains(diagnostic), "{error:#}");
    }
}

#[test]
fn checks_assignment_on_impossible_boolean_edges() {
    let source = r#"class Example {
        interface Job { int run(); }
        static long assigned() {
            final long wide;
            if (true) wide = 17L;
            return wide;
        }
        static int deadElse(boolean flag) {
            int[] value;
            if (flag || true) return 23;
            else return value.length;
        }
        static int capture(int value) {
            if (false) value = 29;
            Job job = () -> value;
            return job.run();
        }
        static void deadLoopWrite() {
            final int value;
            while (true) if (false) value = 1;
        }
        static void deadLoopContinue(boolean flag) {
            final int value;
            while (flag) {
                if (false) { value = 1; continue; }
            }
        }
        static int shortCircuit() {
            boolean self = true || self;
            int value;
            if (true && (value = 31) > 0) return value;
            return value;
        }
        static int conditional(boolean flag) {
            int value;
            if (flag ? (value = 37) > 0 : false) return value;
            boolean other = true ? false : flag;
            if (other) return 1;
            return 0;
        }
    }"#;
    for release in [JavaVersion::Java8, JavaVersion::Java25] {
        for class in compile_demo(source, release).unwrap() {
            ClassFile::read(&class.bytes, release, false).unwrap();
        }
    }

    for (body, diagnostic) in [
        (
            "int x; if (false) x = 1; return x;",
            "may not have been initialized",
        ),
        (
            "if (false) { int x; return x; } return 0;",
            "may not have been initialized",
        ),
        (
            "final int x = 1; if (false) x = 2; return x;",
            "assignment to a final variable",
        ),
        (
            "final int x; if (false) x = 1; x = 2; return x;",
            "assignment to a final variable",
        ),
        (
            "final int x; while (true) { if (false) x = 1; else x = 2; }",
            "assignment to a final variable",
        ),
        (
            "final int x; while (true) { if (false) { x = 1; continue; } x = 2; }",
            "assignment to a final variable",
        ),
        ("if (true) return 1; else return missing();", "missing"),
        (
            "if (true) return 1;",
            "method can complete without returning",
        ),
    ] {
        let source = format!("class Example {{ static int run() {{ {body} }} }}");
        let error = compile_demo(&source, JavaVersion::Java8).unwrap_err();
        assert!(format!("{error:#}").contains(diagnostic), "{error:#}");
    }
}

#[test]
fn boxed_predicate_operands_unbox_for_arithmetic_but_preserve_reference_equality() {
    let release = JavaVersion::Java25;
    let platform = ClassPath::with_platform(release);
    let emit = |body: &str| {
        compile(
            &[SourceFile {
                file_name: "Example.java",
                text: &format!("class Example {{ {body} }}")
                    .encode_utf16()
                    .collect::<Vec<_>>(),
            }],
            release,
            &platform,
        )
    };
    let classes = emit(
        "interface Predicate<X> { boolean apply(X value); }
         <T> Predicate<T> and(Predicate<? super T>... predicates) { return null; }
         Predicate<Integer> positiveEven = and(i -> i > 0, i -> i % 2 == 0);
         static boolean ordered(Integer x, Long y) { return x < y; }
         static boolean mixed(Boolean x) { return false == x; }
         static long arithmetic(Integer x, Long y) { return -x * y; }
         static boolean same(Integer x, Integer y) { return x == y; }
         static boolean present(Integer x) { return x != null; }",
    )
    .unwrap();
    let output = classes.iter().find(|c| c.internal_name == "Example").unwrap();
    let file = ClassFile::read(&output.bytes, release, false).unwrap();
    let code = |name: &str| {
        let method = file.methods.iter().find(|m| m.name == name).unwrap();
        method.code.as_ref().unwrap().bytes.as_slice()
    };
    // Two reference loads followed directly by if_acmpeq, without intValue().
    assert!(code("same").starts_with(&[0x19, 0, 0x19, 1, 0xa5]));
    assert!(code("present").starts_with(&[0x19, 0, 0x01, 0xa6]));
    for invalid in [
        "boolean test(Integer x, Long y) { return x == y; }",
        "boolean test(Boolean x, Boolean y) { return x < y; }",
        "int test(Boolean x) { return x % 2; }",
    ] {
        assert!(emit(invalid).is_err(), "{invalid}");
    }
}

#[test]
fn boxed_updates_preserve_the_postfix_reference_and_box_the_stored_value() {
    let release = JavaVersion::Java25;
    let platform = ClassPath::with_platform(release);
    let emit = |body: &str| {
        compile(
            &[SourceFile {
                file_name: "Example.java",
                text: &format!("class Example {{ {body} }}")
                    .encode_utf16()
                    .collect::<Vec<_>>(),
            }],
            release,
            &platform,
        )
    };
    let classes = emit(
        "static void local() { Integer i = 0; i++; }
         static Integer post(Integer x) { return x++; }
         static Byte pre(Byte x) { return --x; }
         Long value;
         Long field() { return value--; }
         static Double array(Double[] xs, int i) { return ++xs[i]; }
         static Integer add(Integer x, Integer y) { return x += y; }
         static void other(Short s, Character c, Float f) { ++s; c--; ++f; }",
    )
    .unwrap();
    let class = ClassFile::read(&classes[0].bytes, release, false).unwrap();
    let code = |name: &str| {
        let method = class.methods.iter().find(|m| m.name == name).unwrap();
        method.code.as_ref().unwrap().bytes.as_slice()
    };
    // dup before intValue() keeps the original object for areturn.
    let [
        0x19,
        0,
        0x59,
        0xb6,
        a,
        b,
        0x04,
        0x60,
        0xb8,
        c,
        d,
        0x3a,
        0,
        0xb0,
    ] = code("post")
    else {
        panic!("unexpected postfix update: {:?}", code("post"));
    };
    let (read, _) = class.method_ref(u16::from_be_bytes([*a, *b])).unwrap();
    let (write, _) = class.method_ref(u16::from_be_bytes([*c, *d])).unwrap();
    assert_eq!(read.name, "intValue");
    assert_eq!(write.name, "valueOf");
    // Prefix -- narrows the arithmetic result (i2b), then duplicates the box.
    assert!(matches!(
        code("pre"),
        [
            0x19,
            0,
            0xb6,
            _,
            _,
            0x04,
            0x64,
            0x91,
            0xb8,
            _,
            _,
            0x59,
            0x3a,
            0,
            0xb0
        ]
    ));
    for invalid in [
        "void f(Boolean b) { b++; }",
        "void f(String s) { ++s; }",
        "void f(Integer i) { i += 1L; }",
        "void f(Byte b) { b += 1; }",
    ] {
        assert!(emit(invalid).is_err(), "{invalid}");
    }
}

#[test]
fn compiles_conditional_values_with_numeric_and_reference_types() {
    let source = r#"class Example {
        interface Job { int run(); }
        static class Base { int get() { return 3; } }
        static class Left extends Base {}
        static class Right extends Base {}
        interface Shared { int value(); }
        static class First implements Shared { public int value() { return 5; } }
        static class Second implements Shared { public int value() { return 7; } }
        static class Cell<T> {}
        static <T> Cell<T> vacant() { return new Cell<T>(); }
        static byte narrow(boolean flag, byte value) { return flag ? value : 13; }
        static byte constant() { return true ? 17 : 19; }
        static long assign(boolean flag) {
            long result;
            int n;
            result = flag ? (n = 23) : (long) (n = 29);
            return result + n;
        }
        static Base reference(boolean flag) { return flag ? new Left() : null; }
        static Cell<Base> generic(boolean flag) { return flag ? vacant() : new Cell<>(); }
        static Job functional(boolean flag) { return flag ? () -> 31 : () -> 37; }
        static int inferred(boolean flag) {
            var choice = flag ? new Left() : new Right();
            var api = flag ? new First() : new Second();
            return choice.get() + api.value();
        }
    }"#;
    for release in [JavaVersion::Java11, JavaVersion::Java25] {
        for class in compile_demo(source, release).unwrap() {
            ClassFile::read(&class.bytes, release, false).unwrap();
        }
    }

    for (body, result, diagnostic) in [
        (
            "return flag ? (byte) 1 : 256;",
            "byte",
            "cannot assign JVM type",
        ),
        (
            "int n; int result = flag ? (n = 1) : 2; return n + result;",
            "int",
            "may not have been initialized",
        ),
        ("return true ? 1 : missing();", "int", "missing"),
    ] {
        let source = format!("class Example {{ static {result} run(boolean flag) {{ {body} }} }}");
        let error = compile_demo(&source, JavaVersion::Java8).unwrap_err();
        assert!(format!("{error:#}").contains(diagnostic), "{error:#}");
    }
}

#[test]
fn compiles_conditionals_in_invocation_arguments() {
    let source = r#"class Example {
        interface Job { int run(int value); }
        static class Base {
            int value;
            Base(long first, int second) { value = (int) first + second; }
        }
        static class Child extends Base {
            Child(boolean flag) { super(11L, flag ? 13 : 17); }
        }
        static int take(Job job) { return job.run(7); }
        static int sum(long first, int second, int third) { return (int) first + second + third; }
        static int array(int... values) { return values[0] + values[1]; }
        static int run(boolean flag) {
            int x;
            int result = sum(19L, flag ? (x = 23) : (x = 29), x);
            int fromNew = new Base(31L, flag ? 37 : 41).value;
            return result + fromNew + take(flag ? n -> n + 43 : n -> n + 47)
                + array(53, flag ? 59 : 61);
        }
    }"#;
    for release in [JavaVersion::Java8, JavaVersion::Java25] {
        for class in compile_demo(source, release).unwrap() {
            ClassFile::read(&class.bytes, release, false).unwrap();
        }
    }

    let error = compile_demo(
        "class Example {
            static int use(int first, int second) { return first + second; }
            static int run(boolean flag) { int x; return use(flag ? (x = 1) : 2, x); }
        }",
        JavaVersion::Java8,
    )
    .unwrap_err();
    assert!(
        format!("{error:#}").contains("may not have been initialized"),
        "{error:#}"
    );
}

#[test]
fn emits_finally_for_normal_exceptional_and_abrupt_completion() {
    let source = r#"class Example {
        static int state;
        static void mark(int value) { state = state * 10 + value; }
        static long run(boolean flag) {
            try {
                if (flag) return 13L;
                return 17L;
            } finally {
                mark(19);
            }
        }
        static int normal() {
            int value;
            try { value = 23; } finally { if (state > 0) mark(29); }
            return value;
        }
        static int loop() {
            int count = 0;
            while (count < 31) {
                try {
                    if (count++ < 2) continue;
                    break;
                } finally { mark(37); }
            }
            return count;
        }
        static int nested() {
            try {
                try { return 41; } finally { return 43; }
            } finally { mark(47); }
        }
    }"#;
    for release in [JavaVersion::Java8, JavaVersion::Java25] {
        let output = compile_demo(source, release).unwrap();
        let class = ClassFile::read(&output[0].bytes, release, false).unwrap();
        let run = class
            .methods
            .iter()
            .find(|method| method.name == "run")
            .unwrap();
        let code = run.code.as_ref().unwrap();
        assert!(code.handlers.iter().any(|handler| handler.class.is_none()));
    }

    let suppressed_yield = "class Example {
        static int run(int key) {
            int unassigned;
            int value = switch (key) {
                case 0 -> { try { yield 1; } finally { throw null; } }
                default -> throw null;
            };
            return value + unassigned;
        }
    }";
    compile_demo(suppressed_yield, JavaVersion::Java17).unwrap();

    let error = compile_demo(
        "class Example {
            static int bad() { int value; try { value = 1; } finally { return value; } }
        }",
        JavaVersion::Java8,
    )
    .unwrap_err();
    assert!(
        format!("{error:#}").contains("may not have been initialized"),
        "{error:#}"
    );
}

#[test]
fn compiles_resource_cleanup_with_suppression_and_final_bindings() {
    let source = r#"class Example {
        static class Resource implements AutoCloseable {
            public void close() { throw new IllegalStateException(); }
        }
        static <T extends Readable & AutoCloseable> void use(T input) throws Exception {
            try (T value = input) {}
        }
        static final Resource SHARED = new Resource();
        static class Holder { final Resource resource = new Resource(); }
        static int run(boolean fail) {
            Holder holder = new Holder();
            try (Resource outer = SHARED; Resource inner = holder.resource) {
                if (fail) throw new IllegalArgumentException();
                return 19;
            } catch (RuntimeException failure) {
                return failure.getSuppressed().length;
            }
        }
    }"#;
    for release in [JavaVersion::Java8, JavaVersion::Java25] {
        let platform = ClassPath::with_platform(release);
        let output = compile(
            &[SourceFile {
                file_name: "Example.java",
                text: &source.encode_utf16().collect::<Vec<_>>(),
            }],
            release,
            &platform,
        )
        .unwrap();
        let class = ClassFile::read(&output[0].bytes, release, false).unwrap();
        let run = class
            .methods
            .iter()
            .find(|method| method.name == "run")
            .unwrap();
        assert!(
            run.code
                .as_ref()
                .unwrap()
                .handlers
                .iter()
                .filter(|entry| entry.class.is_none())
                .count()
                >= 4
        );
    }

    let release = JavaVersion::Java11;
    let error = compile(
        &[SourceFile {
            file_name: "Example.java",
            text: &"class Example { static void bad(AutoCloseable r) { try (r) {} r = null; } }"
                .encode_utf16()
                .collect::<Vec<_>>(),
        }],
        release,
        &ClassPath::with_platform(release),
    )
    .unwrap_err();
    assert!(
        format!("{error:#}").contains("used as a try-with-resources resource"),
        "{error:#}"
    );
}

#[test]
fn compiles_and_checks_declared_checked_exceptions() {
    let release = JavaVersion::Java25;
    let platform = ClassPath::with_platform(release);
    let compile_test = |text: &str| {
        compile(
            &[SourceFile {
                file_name: "Example.java",
                text: &text.encode_utf16().collect::<Vec<_>>(),
            }],
            release,
            &platform,
        )
    };
    let output = compile_test(
        r#"class Example {
        static class Trouble extends Exception {}
        interface Task { void run() throws Trouble; }
        interface Supplier<E extends Throwable, R> { R get() throws E; }
        static <E extends Throwable, R> Supplier<E, R> checked(Supplier<E, R> s) { return s; }
        static String value() { return ""; }
        static void inferred() {
            checked(() -> null).get();
            checked(Example::value).get();
        }
        static void fail() throws Trouble { throw new Trouble(); }
        static <E extends Exception> void forward(E e) throws E { throw e; }
        static void exact() throws Trouble {
            try { fail(); } catch (Exception e) { throw e; }
        }
        static int handled() {
            Task task = Example::exact;
            try { task.run(); forward(new Trouble()); }
            catch (Trouble e) { return 7; }
            return 9;
        }
        static int masked() { try { fail(); } finally { return 11; } }
    }"#,
    )
    .unwrap();
    let class = ClassFile::read(&output[0].bytes, release, false).unwrap();
    assert_eq!(
        class
            .methods
            .iter()
            .find(|method| method.name == "exact")
            .unwrap()
            .exceptions,
        ["Example$Trouble"]
    );
    let forward = class
        .methods
        .iter()
        .find(|method| method.name == "forward")
        .unwrap();
    assert_eq!(forward.exceptions, ["java/lang/Exception"]);
    assert!(forward.signature.as_deref().unwrap().ends_with("^TE;"));

    let inherited = r#"class Example {
        static class First extends Exception {}
        static class Shared extends Exception {}
        static class Last extends Exception {}
        interface A { Object call() throws First, Shared; }
        interface B { String call() throws Shared, Last; }
        interface Both extends A, B {}
        static abstract class Base { public abstract void run() throws First, Shared; }
        interface Task { void run() throws Shared, Last; }
        static abstract class Derived extends Base implements Task {
            void check() throws Shared { run(); }
        }
        static String checked(Both b) throws Shared { return b.call(); }
    }"#;
    compile_test(inherited).unwrap();
    let error = compile_test(&inherited.replace("throws Shared { return", "{ return")).unwrap_err();
    assert!(format!("{error:#}").contains("Example$Shared"), "{error:#}");

    for (body, diagnostic) in [
        (
            "static void bad() { fail(); }",
            "must be caught or declared",
        ),
        (
            "static void bad() { try {} catch (Trouble e) {} }",
            "is never thrown",
        ),
        (
            "static void bad(boolean flag) throws Trouble { try { fail(); } catch (Exception e) { if (flag) throw e; e = new Exception(); } }",
            "must be caught or declared",
        ),
    ] {
        let error = compile_test(&format!(
            "class Example {{
            static class Trouble extends Exception {{}}
            static void fail() throws Trouble {{ throw new Trouble(); }}
            {body}
        }}"
        ))
        .unwrap_err();
        assert!(format!("{error:#}").contains(diagnostic), "{error:#}");
    }
}

#[test]
fn emits_constructor_delegation_and_tracks_stack_depth() {
    let output = compile_demo(
        "package demo;
         class Example {
             static int offset = 50000;
             long field = 4;
             Example() { this(2); }
             Example(int value) { field = field + value; }
             static boolean negate(boolean value) { return !value; }
         }",
        JavaVersion::Java8,
    )
    .unwrap();
    let [artifact] = &output[..] else {
        panic!("expected one output class");
    };
    assert_eq!(artifact.internal_name, "demo/Example");
    let class = ClassFile::read(&artifact.bytes, JavaVersion::Java8, false).unwrap();
    assert_eq!(class.version.major, 52);
    assert!(
        class
            .methods
            .iter()
            .any(|method| method.name == "<clinit>" && method.code.is_some())
    );

    let default_constructor = class
        .methods
        .iter()
        .find(|method| method.name == "<init>" && method.descriptor == "()V")
        .unwrap()
        .code
        .as_ref()
        .unwrap();
    let [0x2a, 0x05, 0xb7, high, low, 0xb1] = default_constructor.bytes[..] else {
        panic!("unexpected delegating constructor");
    };
    let (call, interface) = class.method_ref(u16::from_be_bytes([high, low])).unwrap();
    assert!(!interface);
    assert_eq!(call.class, "demo/Example");
    assert_eq!(call.name, "<init>");
    assert_eq!(call.descriptor, "(I)V");

    let negate = class
        .methods
        .iter()
        .find(|method| method.name == "negate")
        .unwrap()
        .code
        .as_ref()
        .unwrap();
    assert_eq!(negate.max_stack, 2);
    assert_eq!(negate.max_locals, 1);
}

#[test]
fn constructor_delegation_checks_cycle_members_and_shared_tails() {
    let verify = |edges: &[(&str, Option<&str>)]| {
        verify_constructor_delegation(
            edges
                .iter()
                .map(|&(s, t)| (s.to_string(), t.map(str::to_owned)))
                .collect(),
        )
    };
    let cycle = verify(&[
        ("()V", Some("(I)V")),
        ("(I)V", Some("(J)V")),
        ("(J)V", Some("(I)V")),
    ])
    .unwrap_err()
    .to_string();
    assert!(matches!(
        cycle.as_str(),
        "recursive constructor delegation (I)V" | "recursive constructor delegation (J)V"
    ));
    assert_eq!(
        verify(&[("()V", Some("()V"))]).unwrap_err().to_string(),
        "recursive constructor delegation ()V"
    );
    assert!(verify(&[("()V", Some("(I)V"))]).is_err());
    verify(&[
        ("()V", Some("(J)V")),
        ("(I)V", Some("(J)V")),
        ("(J)V", None),
    ])
    .unwrap();
    let chain = (0..10_000).map(|n| (n.to_string(), (n < 9999).then(|| (n + 1).to_string())));
    verify_constructor_delegation(chain.collect()).unwrap();
}

#[test]
fn rejects_cyclic_constructor_delegation() {
    let error = compile_demo(
        "class Example { Example() { this(2); } Example(int value) { this(); } }",
        JavaVersion::Java25,
    )
    .unwrap_err();
    assert!(format!("{error:#}").contains("recursive constructor delegation"));
}

#[test]
fn synchronized_protects_the_body_after_acquiring_the_monitor() {
    let release = JavaVersion::Java8;
    let classes = compile_demo(
        "class Example { long value() { synchronized (this) { return 1L; } } }",
        release,
    )
    .unwrap();
    let class = ClassFile::read(&classes[0].bytes, release, false).unwrap();
    let code = class
        .methods
        .iter()
        .find(|m| m.name == "value")
        .unwrap()
        .code
        .as_ref()
        .unwrap();
    let [handler] = code.handlers.as_slice() else {
        panic!("expected a cleanup exception handler");
    };
    assert!(handler.class.is_none());
    assert_eq!(code.bytes[handler.start - 1], 0xc2); // monitorenter
    assert!(code.bytes[handler.target..].contains(&0xc3)); // monitorexit
    assert_eq!(code.bytes.last(), Some(&0xad)); // lreturn

    for monitor in ["null", "1"] {
        let source = format!("class Example {{ void lock() {{ synchronized ({monitor}) {{}} }} }}");
        let error = compile_demo(&source, release).unwrap_err();
        assert!(
            format!("{error:#}").contains("requires a monitor expression with a reference type")
        );
    }
}

#[test]
fn assertions_use_synthetic_class_initialization_and_keep_source_checks() {
    let release = JavaVersion::Java25;
    let source = "class Example {
        static boolean $assertionsDisabled;
        static void run(boolean condition) { assert condition : 3L; }
        static <T> T predicate() { return null; }
        static void inferred() { assert predicate(); }
        interface Check { default void run() { assert false; } }
    }
    class Example$1 {}";
    let output = compile(
        &[SourceFile {
            file_name: "Example.java",
            text: &source.encode_utf16().collect::<Vec<_>>(),
        }],
        release,
        &ClassPath::with_platform(release),
    )
    .unwrap();
    let read = |name: &str| {
        let class = output
            .iter()
            .find(|item| item.internal_name == name)
            .unwrap();
        ClassFile::read(&class.bytes, release, false).unwrap()
    };
    let outer = read("Example");
    assert!(outer.fields.iter().any(|field| {
        field.name == "$assertionsDisabled$" && field.access == STATIC | FINAL | SYNTHETIC
    }));
    assert!(outer.nest_members.contains(&"Example$2".to_owned()));
    let interface = read("Example$Check");
    assert!(interface.fields.is_empty());
    assert!(
        interface
            .methods
            .iter()
            .any(|method| method.name == "<clinit>")
    );
    let holder = read("Example$2");
    assert!(matches!(holder.nesting, ClassNesting::LocalOrAnonymous));
    assert_eq!(holder.nest_host.as_deref(), Some("Example"));
    assert_eq!(holder.enclosing_method.as_ref().unwrap().class, "Example");

    for (assertion, diagnostic) in [
        ("assert 1;", "condition must produce a boolean"),
        ("assert true : noop();", "assertion detail cannot be void"),
        (
            "int n; assert (n = 1) > 0; return n;",
            "may not have been initialized",
        ),
        (
            "Object value = null; assert !(value instanceof String text) : text;",
            "cannot bind field text",
        ),
    ] {
        let source = format!(
            "class Example {{ static void noop() {{}} static int check() {{ {assertion} }} }}"
        );
        let error = compile(
            &[SourceFile {
                file_name: "Example.java",
                text: &source.encode_utf16().collect::<Vec<_>>(),
            }],
            release,
            &ClassPath::with_platform(release),
        )
        .unwrap_err();
        assert!(format!("{error:#}").contains(diagnostic), "{error:#}");
    }
}

#[test]
fn initializer_blocks_track_blank_final_assignment_and_source_scope() {
    let release = JavaVersion::Java8;
    let source = "class Example {
        static int first = 3;
        static final long code;
        static { if (first > 0) { code = first; } else { code = 4L; } }
        int earlier = first;
        final int stamp;
        { int param = earlier + 1; try {} finally { this.stamp = param; } }
        Example() { this(0); }
        Example(int param) { earlier = param; }
    }";
    let output = compile_demo(source, release).unwrap();
    let class = ClassFile::read(&output[0].bytes, release, false).unwrap();
    assert!(class.methods.iter().any(|method| method.name == "<clinit>"));
    assert_eq!(
        class
            .fields
            .iter()
            .filter(|field| field.access & FINAL != 0)
            .count(),
        2
    );

    for (source, diagnostic) in [
        (
            "class Example { static { int x = later; } static int later; }",
            "illegal forward or self reference to field later",
        ),
        (
            "class Example { final int code; { code = 1; } Example() { code = 2; } }",
            "final field code may already have been assigned",
        ),
        (
            "class Example { static final int code; static { if (condition()) code = 1; } static boolean condition() { return true; } }",
            "final field code may not have been initialized",
        ),
        (
            "class Example { static { return; } }",
            "return is not allowed in an initializer",
        ),
        (
            "class Example { { int copy = argument; } Example(int argument) {} }",
            "cannot bind field argument",
        ),
    ] {
        let error = compile_demo(source, release).unwrap_err();
        assert!(format!("{error:#}").contains(diagnostic), "{error:#}");
    }
}

#[test]
fn supplied_servlet_declarations_override_the_application_fallback() {
    let release = JavaVersion::Java25;
    let declaration = "package jakarta.servlet; public interface Servlet { int suppliedOnly(); }";
    let module = "module provided.servlet { exports jakarta.servlet; }";
    let dependency = compile(
        &[
            SourceFile {
                file_name: "module-info.java",
                text: &module.encode_utf16().collect::<Vec<_>>(),
            },
            SourceFile {
                file_name: "Servlet.java",
                text: &declaration.encode_utf16().collect::<Vec<_>>(),
            },
        ],
        release,
        &ClassPath::with_platform(release),
    )
    .unwrap();
    let mut descriptor = None;
    let mut files = Vec::new();
    for class in dependency {
        if class.internal_name == "module-info" {
            descriptor = Some(class.bytes);
        } else {
            files.push((format!("{}.class", class.internal_name), class.bytes));
        }
    }
    let text = "import jakarta.servlet.Servlet; class Example {
        int read(Servlet servlet) { return servlet.suppliedOnly(); }
    }"
    .encode_utf16()
    .collect::<Vec<_>>();
    for named in [false, true] {
        let mut classpath = ClassPath::with_platform(release);
        if named {
            classpath
                .add_module_directory(descriptor.as_deref().unwrap(), &files, release)
                .unwrap();
        } else {
            classpath
                .add_class_directory(&files, release, false)
                .unwrap();
        }
        compile(
            &[SourceFile {
                file_name: "Example.java",
                text: &text,
            }],
            release,
            &classpath,
        )
        .unwrap();
    }
}

#[test]
fn emits_constants_for_static_and_instance_fields_and_keeps_runtime_initializers() {
    use crate::java::classfile::{Literal, Number};

    let release = JavaVersion::Java25;
    let source = "class Example {
        static final int HEAD = Values.LAST + 1;
        final byte small = (byte) (HEAD + 1);
        static final long WIDE = (1L << 40) + HEAD;
        static final int linked = true ? HEAD : 1 / 0;
        byte read() { return HEAD; }
    }
    interface Values { int LAST = 7; }";
    let result = compile_demo(source, release).unwrap();
    let read = |name: &str| {
        let class = result
            .iter()
            .find(|class| class.internal_name == name)
            .unwrap();
        // The VM ignores instance ConstantValue attributes. The compiler's
        // classpath model preserves them for constant-expression checking.
        let runtime = ClassFile::read(&class.bytes, release, false).unwrap();
        assert!(
            runtime
                .fields
                .iter()
                .filter(|f| f.access & STATIC == 0)
                .all(|f| f.constant.is_none())
        );
        ClassFile::read_model(&class.bytes).unwrap().0
    };
    let owner = read("Example");
    let field = |name: &str| {
        owner
            .fields
            .iter()
            .find(|field| field.name == name)
            .unwrap()
    };
    assert!(matches!(
        owner.literal(field("HEAD").constant.unwrap()),
        Ok(Literal::Number(Number::Int(8)))
    ));
    assert!(matches!(
        owner.literal(field("small").constant.unwrap()),
        Ok(Literal::Number(Number::Int(9)))
    ));
    assert!(
        matches!(owner.literal(field("WIDE").constant.unwrap()), Ok(Literal::Number(Number::Long(value))) if value == (1_i64 << 40) + 8)
    );
    assert!(field("linked").constant.is_none());
    assert!(owner.methods.iter().any(|method| method.name == "<clinit>"));
    let iface = read("Values");
    assert_eq!(iface.fields[0].access, PUBLIC | STATIC | FINAL);
    assert!(iface.methods.is_empty());

    let error = compile_demo(
        "class Example { static final int X = Y; static final int Y = 3; }",
        release,
    )
    .unwrap_err();
    assert!(format!("{error:#}").contains("illegal forward or self reference to field Y"));
}

#[test]
fn emits_dense_and_sparse_switch_tables_and_preserves_wide_constants() {
    let output = compile_demo(
        "class Example {
            static int dense(int n) {
                switch (n) {
                    case 1: return 2;
                    case 2: return 3;
                    default: return 4;
                }
            }
            static long sparse(int n) {
                return switch (n) {
                    case -2147483648, 90000 -> 5000000000L;
                    default -> { yield -9223372036854775808L; }
                };
            }
        }",
        JavaVersion::Java25,
    )
    .unwrap();
    let class = ClassFile::read(&output[0].bytes, JavaVersion::Java25, false).unwrap();
    for (name, opcode) in [("dense", 0xaa), ("sparse", 0xab)] {
        let code = class
            .methods
            .iter()
            .find(|method| method.name == name)
            .unwrap()
            .code
            .as_ref()
            .unwrap();
        assert_eq!(code.bytes[2], opcode);
        assert!(code.stack_map.is_some());
    }
}

#[test]
fn rejects_duplicate_constant_switch_labels() {
    let error = compile_demo(
        "class Example {
            static int test(int n) {
                final int shifted = 1 << 2;
                return switch (n) {
                    case shifted -> 0;
                    case 4 -> 1;
                    default -> 2;
                };
            }
        }",
        JavaVersion::Java25,
    )
    .unwrap_err();
    assert!(format!("{error:#}").contains("duplicate integral switch label 4"));
}

#[test]
fn emits_enum_constants_and_implicit_methods_with_hidden_constructor_parameters() {
    let output = compile_demo(
        "enum Example {
            FIRST, SECOND(4);
            private final long code;
            Example() { this(2); }
            Example(long code) { this.code = code; }
            long code() { return code; }
            static int count() { return values().length; }
        }",
        JavaVersion::Java8,
    )
    .unwrap();
    let class = ClassFile::read(&output[0].bytes, JavaVersion::Java8, false).unwrap();
    assert_eq!(class.access & ENUM, ENUM);
    assert_eq!(class.super_class.as_deref(), Some("java/lang/Enum"));
    let enum_fields: Vec<_> = class
        .fields
        .iter()
        .filter(|field| field.access & ENUM != 0)
        .map(|field| field.name.as_str())
        .collect();
    assert_eq!(enum_fields, ["FIRST", "SECOND"]);
    for (name, descriptor) in [
        ("<init>", "(Ljava/lang/String;I)V"),
        ("<init>", "(Ljava/lang/String;IJ)V"),
        ("values", "()[LExample;"),
        ("valueOf", "(Ljava/lang/String;)LExample;"),
        ("<clinit>", "()V"),
    ] {
        assert!(class.methods.iter().any(|method| {
            method.name == name && method.descriptor == descriptor && method.code.is_some()
        }));
    }
}

#[test]
fn rejects_invalid_enum_initialization_and_incomplete_enum_switches() {
    for (source, expected) in [
        (
            "enum Example { A; final int code; Example() {} }",
            "final field code may not have been initialized",
        ),
        (
            "enum Example { A(Example.B), B(null); Example(Example value) {} }",
            "illegal forward reference to enum constant B",
        ),
        (
            "enum Example { A, B; int test() { return switch (this) { case A -> 1; }; } }",
            "switch requires an exhaustive set of labels",
        ),
    ] {
        let error = compile_demo(source, JavaVersion::Java25).unwrap_err();
        assert!(format!("{error:#}").contains(expected));
    }
}

#[test]
fn emits_record_components_canonical_constructors_and_object_methods() {
    let output = compile_demo(
        "record Example(int x, long value) {
            Example { if (x < 0) x = -x; }
            Example(int x) { this(x, 200L); }
        }",
        JavaVersion::Java17,
    )
    .unwrap();
    let class = ClassFile::read(&output[0].bytes, JavaVersion::Java17, false).unwrap();
    assert_eq!(class.super_class.as_deref(), Some("java/lang/Record"));
    let components: Vec<_> = class
        .record_components()
        .unwrap()
        .iter()
        .map(|component| (component.name.as_str(), component.descriptor.as_str()))
        .collect();
    assert_eq!(components, [("x", "I"), ("value", "J")]);
    let method = |name: &str, descriptor: &str| {
        class
            .methods
            .iter()
            .find(|method| method.name == name && method.descriptor == descriptor)
            .unwrap()
            .code
            .as_ref()
            .unwrap()
    };
    assert_eq!(method("<init>", "(IJ)V").max_locals, 4);
    assert_eq!(method("value", "()J").bytes.last(), Some(&0xad)); // lreturn
    let [0x2a, 0x2b, 0xba, high, low, 0, 0, 0xac] =
        method("equals", "(Ljava/lang/Object;)Z").bytes[..]
    else {
        panic!("unexpected record equals body");
    };
    let call = class.dynamic_call(u16::from_be_bytes([high, low])).unwrap();
    assert_eq!(call.descriptor, "(LExample;Ljava/lang/Object;)Z");
    assert_eq!(call.bootstrap.class, "java/lang/runtime/ObjectMethods");
    assert_eq!(call.arguments.len(), 4);
}

#[test]
fn propagates_record_component_annotations_to_derived_members() {
    let source = r#"
        import java.lang.annotation.*;
        @Retention(RetentionPolicy.RUNTIME)
        @Target({ElementType.RECORD_COMPONENT, ElementType.FIELD, ElementType.METHOD, ElementType.PARAMETER})
        @interface Shared {}
        @Retention(RetentionPolicy.RUNTIME)
        @Target(ElementType.FIELD) @interface FieldOnly {}
        @Retention(RetentionPolicy.RUNTIME)
        @Target(ElementType.TYPE_USE) @interface Mark {}

        record Implicit(@Shared @FieldOnly @Mark String value) {}
        record Compact(@Shared @FieldOnly @Mark String value) { Compact {} }
        record Explicit(@Shared @FieldOnly @Mark String value) {
            Explicit(String value) { this.value = value; }
            public String value() { return value; }
        }
    "#;
    let release = JavaVersion::Java17;
    let output = super::compile(
        &[SourceFile {
            file_name: "Records.java",
            text: &source.encode_utf16().collect::<Vec<_>>(),
        }],
        release,
        &ClassPath::with_platform(release),
    )
    .unwrap();
    let names = |annotations: Vec<crate::java::classfile::RuntimeAnnotation>| {
        annotations
            .into_iter()
            .map(|annotation| annotation.descriptor)
            .collect::<Vec<_>>()
    };
    for name in ["Implicit", "Compact", "Explicit"] {
        let item = output
            .iter()
            .find(|item| item.internal_name == name)
            .unwrap();
        let file = ClassFile::read(&item.bytes, release, false).unwrap();
        let component = &file.record_components().unwrap()[0];
        assert_eq!(
            names(file.runtime_component_annotations(component).unwrap()),
            ["LShared;"]
        );
        assert_eq!(
            names(
                file.runtime_member_annotations("value", "Ljava/lang/String;", true)
                    .unwrap()
            ),
            ["LShared;", "LFieldOnly;"]
        );
        let accessor = file
            .runtime_member_annotations("value", "()Ljava/lang/String;", false)
            .unwrap();
        let parameter = file
            .runtime_parameter_annotations("<init>", "(Ljava/lang/String;)V")
            .unwrap();
        if name == "Explicit" {
            assert!(accessor.is_empty());
            assert!(parameter.is_none());
        } else {
            assert_eq!(names(accessor), ["LShared;"]);
            assert_eq!(names(parameter.unwrap().pop().unwrap()), ["LShared;"]);
        }
    }
}

#[test]
fn rejects_invalid_record_constructors() {
    for (source, expected) in [
        (
            "record Example(int x) { Example { return; } }",
            "return is unsupported in a compact record constructor",
        ),
        (
            "record Example(int x) { Example(int other) { this.x = other; } }",
            "canonical constructor parameters must match the record header",
        ),
        (
            "record Example(int x) { Example() {} }",
            "a non-canonical record constructor must delegate",
        ),
    ] {
        let error = compile_demo(source, JavaVersion::Java25).unwrap_err();
        assert!(format!("{error:#}").contains(expected));
    }
}

#[test]
fn emits_record_pattern_accessors_with_exception_handlers() {
    let output = compile_demo(
        "record Example(int value) {
            static int unpack(Example record) {
                return switch (record) {
                    case Example(var value) -> value;
                };
            }
        }",
        JavaVersion::Java21,
    )
    .unwrap();
    let class = ClassFile::read(&output[0].bytes, JavaVersion::Java21, false).unwrap();
    let code = class
        .methods
        .iter()
        .find(|method| method.name == "unpack")
        .unwrap()
        .code
        .as_ref()
        .unwrap();
    assert_eq!(code.handlers.len(), 1);
    let handler = &code.handlers[0];
    assert_eq!(handler.class.as_deref(), Some("java/lang/Throwable"));
    assert_eq!(code.bytes[handler.start], 0xb6); // invokevirtual
    assert_eq!(handler.end, handler.start + 3);
    assert!(code.stack_map.is_some());
}

#[test]
fn preserves_pattern_type_annotations_across_matching_scopes() {
    let definitions = r#"
        import java.lang.annotation.*;
        @Target(ElementType.TYPE_USE)
        @Retention(RetentionPolicy.RUNTIME) @interface Visible {}
        @Target(ElementType.TYPE_USE) @interface ClassOnly {}
        @Target(ElementType.FIELD) @interface FieldOnly {}
        record Pair(Object first, Object second) {}
    "#;
    let release = JavaVersion::Java25;
    let compile = |body: &str| {
        let source = format!("{definitions} class Example {{ {body} }}");
        super::compile(
            &[SourceFile {
                file_name: "Example.java",
                text: &source.encode_utf16().collect::<Vec<_>>(),
            }],
            release,
            &ClassPath::with_platform(release),
        )
    };
    let output = compile(
        r#"
        static int matched(Object value) {
            if (!(value instanceof @Visible String s)) return 0;
            return s.length();
        }
        static boolean bare(Object value) { return value instanceof String @ClassOnly [] array; }
        static int switched(Object value) {
            return switch (value) {
                case Pair(@Visible String s, @ClassOnly Object other)
                    when other instanceof @Visible String t -> s.length() + t.length();
                default -> 0;
            };
        }
    "#,
    )
    .unwrap();
    let class = output
        .iter()
        .find(|item| item.internal_name == "Example")
        .unwrap();
    for attribute in [
        b"RuntimeVisibleTypeAnnotations".as_slice(),
        b"RuntimeInvisibleTypeAnnotations",
    ] {
        assert!(
            class
                .bytes
                .windows(attribute.len())
                .any(|window| window == attribute)
        );
    }
    ClassFile::read(&class.bytes, release, false).unwrap();
    assert!(
        compile(
            "static boolean invalid(Object value) { return value instanceof @FieldOnly String s; }"
        )
        .is_err()
    );
}

#[test]
fn rejects_pattern_bindings_outside_their_matching_scope() {
    for (release, source, expected) in [
        (
            JavaVersion::Java17,
            "class Example { boolean test(Example value) { return value instanceof Example same; } }",
            "Java 17 does not allow a type pattern",
        ),
        (
            JavaVersion::Java25,
            "class Example {
                int number;
                int test(Example value) {
                    if (value instanceof Example match) {}
                    return match.number;
                }
            }",
            "cannot bind field match",
        ),
    ] {
        let error = compile_demo(source, release).unwrap_err();
        assert!(format!("{error:#}").contains(expected));
    }
}

#[test]
fn emits_sealing_metadata_and_accepts_exhaustive_record_products() {
    let output = compile_demo(
        "sealed interface Axis permits Low, High { int value(); }
         record Low(int value) implements Axis {}
         record High(int value) implements Axis {}
         record Pair(Axis first, Axis second) {}
         class Example {
             static int rank(Pair pair) {
                 return switch (pair) {
                     case Pair(Low(var x), Low(var y)) -> x + y;
                     case Pair(Low(var x), High(var y)) -> x - y;
                     case Pair(High(var x), Low(var y)) -> y - x;
                     case Pair(High(var x), High(var y)) -> x * y;
                 };
             }
         }",
        JavaVersion::Java21,
    )
    .unwrap();
    let interface = output
        .iter()
        .find(|class| class.internal_name == "Axis")
        .unwrap();
    let class = ClassFile::read(&interface.bytes, JavaVersion::Java21, false).unwrap();
    assert_eq!(class.permitted_subclasses.unwrap(), ["Low", "High"]);
    let [method] = &class.methods[..] else {
        panic!("expected one abstract method");
    };
    assert_eq!(method.name, "value");
    assert_eq!(method.access & (PUBLIC | ABSTRACT), PUBLIC | ABSTRACT);
    assert!(method.code.is_none());
}

#[test]
fn rejects_invalid_sealed_subclasses_and_nonexhaustive_switches() {
    for (source, expected) in [
        (
            "sealed interface Base permits First {}
             final class First implements Base {}
             final class Other implements Base {}",
            "UnpermittedSubtype",
        ),
        (
            "sealed class Base permits Next {} class Next extends Base {}",
            "RequiresSealingModifier",
        ),
        ("non-sealed class Example {}", "UnsealedParentRequired"),
        (
            "sealed class Base permits Child {}
             final class Child extends Base {}
             class Example {
                 int test(Base base) { return switch (base) { case Child child -> 0; }; }
             }",
            "pattern switch requires an exhaustive set of labels",
        ),
        (
            "record Example(int value) {
                int test(Example record) {
                    return switch (record) {
                        case Example(var x) -> 1;
                        case Example(int y) -> 2;
                    };
                }
            }",
            "dominated switch pattern",
        ),
    ] {
        let error = compile_demo(source, JavaVersion::Java25).unwrap_err();
        assert!(format!("{error:#}").contains(expected));
    }
}

#[test]
fn unnamed_locals_evaluate_and_discard_their_initializers() {
    let source = "class Example {
        static long value() { return 3L; }
        static void run() {
            long _ = value();
            var _ = value();
            int _ = 2, n = 3, _ = n;
        }
    }";
    let release = JavaVersion::Java25;
    let classes = compile_demo(source, release).unwrap();
    let class = ClassFile::read(&classes[0].bytes, release, false).unwrap();
    let run = class
        .methods
        .iter()
        .find(|method| method.name == "run")
        .unwrap();
    let code = run.code.as_ref().unwrap();
    assert_eq!(code.max_locals, 1);
    assert!(matches!(
        &code.bytes[..8],
        [0xb8, _, _, 0x58, 0xb8, _, _, 0x58]
    ));
    assert!(compile_demo(source, JavaVersion::Java21).is_err());
    compile_demo(
        "class Example { static int run() { int _ = 9; return _; } }",
        JavaVersion::Java8,
    )
    .unwrap();
    for declaration in ["int _ = value();", "int _;", "var _ = null;"] {
        let invalid = source.replace("long _ = value();", declaration);
        assert!(compile_demo(&invalid, release).is_err(), "{declaration}");
    }
}

#[test]
fn emits_stack_maps_for_loop_targets_and_boolean_values() {
    let output = compile_demo(
        "class Example {
            static boolean test(long n) {
                int total = 0;
                outer: for (int i = 0; i < n; i++) {
                    long copy = n;
                    if (i == copy - 1) continue outer;
                    total += i;
                }
                return total != n && n > 0;
            }
        }",
        JavaVersion::Java25,
    )
    .unwrap();
    let class = ClassFile::read(&output[0].bytes, JavaVersion::Java25, false).unwrap();
    let code = class
        .methods
        .iter()
        .find(|method| method.name == "test")
        .unwrap()
        .code
        .as_ref()
        .unwrap();
    assert_eq!(code.max_locals, 6);
    assert!(code.bytes.contains(&0xc8)); // goto_w
    assert!(
        code.stack_map
            .as_ref()
            .is_some_and(|map| map.starts_with(&[0]) && map[1] > 2)
    );
}

#[test]
fn emits_array_foreach_with_wide_loop_variables_and_labeled_transfers() {
    let text: Vec<_> = "class Example {
            static long test(int[] values, Integer[] boxed) {
                long total = 0;
                outer: for (final long value : values) {
                    for (long other : boxed) {
                        if (value == other) continue outer;
                        if (other < 0) break outer;
                        total += value + other;
                    }
                }
                int value = 1;
                return total + value;
            }
        }"
    .encode_utf16()
    .collect();
    let release = JavaVersion::Java8;
    let output = compile(
        &[SourceFile {
            file_name: "Example.java",
            text: &text,
        }],
        release,
        &ClassPath::with_platform(release),
    )
    .unwrap();
    let class = ClassFile::read(&output[0].bytes, JavaVersion::Java8, false).unwrap();
    let code = class
        .methods
        .iter()
        .find(|method| method.name == "test")
        .unwrap()
        .code
        .as_ref()
        .unwrap();
    assert!(code.stack_map.is_some());
    assert!(code.bytes.contains(&0x2e)); // iaload
    assert!(code.bytes.contains(&0x32)); // aaload
    assert!(code.bytes.contains(&0x85)); // i2l

    let error = compile_demo(
        "class Example {
            static void invalid(int[] values) {
                for (byte value : values) {}
            }
        }",
        JavaVersion::Java8,
    )
    .unwrap_err();
    assert!(format!("{error:#}").contains("cannot assign JVM type \"I\" to B"));
}

#[test]
fn enhanced_for_projects_iterable_from_type_variable_bounds() {
    compile_inference_example(
        "class Example {
             static abstract class Base<E> implements Iterable<E> {}
             static abstract class Items<N extends Number> extends Base<Number> {
                 <P extends Items<N>> void consume(P values) {
                     for (Number item : values) {}
                 }
             }
             <P extends Object & Iterable<String>> void intersection(P values) {
                 for (String item : values) {}
             }
             <T, P extends Iterable<T>, Q extends P> void chained(Q values) {
                 for (T item : values) {}
             }
         }",
    )
    .unwrap();
    assert!(compile_inference_example(
        "class Example {
             <P extends Iterable<Number>> void invalid(P values) {
                 for (Integer item : values) {}
             }
         }"
    )
    .is_err());
}

#[test]
fn emits_iterable_foreach_and_retains_generic_signatures() {
    let release = JavaVersion::Java8;
    let class_path = ClassPath::with_platform(release);
    let compile_text = |source: &str| {
        compile(
            &[SourceFile {
                file_name: "Example.java",
                text: &source.encode_utf16().collect::<Vec<_>>(),
            }],
            release,
            &class_path,
        )
    };
    let output = compile_text(
        "import java.util.ArrayList;
         import java.util.List;
         class Example extends ArrayList<Integer> {
             static Iterable<? extends Integer> source(Example values) { return values; }
             static long test(Example values, List<? extends Integer> more) {
                 long total = 0;
                 for (long value : source(values)) total += value;
                 for (long value : more) total += value;
                 return total;
             }
         }",
    )
    .unwrap();
    let class = ClassFile::read(&output[0].bytes, release, false).unwrap();
    assert_eq!(
        class.signature.as_deref(),
        Some("Ljava/util/ArrayList<Ljava/lang/Integer;>;")
    );
    let method = class
        .methods
        .iter()
        .find(|method| method.name == "test")
        .unwrap();
    assert_eq!(
        method.signature.as_deref(),
        Some("(LExample;Ljava/util/List<+Ljava/lang/Integer;>;)J")
    );
    assert!(method.code.as_ref().unwrap().bytes.contains(&0xb9)); // invokeinterface

    compile_text(
        "class Example<T extends Number> {
             T first(Iterable<T> values) {
                 for (T item : values) return item;
                 return null;
             }
             static <U> void copy(java.util.Collection<U> values) {
                 for (U item : values) {}
             }
         }",
    )
    .unwrap();

    let error = compile_text(
        "import java.util.List;
         class Example {
             static void invalid(Iterable<List<Integer>> values) {
                 for (List<String> item : values) {}
             }
         }",
    )
    .unwrap_err();
    assert!(format!("{error:#}").contains("incompatible generic assignment"));
}

#[test]
fn preserves_generic_member_owners_in_fields_and_methods() {
    let release = JavaVersion::Java17;
    let cp = ClassPath::with_platform(release);
    let compile_text = |source: &str| {
        compile(
            &[SourceFile {
                file_name: "Example.java",
                text: &source.encode_utf16().collect::<Vec<_>>(),
            }],
            release,
            &cp,
        )
    };
    let result = compile_text(
        "class Outer<T> { class Inner<U> {} }
         abstract class Example<V> {
             Outer<V>.Inner<String> value;
             abstract Outer<V>.Inner<String> copy(Outer<V>.Inner<String> item);
         }",
    )
    .unwrap();
    let output = result
        .iter()
        .find(|class| class.internal_name == "Example")
        .unwrap();
    let file = ClassFile::read(&output.bytes, release, false).unwrap();
    let signature = "LOuter<TV;>.Inner<Ljava/lang/String;>;";
    assert_eq!(file.fields[0].descriptor, "LOuter$Inner;");
    assert_eq!(file.fields[0].signature.as_deref(), Some(signature));
    let copy = file.methods.iter().find(|m| m.name == "copy").unwrap();
    assert_eq!(
        copy.signature.as_ref().unwrap(),
        &format!("({signature}){signature}")
    );
    assert!(
        compile_text(
            "class Outer<T> { static class Inner<U> {} }
         class Example { Outer<String>.Inner<Integer> invalid; }",
        )
        .is_err()
    );
}

#[test]
fn emits_generic_declarations_and_erased_override_bridges() {
    let release = JavaVersion::Java8;
    let class_path = ClassPath::with_platform(release);
    let compile_text = |source: &str| {
        compile(
            &[SourceFile {
                file_name: "Example.java",
                text: &source.encode_utf16().collect::<Vec<_>>(),
            }],
            release,
            &class_path,
        )
    };
    let output = compile_text(
        "interface Mapper<T> { T map(T item); }
         class Example<N extends Number> implements Mapper<String> {
             N number;
             public String map(String item) { return item; }
             static <T extends Number & Comparable<? super T>> T retain(T item) {
                 T copy = item;
                 return copy;
             }
         }",
    )
    .unwrap();
    let mapper = output
        .iter()
        .find(|output| output.internal_name == "Mapper")
        .unwrap();
    let mapper = ClassFile::read(&mapper.bytes, release, false).unwrap();
    assert_eq!(
        mapper
            .methods
            .iter()
            .find(|method| method.name == "map")
            .unwrap()
            .signature
            .as_deref(),
        Some("(TT;)TT;")
    );
    let example = output
        .iter()
        .find(|output| output.internal_name == "Example")
        .unwrap();
    let example = ClassFile::read(&example.bytes, release, false).unwrap();
    assert_eq!(
        example.signature.as_deref(),
        Some("<N:Ljava/lang/Number;>Ljava/lang/Object;LMapper<Ljava/lang/String;>;")
    );
    assert_eq!(example.fields[0].descriptor, "Ljava/lang/Number;");
    assert_eq!(example.fields[0].signature.as_deref(), Some("TN;"));
    let generic = example
        .methods
        .iter()
        .find(|method| method.name == "retain")
        .unwrap();
    assert_eq!(generic.descriptor, "(Ljava/lang/Number;)Ljava/lang/Number;");
    assert_eq!(
        generic.signature.as_deref(),
        Some("<T:Ljava/lang/Number;:Ljava/lang/Comparable<-TT;>;>(TT;)TT;")
    );
    let bridge = example
        .methods
        .iter()
        .find(|method| {
            method.name == "map" && method.descriptor == "(Ljava/lang/Object;)Ljava/lang/Object;"
        })
        .unwrap();
    assert_eq!(
        bridge.access & (crate::java::classfile::BRIDGE | crate::java::classfile::SYNTHETIC),
        crate::java::classfile::BRIDGE | crate::java::classfile::SYNTHETIC
    );
    assert!(bridge.code.as_ref().unwrap().bytes.contains(&0xc0));
    assert!(compile_text("class Example<T> { static T invalid; }").is_err());
    assert!(compile_text("class Example<T extends U, U extends T> {}").is_err());
}

#[test]
fn inherited_parameterized_formal_precedes_raw_covariant_return() {
    let declarations = "
        import java.util.*;
        interface Typed<T> { List<T> values(List<T> input); }
        interface Raw { ArrayList values(List input); }
        interface Both<T> extends Raw, Typed<T> {}
    ";
    compile_inference_example(&format!(
        "{declarations}
         class Example {{
             <V> V typed(Both<V> b, List<V> input) {{ return b.values(input).get(0); }}
             String concrete(Both<String> b, List<String> input) {{ return b.values(input).get(0); }}
             ArrayList raw(Both b, List input) {{ return b.values(input); }}
         }}"
    ))
    .unwrap();
    assert!(compile_inference_example(&format!(
        "{declarations}
         class Example {{
             ArrayList invalid(Both<String> b, List<String> input) {{ return b.values(input); }}
         }}"
    ))
    .is_err());
}

#[test]
fn raw_receiver_keeps_inherited_overloads_with_distinct_erasures() {
    let release = JavaVersion::Java25;
    let platform = ClassPath::with_platform(release);
    let emit = |body: &str| {
        let source = format!(
            "import java.util.EnumMap;
             class Example {{
                 enum Key {{ A }}
                 {body}
             }}"
        );
        compile(
            &[SourceFile {
                file_name: "Example.java",
                text: &source.encode_utf16().collect::<Vec<_>>(),
            }],
            release,
            &platform,
        )
    };
    let output = emit(
        "static Object raw(EnumMap m, Object k, Object v) { return m.put(k, v); }
         static Object specific(EnumMap m, Key k, Object v) { return m.put(k, v); }
         static Object typed(EnumMap<Key, Object> m, Key k, Object v) { return m.put(k, v); }",
    )
    .unwrap();
    let example = output.iter().find(|c| c.internal_name == "Example").unwrap();
    let file = ClassFile::read(&example.bytes, release, false).unwrap();
    for (name, key) in [("raw", "Object"), ("specific", "Enum"), ("typed", "Enum")] {
        let method = file.methods.iter().find(|m| m.name == name).unwrap();
        let [.., 0xb6, hi, lo, 0xb0] = method.code.as_ref().unwrap().bytes.as_slice() else {
            panic!("expected a virtual put call in {name}");
        };
        let (call, _) = file.method_ref(u16::from_be_bytes([*hi, *lo])).unwrap();
        assert_eq!(call.class, "java/util/EnumMap");
        assert_eq!(call.name, "put");
        assert_eq!(
            call.descriptor,
            format!("(Ljava/lang/{key};Ljava/lang/Object;)Ljava/lang/Object;")
        );
    }
    assert!(emit("void bad(EnumMap<Key, Object> m, Object k) { m.put(k, k); }").is_err());
}

#[test]
fn instantiates_generic_calls_and_rejects_an_incompatible_bound() {
    let release = JavaVersion::Java8;
    let class_path = ClassPath::with_platform(release);
    let compile_text = |source: &str| {
        compile(
            &[SourceFile {
                file_name: "Example.java",
                text: &source.encode_utf16().collect::<Vec<_>>(),
            }],
            release,
            &class_path,
        )
    };
    compile_text(
        r#"class Example {
        interface Left { void left(); }
        interface Right { void right(); }
        interface Box<T extends Left> { T get(); }
        interface Items<T extends Number> extends java.util.List<T> {}
        static void read(Box<? extends Right> box, Box<?> any, Items<? super Integer> items) {
            box.get().left();
            box.get().right();
            any.get().left();
            Number value = items.get(0);
        }
    }"#,
    )
    .unwrap();
    let future = r#"import java.util.concurrent.*;
        class Example {
            static String read() {
                CompletableFuture<String> f = CompletableFuture.completedFuture("ok");
                CompletionStage<String> stage = f;
                Future<String> future = f;
                return f.join();
            }
        }"#;
    compile_text(future).unwrap();
    assert!(compile_text(&future.replace("Future<String> future", "Future<Integer> future")).is_err());
    let consumers = r#"class Example {
        static class Box<T> {}
        static <T> void consume(T value, Box<? super T> box) {}
        static <T> void all(Box<? super T>... boxes) {}
        static void check(Box<String> strings, Box<? super Number>[] numbers) {
            consume(null, strings);
            all(numbers);
        }
    }"#;
    compile_text(consumers).unwrap();
    assert!(compile_text(&consumers.replace("consume(null", "consume(1")).is_err());
    let copy = r#"class Example {
        static class Box<E> {}
        static <E> void to(Box<E> dest, Box<? extends E> src) {}
        static <E> void from(Box<? super E> dest, Box<E> src) {}
        static <E> Box<E> filter(Box<E> src) { return src; }
        static <T> void copy(Box<? super T> dest, Box<? extends T> src) {
            to(dest, src);
            from(dest, src);
            Box<? extends T> result = filter(src);
        }
    }"#;
    compile_text(copy).unwrap();
    assert!(compile_text(&copy.replace("to(dest, src)", "to(src, dest)")).is_err());
    assert!(compile_text(&copy.replace("from(dest, src)", "from(src, dest)")).is_err());
    assert!(compile_text(&copy.replace("Box<? extends T> result", "Box<T> result")).is_err());
    let queue = r#"class Example<T> {
        interface Queue<E> {
            void put(E value);
            void enqueue(Example<? extends E> value);
            E get();
        }
        void send(Queue<? super T> queue, T value, Example<Object> other) {
            queue.put(value);
            queue.enqueue(this);
            Object result = queue.get();
        }
    }"#;
    compile_text(queue).unwrap();
    assert!(compile_text(&queue.replace("enqueue(this)", "enqueue(other)")).is_err());
    assert!(compile_text(&queue.replace("Object result", "T result")).is_err());
    let classes = compile_text(
        r#"class Example {
             <T extends Number> Example(T value) {}
             Example() { <Integer>this(1); }
             static <T extends Number & Comparable<? super T>> T number(T value) { return value; }
             static <T> T first(T... values) { return values[0]; }
             static <T> int pick(T value) { return 0; }
             static int pick(String value) { return 1; }
             static int verify() {
                 Integer a = Example.<Integer>number(40);
                 Integer b = number(2);
                 String s = first("answer", "ignored");
                 Example instance = new <Integer> Example(a);
                 return a.intValue() + b.intValue() + s.length() + Example.<Integer>pick(null);
             }
         }"#,
    )
    .unwrap();
    let class = ClassFile::read(&classes[0].bytes, release, false).unwrap();
    let verify = class
        .methods
        .iter()
        .find(|method| method.name == "verify")
        .unwrap();
    let code = &verify.code.as_ref().unwrap().bytes;
    assert!(code.contains(&0xc0)); // checkcast to the instantiated result type
    assert!(code.contains(&0xbd)); // anewarray for the specialized varargs

    let error = compile_text(
        r#"class Example {
             static <T extends Comparable<Integer>> T number(T value) { return value; }
             static String invalid() { return Example.<String>number("wrong"); }
         }"#,
    )
    .unwrap_err();
    assert!(format!("{error:#}").contains("NoApplicableMethod"));
}

#[test]
fn infers_assignment_target_types_after_overload_selection() {
    let release = JavaVersion::Java8;
    let class_path = ClassPath::with_platform(release);
    let compile_text = |source: &str| {
        compile(
            &[SourceFile {
                file_name: "Example.java",
                text: &source.encode_utf16().collect::<Vec<_>>(),
            }],
            release,
            &class_path,
        )
    };
    let classes = compile_text(
        r#"import java.util.*;
        class First implements Runnable { public void run() {} }
        class Second implements Runnable { public void run() {} }
        class Example {
            final List<String> field;
            Example() { field = Collections.emptyList(); }
            static <T> T absent() { return null; }
            static <T> T select(T first, T second) { return first; }
            static <T> ArrayList<T> projected() { return null; }
            static <T extends Comparable<T>> T recursive() { return null; }
            static List<String> empty() { return Collections.emptyList(); }
            static void check() {
                List<String> strings = Collections.emptyList();
                List<Number> numbers = Arrays.asList(1, (double) 2);
                List<Number> wider = Collections.singletonList(1);
                List<? extends CharSequence> wildcard = Collections.emptyList();
                List<String> fromSubclass = projected();
                String[] array = { absent() };
                String recursive = recursive();
                String typed = null;
                typed = (absent());
                Runnable action = select(new First(), new Second());
            }
        }"#,
    )
    .unwrap();
    let example = classes
        .iter()
        .find(|output| output.internal_name == "Example")
        .unwrap();
    let class = ClassFile::read(&example.bytes, release, false).unwrap();
    let check = class
        .methods
        .iter()
        .find(|method| method.name == "check")
        .unwrap();
    assert!(check.code.as_ref().unwrap().bytes.contains(&0xc0)); // checkcast
    assert!(
        compile_text(
            r#"class Example { static <T> T choose(Object x) { return null; }
            static int choose(String x) { return 0; }
            static String invalid() { return choose("value"); } }"#
        )
        .is_err()
    );
    assert!(
        compile_text(
            "import java.util.*; class Example {
            static List<String> invalid() { return Collections.singletonList(1); } }"
        )
        .is_err()
    );
    assert!(
        compile_text(
            "import java.util.*; class Example {
            static List<String> invalid() { return Collections.<Object>emptyList(); } }"
        )
        .is_err()
    );
    assert!(
        compile_text(
            "import java.util.*; class Example {
            final List<String> field;
            Example() { field = Collections.singletonList(1); } }"
        )
        .is_err()
    );
}

#[test]
fn explicit_lambda_parameters_constrain_wildcard_targets() {
    let source = r#"
        class Base {}
        class Child extends Base {}
        class Other {}
        interface Marker {}
        interface Consumer<T> { void accept(T t); }
        class Example {
            Consumer<? extends Base> value = (Child x) -> {};
            Consumer<? extends Base> marked =
                (Consumer<? extends Base> & Marker) (Child x) -> {};
            Consumer<? super Child> lower = (Base n) -> {};
        }"#;
    compile_demo(source, JavaVersion::Java25).unwrap();
    assert!(compile_demo(&source.replace("Child x", "Other x"), JavaVersion::Java25).is_err());
    assert!(compile_demo(&source.replace("Base n", "Other n"), JavaVersion::Java25).is_err());
}

#[test]
fn distinguishes_concrete_generic_formals_in_lambda_overloads() {
    let release = JavaVersion::Java25;
    let classpath = ClassPath::with_platform(release);
    let compile_call = |argument: &str| {
        let text = format!(
            r#"
            import java.util.concurrent.Callable;
            class Example {{
                static String choose(Integer i, Callable<Integer> f) {{ return ""; }}
                static String choose(String s, Callable<String> f) {{ return ""; }}
                String test() {{ return choose(null, {argument}); }}
            }}
        "#
        );
        compile(
            &[SourceFile {
                file_name: "Example.java",
                text: &text.encode_utf16().collect::<Vec<_>>(),
            }],
            release,
            &classpath,
        )
    };
    compile_call("(Callable<String>) null").unwrap();
    compile_call("() -> choose(null, (Callable<String>) null)").unwrap();
    assert!(compile_call("(Callable<Long>) null").is_err());
    assert!(compile_call("null").is_err());
}

#[test]
fn class_transform_specializes_builder_and_element_types() {
    let release = JavaVersion::Java25;
    let classpath = ClassPath::with_platform(release);
    let source = r#"import java.lang.classfile.*;
        class Example {
            void filter(ClassBuilder builder, Interfaces interfaces) {
                builder.withInterfaces(interfaces.interfaces().stream()
                    .filter(entry -> !entry.asInternalName().isEmpty()).toList());
            }
            byte[] transform(ClassModel input) {
                return ClassFile.of().transformClass(input, (builder, element) -> {
                    builder.withVersion(57, 0);
                    builder.with(element);
                });
            }
        }"#;
    let check = |text: &str| {
        compile(
            &[SourceFile {
                file_name: "Example.java",
                text: &text.encode_utf16().collect::<Vec<_>>(),
            }],
            release,
            &classpath,
        )
    };
    check(source).unwrap();
    assert!(check(&source.replace("builder.with(element)", "builder.with(input)")).is_err());
    assert!(check(&source.replace("asInternalName()", "getClassName()")).is_err());
}

fn compile_inference_example(source: &str) -> Result<Vec<ClassOutput>> {
    let release = JavaVersion::Java8;
    compile(
        &[SourceFile {
            file_name: "Example.java",
            text: &source.encode_utf16().collect::<Vec<_>>(),
        }],
        release,
        &ClassPath::with_platform(release),
    )
}

#[test]
fn null_argument_preserves_recursive_intersection_bounds() {
    compile_inference_example(
        "import java.util.Collections;
         class Example {
             static <T extends Number & Comparable<T>> T select(T input) { return input; }
             void call() {
                 Collections.max(null);
                 Number value = select(null);
             }
         }",
    )
    .unwrap();
    assert!(compile_inference_example(
        "import java.util.*;
         class Example {
             void call(List<Number> numbers) { Collections.max(numbers); }
         }"
    )
    .is_err());
}

#[test]
fn infers_empty_sequence_arguments_from_sibling_values() {
    let sequence = r#"class Example {
        static class Seq<T> {}
        static <T> Seq<T> nil() { return null; }
        static <T> Seq<T> cons(T x, Seq<T> tail) { return null; }
        static <A, B extends A> B pick(Seq<A> xs, Seq<B> ys) { return null; }
        void test() { System.out.println(pick(cons("abc", nil()), nil())); }
    }"#;
    compile_inference_example(sequence).unwrap();
}

#[test]
fn infers_dependent_parameters_from_recursive_supertypes() {
    let source = r#"class Example {
        static class A<T extends A<T>> {}
        static class E extends A<E> {}
        static class F<T extends F<T, U>, U extends A<U>> {}
        static class G extends F<G, E> {}
        static <T extends F<T, U>, U extends A<U>> U get(Iterable<T> values) { return null; }
        E test(Iterable<G> values) { return get(values); }
    }"#;
    compile_inference_example(source).unwrap();
    assert!(compile_inference_example(&source.replace("E test", "G test")).is_err());
    let inherited = r#"abstract class Example {
        interface A<T extends A<T>> {}
        interface B extends A<B> {}
        interface C extends B {}
        abstract <T extends A<T>, S extends T> T resolve(S value);
        B test(C value) { return resolve(value); }
    }"#;
    compile_inference_example(inherited).unwrap();
    assert!(compile_inference_example(&inherited.replace("B test", "C test")).is_err());
}

#[test]
fn generic_function_descriptor_accepts_method_reference_but_rejects_lambda() {
    let source = r#"class Example {
        interface Task { <T> void run(); }
        void runTask() {}
        Task task() { return this::runTask; }
    }"#;
    compile_inference_example(source).unwrap();
    assert!(compile_inference_example(&source.replace("this::runTask", "() -> {}")).is_err());
}

#[test]
fn array_get_class_cast_uses_the_erased_receiver_as_upper_bound() {
    let release = JavaVersion::Java25;
    let platform = ClassPath::with_platform(release);
    let source = r#"class Example<T> {
        <Z> Example<Z>[] generic(Example<Z>[] input) {
            Example<Z>[] result = input.getClass().cast(null);
            return result;
        }
        int[][] primitive(int[][] input, Object value) {
            return input.getClass().cast(value);
        }
        String[] reference(String[] input) { return input.getClass().cast(null); }
        int hash(int[] input) { return input.hashCode(); }
    }"#;
    let check = |text: &str| {
        compile(
            &[SourceFile {
                file_name: "Example.java",
                text: &text.encode_utf16().collect::<Vec<_>>(),
            }],
            release,
            &platform,
        )
    };
    let output = check(source).unwrap();
    let file = ClassFile::read(&output[0].bytes, release, false).unwrap();
    for (name, expected) in [("primitive", "[[I"), ("reference", "[Ljava/lang/String;")] {
        let method = file.methods.iter().find(|m| m.name == name).unwrap();
        let [.., 0xc0, high, low, 0xb0] = method.code.as_ref().unwrap().bytes.as_slice() else {
            panic!("expected checkcast and areturn in {name}");
        };
        assert_eq!(file.class_ref(u16::from_be_bytes([*high, *low])).unwrap(), expected);
    }
    assert!(check(&source.replace("String[] reference", "Integer[] reference")).is_err());
    assert!(check(&source.replace("int[][] primitive", "int[] primitive")).is_err());
}

#[test]
fn superclass_qualification_precedes_member_type_scope() {
    let release = JavaVersion::Java25;
    let source = r#"package app;
        class Base { public class app {} }
        class Child extends app.Middle { app.Child field; }
        class Middle extends app.Base { private class app {} app local; }
    "#;
    let classes = compile(
        &[SourceFile {
            file_name: "Example.java",
            text: &source.encode_utf16().collect::<Vec<_>>(),
        }],
        release,
        &ClassPath::with_platform(release),
    )
    .unwrap();
    let read = |name: &str| {
        let output = classes.iter().find(|c| c.internal_name == name).unwrap();
        ClassFile::read(&output.bytes, release, false).unwrap()
    };
    let child = read("app/Child");
    assert_eq!(child.super_class.as_deref(), Some("app/Middle"));
    assert_eq!(child.fields[0].descriptor, "Lapp/Child;");
    let middle = read("app/Middle");
    assert_eq!(middle.super_class.as_deref(), Some("app/Base"));
    assert_eq!(middle.fields[0].descriptor, "Lapp/Middle$app;");
}

#[test]
fn lambda_parameter_type_annotations_and_generic_reference_arguments() {
    let release = JavaVersion::Java25;
    let platform = ClassPath::with_platform(release);
    let source = r#"import java.lang.annotation.*;
        @Retention(RetentionPolicy.RUNTIME) @Target(ElementType.TYPE_USE) @interface Use {}
        class Example {
            interface Task<S> { <S, T> void accept(S x, T y); }
            static class Handler {
                <S, T> Handler(S x, T y) {}
                <S, T> void accept(S x, T y) {}
            }
            Task<String> method(Handler h) { return h::<@Use Object, @Use Object>accept; }
            Task<String> constructor() { return Handler::<@Use Object, @Use Object>new; }
            interface Operation { long apply(int x); }
            Operation operation(long offset) { return (@Use int x) -> x + offset; }
        }"#;
    let check = |text: &str| {
        compile(
            &[SourceFile {
                file_name: "Example.java",
                text: &text.encode_utf16().collect::<Vec<_>>(),
            }],
            release,
            &platform,
        )
    };
    let output = check(source).unwrap();
    let example = output.iter().find(|c| c.internal_name == "Example").unwrap();
    let file = ClassFile::read(&example.bytes, release, false).unwrap();
    let adapter = file
        .methods
        .iter()
        .find(|m| m.descriptor == "(JI)J")
        .unwrap();
    let annotations = adapter.visible_type_annotations.as_deref().unwrap();
    // One METHOD_FORMAL_PARAMETER annotation after a single long capture.
    assert_eq!(&annotations[..5], &[0, 1, 0x16, 1, 0]);
    assert!(
        file.methods
            .iter()
            .any(|m| m.descriptor == "(Ljava/lang/Object;Ljava/lang/Object;)V")
    );
    let wrong_target = source.replace("TYPE_USE", "FIELD").replace("@Use Object", "Object");
    assert!(check(&wrong_target).is_err());
}

#[test]
fn flow_subscribers_retain_their_element_types() {
    let version = JavaVersion::Java25;
    let source = r#"import java.net.http.HttpResponse.BodyHandlers;
        import java.util.concurrent.Flow;
        class Example {
            void test(Flow.Subscriber<CharSequence> subscriber) {
                BodyHandlers.fromLineSubscriber(subscriber);
            }
        }"#;
    let check = |text: &str| compile(
        &[SourceFile { file_name: "Example.java", text: &text.encode_utf16().collect::<Vec<_>>() }],
        version,
        &ClassPath::with_platform(version),
    );
    check(source).unwrap();
    assert!(check(&source.replace("CharSequence", "Integer")).is_err());
}

#[test]
fn infers_checked_exceptions_before_reference_inputs_are_known() {
    let source = r#"class Example {
        interface Action<T, E extends Throwable> { void accept(T t) throws E; }
        static <B, C, E extends Throwable> B inner(Action<C, E> a) { return null; }
        static <T> void outer(Object value) {}
        static <T> void checked(T t) throws Exception {}
        void test() { outer(inner(Example::checked)); }
    }"#;
    compile_inference_example(source).unwrap();
    assert!(compile_inference_example(&source.replace("throws E;", ";")).is_err());
}

#[test]
fn checked_exceptions_follow_the_nested_lambdas_target_interface() {
    let source = r#"import java.util.concurrent.Callable;
        class Example {
            static <T> T identity(T x) { return x; }
            Callable<Number> value = identity(identity(() -> {
                if (true) throw new java.io.IOException();
                return 0;
            }));
        }"#;
    compile_inference_example(source).unwrap();
    let supplier = source.replace("java.util.concurrent.Callable", "java.util.function.Supplier")
        .replace("Callable<Number>", "Supplier<Number>");
    assert!(compile_inference_example(&supplier).is_err());
}

#[test]
fn retains_common_generic_supertypes_in_nested_calls() {
    let projected = r#"abstract class Example<T> {
        abstract <S> S select(S a, S b);
        abstract <S extends Number & Comparable<? extends Number>> void use(Example<S> x);
        void test(Example<Integer> x, Example<Long> y) { use(select(x, y)); }
    }"#;
    compile_inference_example(projected).unwrap();
    assert!(compile_inference_example(&projected.replace("Example<Long>", "Example<String>")).is_err());
}

#[test]
fn infers_return_types_of_nested_block_lambdas() {
    let mapped = r#"import java.util.Optional;
        class Example {
            <T> T identity(T value) { return value; }
            void test() {
                Optional.of("x").map(outer -> {
                    Optional.of(1).map(inner -> identity(outer)).ifPresent(String::trim);
                    return outer.trim();
                }).ifPresent(String::trim);
            }
        }"#;
    compile_inference_example(mapped).unwrap();
    assert!(compile_inference_example(&mapped.replace("identity(outer)", "identity(inner)")).is_err());
}

#[test]
fn wildcard_capture_collapses_only_when_bounds_coincide() {
    let declarations = "
        class Box<T extends Number> { void accept(Box<T> value) {} }
        class Child<T extends Number> extends Box<T> {}
    ";
    compile_inference_example(&format!(
        "{declarations}
         class Example {{
             void call(Box<? super Number> box, Child<? super Number> child) {{
                 Box<Number> first = box;
                 Box<Number> second = child;
                 box.accept(second);
             }}
         }}"
    ))
    .unwrap();
    assert!(compile_inference_example(&format!(
        "{declarations}
         class Example {{
             Box<Number> invalid(Box<? super Integer> box) {{ return box; }}
         }}"
    ))
    .is_err());
}

#[test]
fn mixed_boolean_numeric_conditional_checks_boxed_generic_operands() {
    compile_inference_example(
        "class Example {
             boolean flag;
             Comparable<?> value = flag ? true : 3;
             Comparable<?> reversed() { return flag ? 1 : false; }
         }",
    )
    .unwrap();
    assert!(compile_inference_example(
        "class Example {
             Comparable<Boolean> invalid(boolean flag) { return flag ? true : 3; }
         }"
    )
    .is_err());
}

#[test]
fn conditional_assignments_follow_type_variable_bounds_in_scope() {
    let source = r#"class Example<X, Y extends X> {
        <T, U extends T, V extends U> T choose(boolean condition, U u, V v) {
            T value = condition ? u : v;
            return condition ? v : value;
        }
        X direct(Y value) { return value; }
        <Z extends Y> X viaClass(Z value) { return value; }
        <A, B extends A> A[] array(B[] values) { return values; }
    }"#;
    compile_inference_example(source).unwrap();
    for invalid in [
        source.replace("V extends U", "V"),
        source.replace("X direct", "<X> X direct"),
        source.replace("A[] array(B[]", "B[] array(A[]"),
        source.replace("X direct(Y", "java.util.List<X> direct(java.util.List<Y>"),
    ] {
        assert!(compile_inference_example(&invalid).is_err(), "{invalid}");
    }
}

#[test]
fn infers_dependent_lambda_inputs_independently_of_argument_order() {
    let source = r#"import java.util.function.Function;
        class Example {
            <A, B> void cycle(Function<A, B> f, Function<B, A> g, A seed) {}
            <A, B> void reverse(Function<B, A> g, Function<A, B> f, A seed) {}
            <A, B, C> void chain(Function<C, A> h, Function<B, C> g, Function<A, B> f, A seed) {}
            void test(Integer n) {
                cycle(x -> x, y -> y, n);
                reverse(y -> y, x -> x, n);
                chain(z -> z.trim(), y -> y.toString(), x -> x.length(), "text");
            }
        }"#;
    compile_inference_example(source).unwrap();
    assert!(compile_inference_example(&source.replace("y -> y, n", "y -> new Object(), n")).is_err());
}

#[test]
fn infers_explicit_and_implicit_lambda_bounds() {
    let comparing = r#"import java.util.function.Function;
        class Example {
            static <T, U extends Comparable<? super U>> void compare(
                Function<? super T, ? extends U> f) {}
            void test() {
                compare((String s) -> s.concat(""));
                compare(s -> s.toString());
            }
        }"#;
    compile_inference_example(comparing).unwrap();
    assert!(compile_inference_example(&comparing.replace("s.toString()", "new Object()")).is_err());
}

#[test]
fn captures_deferred_collector_accumulator_types() {
    let grouping = r#"import java.util.List;
        import java.util.Map;
        import java.util.stream.Collectors;
        class Example {
            static class Entry<K,V> { String key() { return ""; } }
            void test(List<? extends Entry<?,?>> values) {
                Map<String,List<Entry<?,?>>> groups = values.stream().collect(
                    Collectors.groupingBy(Entry::key, Collectors.toList()));
            }
        }"#;
    compile_inference_example(grouping).unwrap();
    assert!(compile_inference_example(&grouping.replace("Map<String,", "Map<Integer,")).is_err());
}

#[test]
fn nested_collectors_use_the_invocation_context_for_their_result_type() {
    let source = r#"import java.util.*;
        import java.util.stream.Stream;
        import static java.util.stream.Collectors.*;
        class Example {
            void accept(List<Integer> values) {}
            void test(Stream<Integer> items) {
                List<Integer> values = items.collect(toList());
                List<Integer> copy = items.collect(toCollection(ArrayList::new));
                accept(items.collect(toList()));
                accept(items.collect(toCollection(ArrayList::new)));
            }
        }"#;
    compile_inference_example(source).unwrap();
    let incompatible = source.replace("accept(List<Integer>", "accept(List<String>");
    assert!(compile_inference_example(&incompatible).is_err());
}

#[test]
fn preserves_recursive_bounds_of_captured_results() {
    let captured = r#"class Example {
        class Box<T> {}
        interface Source<X extends Comparable<X>> { Box<X> value(); }
        <Z extends Comparable<? super Z>> void use(Box<Z> value) {}
        void test(Source<?> source) { use(source.value()); }
    }"#;
    compile_inference_example(captured).unwrap();
    assert!(compile_inference_example(&captured.replace(" extends Comparable<X>", "")).is_err());
    assert!(compile_inference_example(&captured.replace("Comparable<X>", "Comparable<String>")).is_err());
}

#[test]
fn constrains_only_unhandled_exceptions_in_functional_arguments() {
    let exceptions = r#"class Example {
        static class A extends Exception {}
        static class B extends Exception {}
        interface Task<E extends Exception> { void run() throws E, B; }
        <E extends Exception> void invoke(Task<E> t) throws E, B { t.run(); }
        void checked() throws A, B {}
        void test() throws A, B { invoke(this::checked); invoke(() -> checked()); }
    }"#;
    compile_inference_example(exceptions).unwrap();
    compile_inference_example(&exceptions.replace("throws E, B", "throws B, E")).unwrap();
    assert!(compile_inference_example(&exceptions.replace("test() throws A, B", "test() throws B")).is_err());
}

#[test]
fn infers_checked_exceptions_after_lambda_inputs_are_known() {
    let nested_throws = r#"import java.util.Optional;
        import java.util.function.Function;
        import java.util.function.BiFunction;
        class Example {
            interface Checked<T,R,E extends Exception> { R run(T x) throws E; }
            interface Pair<T,U,R,E extends Exception> { R run(T x, U y) throws E; }
            static <T,R,E extends Exception> Function<T,R> wrap(Checked<T,R,E> f) throws E { return null; }
            static <T,U,R,E extends Exception> BiFunction<T,U,R> both(Pair<T,U,R,E> f) throws E { return null; }
            String read(String s) throws java.io.IOException, ReflectiveOperationException { return s; }
            void test() throws Exception {
                BiFunction<String,String,Optional<String>> f = both((x,y) -> {
                    return Optional.of(x).map(wrap(z -> read(z)));
                });
            }
        }"#;
    compile_inference_example(nested_throws).unwrap();
    assert!(compile_inference_example(&nested_throws.replace("test() throws Exception", "test()")).is_err());
}

#[test]
fn attributes_nested_invocations_in_each_overload_context() {
    let release = JavaVersion::Java8;
    let class_path = ClassPath::with_platform(release);
    let compile_text = |source: &str| {
        compile(
            &[SourceFile {
                file_name: "Example.java",
                text: &source.encode_utf16().collect::<Vec<_>>(),
            }],
            release,
            &class_path,
        )
    };
    let throwing = r#"class Example {
        interface Action { void run(); }
        interface Producer<T> { T get(); }
        static int pick(Action a) { return 0; }
        static <T> String pick(Producer<T> p) { return ""; }
        String test() { return pick(() -> { throw new AssertionError(); }); }
    }"#;
    compile_text(throwing).unwrap();
    assert!(compile_text(&throwing.replace("T get()", "void get()")).is_err());
    let lambda = r#"import java.util.List;
        class Example {
            interface Transform<T> { T apply(T input); }
            static <T> List<T> map(Transform<T> transform) { return null; }
            static <T> List<T> map(Transform<T> transform, int count) { return null; }
            List<String> result() { return map(x -> x.trim()); }
        }"#;
    compile_text(lambda).unwrap();
    assert!(compile_text(&lambda.replace("x.trim()", "x.length()")).is_err());
    let nested = r#"import java.util.*;
        class Example {
            interface Transform { String apply(String s); }
            static <T> List<List<T>> wrap(List<T> values) { return null; }
            static void use(List<List<Transform>> values) {}
            void run() {
                List<List<Transform>> result = wrap(Arrays.asList(s -> s.trim()));
                use(wrap(Arrays.asList(s -> s.trim())));
            }
        }"#;
    compile_text(nested).unwrap();
    assert!(compile_text(&nested.replace("s.trim()", "s.length()")).is_err());
    let intersections = r#"class Example {
        interface Left {}
        interface Right {}
        static class Pair<T extends Number & Comparable<Number>> {}
        Pair<?> pair = new Pair<>();
        static <S extends Left> S create(int n) { return null; }
        static void use(Right value) {}
        static void use(int value) {}
        void run() { use(create(1)); }
    }"#;
    compile_text(intersections).unwrap();
    assert!(compile_text(&intersections.replace("interface Right {}", "final class Right {}")).is_err());
    let classes = compile_text(
        r#"import java.util.*;
        class Example {
            static <T> T absent() { return null; }
            static <T> T id(T value) { return value; }
            static int consume(List<String> values) { return values.size(); }
            static int overload(String value) { return 1; }
            static int overload(Integer value) { return 2; }
            static int primitive(int value) { return value; }
            static <T extends Number> T bounded(T value) { return value; }
            static int result() {
                String inferred = id(absent());
                List<String> wrapped = Collections.singletonList(absent());
                Integer number = bounded(absent());
                return consume(id(Collections.emptyList())) + overload(id("text")) + primitive(id(4));
            }
        }"#,
    ).unwrap();
    let class = ClassFile::read(&classes[0].bytes, release, false).unwrap();
    let method = class
        .methods
        .iter()
        .find(|method| method.name == "result")
        .unwrap();
    assert!(method.code.as_ref().unwrap().bytes.contains(&0xc0)); // checkcast

    let ambiguous = compile_text(
        "import java.util.*; class Example {
            static int use(List<Integer> values) { return 1; }
            static int use(Collection<String> values) { return 2; }
            static int bad() { return use(Collections.emptyList()); }
        }",
    )
    .unwrap_err();
    assert!(format!("{ambiguous:#}").contains("Ambiguous"));
    let mismatched = compile_text(
        "class Example {
            static int use(String value) { return 1; }
            static <T> T id(T value) { return value; }
            static int bad() { return use(id(27)); }
        }",
    )
    .unwrap_err();
    assert!(format!("{mismatched:#}").contains("NoApplicableMethod"));
}

#[test]
fn attributes_nested_calls_in_constructor_arguments() {
    let compile_text = |source: &str, release| {
        compile(
            &[SourceFile {
                file_name: "Example.java",
                text: &source.encode_utf16().collect::<Vec<_>>(),
            }],
            release,
            &ClassPath::with_platform(release),
        )
    };
    let classes = compile_text(
        "import java.util.*;
        class Parent<T> {
            Parent(T value) {}
            Parent(Number value) {}
        }
        class Lexical<T extends Number> {
            Lexical() { this(Collections.emptyList()); }
            Lexical(List<T> values) {}
        }
        class Example extends Parent<Integer> {
            Example() { super(absent()); }
            static <T> T absent() { return null; }
            static void run() {
                new Parent<Integer>(absent());
                new Lexical<Integer>();
            }
        }",
        JavaVersion::Java8,
    )
    .unwrap();
    let example = classes
        .iter()
        .find(|output| output.internal_name == "Example")
        .unwrap();
    let class = ClassFile::read(&example.bytes, JavaVersion::Java8, false).unwrap();
    let constructor = class
        .methods
        .iter()
        .find(|method| method.name == "<init>")
        .unwrap();
    let code = &constructor.code.as_ref().unwrap().bytes;
    let [0x2a, 0xb8, _, _, 0xc0, _, _, 0xb7, high, low, 0xb1] = code.as_slice() else {
        panic!("unexpected superclass call");
    };
    let (target, interface) = class.method_ref(u16::from_be_bytes([*high, *low])).unwrap();
    assert!(!interface);
    assert_eq!(target.class, "Parent");
    assert_eq!(target.descriptor, "(Ljava/lang/Object;)V");

    let ambiguous = compile_text(
        "class Example {
            Example(String value) {}
            Example(Integer value) {}
            static <T> T absent() { return null; }
            static Example bad() { return new Example(absent()); }
        }",
        JavaVersion::Java8,
    )
    .unwrap_err();
    assert!(format!("{ambiguous:#}").contains("Ambiguous"));

    let mismatch = compile_text(
        "record Example<T>(T value) {
            static <X> X id(X x) { return x; }
            static Example<String> bad() { return new Example<String>(id(10)); }
        }",
        JavaVersion::Java25,
    )
    .unwrap_err();
    assert!(format!("{mismatch:#}").contains("NoApplicableMethod"));
}

#[test]
fn infers_diamond_class_arguments() {
    let compile_text = |source: &str| {
        compile(
            &[SourceFile {
                file_name: "Example.java",
                text: &source.encode_utf16().collect::<Vec<_>>(),
            }],
            JavaVersion::Java8,
            &ClassPath::with_platform(JavaVersion::Java8),
        )
    };
    let source = "
        import java.util.ArrayList;
        import java.util.List;
        class Box<T> {
            T value;
            Box() {}
            Box(T value) { this.value = value; }
            T get() { return value; }
        }
        class FromChild<T> extends Box<T> {}
        class UseBox {
            UseBox(Box<String> box) {}
        }
        class Shadow<T> {
            <T> Shadow(T value) {}
        }
        class Bounded<T extends Number> {
            <U extends T> Bounded(U value) {}
            <U extends T> Bounded() {}
            T get() { return null; }
        }
        class Example {
            static <T> T absent() { return null; }
            static String choose(Box<String> value) { return \"box\"; }
            static Object choose(Object value) { return null; }
            static Box<String> factory() { return new FromChild<>(); }
            static int verify() {
                List<String> list = new ArrayList<>();
                list.add(\"test\");
                Box<Number> widened = new Box<>(1);
                Shadow<String> shadow = new Shadow<>(1);
                Bounded<? extends Number> bounded = new Bounded<>(1);
                Bounded<Integer> unconstrained = new Bounded<>();
                Integer dependent = new Bounded<>(1).get();
                Box<String> nested = new Box<>(absent());
                UseBox consumed = new UseBox(new Box<>());
                String picked = choose(new Box<>());
                return picked.length();
            }
            static int chained() { return new Box<>(\"value\").get().length(); }
        }";
    let classes = compile_text(source).unwrap();
    let output = classes
        .iter()
        .find(|output| output.internal_name == "Example")
        .unwrap();
    let class = ClassFile::read(&output.bytes, JavaVersion::Java8, false).unwrap();
    let chained = class
        .methods
        .iter()
        .find(|method| method.name == "chained")
        .unwrap();
    let code = &chained.code.as_ref().unwrap().bytes;
    let [
        0xbb,
        _,
        _,
        0x59,
        0x13,
        _,
        _,
        0xb7,
        init_hi,
        init_lo,
        0xb6,
        _,
        _,
        0xc0,
        _,
        _,
        0xb6,
        _,
        _,
        0xac,
    ] = code.as_slice()
    else {
        panic!("expected allocation and erased constructor call followed by a String cast");
    };
    let (constructor, _) = class
        .method_ref(u16::from_be_bytes([*init_hi, *init_lo]))
        .unwrap();
    assert_eq!(constructor.class, "Box");
    assert_eq!(constructor.descriptor, "(Ljava/lang/Object;)V");

    for (source, diagnostic) in [
        (
            "class Example { Example m() { return new Example<>(); } }",
            "DiamondOnNonGenericClass",
        ),
        (
            "class Example<T> { <U> Example(U u) {} Example<String> m() { return new <Integer> Example<>(1); } }",
            "diamond cannot be combined",
        ),
        (
            "class Example<T extends Number> { Example(T t) {} Example<?> m() { return new Example<>(\"x\"); } }",
            "NoApplicableMethod",
        ),
        (
            "class Example<T> { Example(T t) {} Example<String> m() { return new Example<>(1); } }",
            "NoApplicableMethod",
        ),
    ] {
        let error = compile_text(source).unwrap_err();
        assert!(format!("{error:#}").contains(diagnostic), "{error:#}");
    }
}

#[test]
fn infers_local_types_for_standalone_initializers() {
    let output = compile_demo(
        "class Example {
            static int test(int limit) {
                var first = 1L;
                var second = (double) 2;
                var items = new int[] { 3, 4 };
                var run = limit > 0 && items.length > 0;
                final var step = 2;
                int total = 0;
                if (run) {
                    for (var i = 0; i < items.length; i++) {
                        total += items[i] * step;
                    }
                }
                return total + (int) first + (int) second;
            }
        }",
        JavaVersion::Java11,
    )
    .unwrap();
    let class = ClassFile::read(&output[0].bytes, JavaVersion::Java11, false).unwrap();
    let code = class
        .methods
        .iter()
        .find(|method| method.name == "test")
        .unwrap()
        .code
        .as_ref()
        .unwrap();
    assert_eq!(code.max_locals, 10);
    assert!(code.stack_map.is_some());
}

#[test]
fn rejects_local_initializers_without_an_inferable_type() {
    for (initializer, expected) in [
        ("(null)", "cannot infer local variable type"),
        ("nothing()", "cannot infer local variable type"),
        ("() -> x", "requires a standalone expression"),
        ("Example::nothing", "requires a standalone expression"),
        ("x + 1", "local variable x may not have been initialized"),
    ] {
        let source = format!(
            "class Example {{ static int x = 3; static void nothing() {{}}
               static void test() {{ var x = {initializer}; }} }}"
        );
        let error = compile_demo(&source, JavaVersion::Java25).unwrap_err();
        assert!(format!("{error:#}").contains(expected), "{error:#}");
    }
}

#[test]
fn inherits_zip_constants_through_public_qualifiers() {
    use crate::java::classfile::{Literal, Number};

    for release in [JavaVersion::Java8, JavaVersion::Java25] {
        let classpath = ClassPath::with_platform(release);
        let compile_source = |source: &str| {
            compile(
                &[SourceFile {
                    file_name: "Example.java",
                    text: &source.encode_utf16().collect::<Vec<_>>(),
                }],
                release,
                &classpath,
            )
        };
        let output = compile_source(
            r#"import static java.util.zip.ZipFile.ENDSIG;
               import static java.util.zip.ZipInputStream.*;
               import static java.util.zip.ZipOutputStream.*;
               class Example {
                   static final long signature = ENDSIG;
                   static final int size = LOCHDR + java.util.zip.ZipEntry.CENHDR
                       + java.util.jar.JarFile.ENDHDR;
               }"#,
        )
        .unwrap();
        let class = ClassFile::read(&output[0].bytes, release, false).unwrap();
        let value = |name: &str| {
            let field = class.fields.iter().find(|field| field.name == name).unwrap();
            class.literal(field.constant.unwrap()).unwrap()
        };
        assert!(matches!(value("signature"), Literal::Number(Number::Long(0x0605_4b50))));
        assert!(matches!(value("size"), Literal::Number(Number::Int(98))));
        assert!(compile_source(
            "import static java.util.zip.ZipConstants.ENDSIG; class Example {}"
        )
        .is_err());
    }
}

#[test]
fn compiles_standard_types_from_runtime_declarations() {
    for release in [JavaVersion::Java8, JavaVersion::Java25] {
        let text = "public class Example {
            public static void main(String[] args) {
                System.out.println(args.length);
                System.out.println(\"platform\".length());
            }
        }"
        .encode_utf16()
        .collect::<Vec<_>>();
        let output = compile(
            &[SourceFile {
                file_name: "Example.java",
                text: &text,
            }],
            release,
            &ClassPath::with_platform(release),
        )
        .unwrap();
        let class = ClassFile::read(&output[0].bytes, release, false).unwrap();
        assert!(class.methods.iter().any(|method| {
            method.name == "main" && method.descriptor == "([Ljava/lang/String;)V"
        }));
    }
}

#[test]
fn observes_standard_module_readability_and_release() {
    let release = JavaVersion::Java11;
    let class_path = ClassPath::with_platform(release);
    let text: Vec<_> = "package sample; import java.net.http.HttpClient;
        public class Example { HttpClient.Builder builder; String label; }"
        .encode_utf16()
        .collect();
    for (directive, succeeds) in [("requires java.net.http;", true), ("", false)] {
        let module: Vec<_> = format!("module sample {{ {directive} }}")
            .encode_utf16()
            .collect();
        let result = compile(
            &[
                SourceFile {
                    file_name: "module-info.java",
                    text: &module,
                },
                SourceFile {
                    file_name: "Example.java",
                    text: &text,
                },
            ],
            release,
            &class_path,
        );
        assert_eq!(result.is_ok(), succeeds, "{result:?}");
    }
    for (release, succeeds) in [(JavaVersion::Java17, false), (JavaVersion::Java21, true)] {
        let text: Vec<_> = "class Example { int f(String s) { return s.indexOf(\"x\", 0, 1); } }"
            .encode_utf16()
            .collect();
        let result = compile(
            &[SourceFile {
                file_name: "Example.java",
                text: &text,
            }],
            release,
            &ClassPath::with_platform(release),
        );
        assert_eq!(result.is_ok(), succeeds, "{result:?}");
    }
}

#[test]
fn appended_sources_resolve_again_without_reparsing_prior_units() {
    let version = JavaVersion::Java25;
    let path = ClassPath::default();
    let mut batch = ParsedSources::new(
        version,
        version,
        Options {
            compiler_release: version,
            parameter_names: false,
            source_file: true,
        },
    )
    .unwrap();
    let files = [
        SourceFile {
            file_name: "Example.java",
            text: &"public class Example { Helper field; }"
                .encode_utf16()
                .collect::<Vec<_>>(),
        },
        SourceFile {
            file_name: "Helper.java",
            text: &"public class Helper {}".encode_utf16().collect::<Vec<_>>(),
        },
    ];
    assert!(batch.compile(&files[..1], &path, &[]).is_err());
    let actual = batch.compile(&files[1..], &path, &[]).unwrap();
    let expected = compile(&files, version, &path).unwrap();
    assert_eq!(actual.len(), 2);
    for (a, b) in actual.iter().zip(&expected) {
        assert_eq!(a.internal_name, b.internal_name);
        assert_eq!(a.source_index, b.source_index);
        assert_eq!(a.bytes, b.bytes);
    }
    let broken = SourceFile {
        file_name: "Broken.java",
        text: &"class Broken { \\u0! }".encode_utf16().collect::<Vec<_>>(),
    };
    let error = batch.compile(&[broken], &path, &[]).unwrap_err();
    let diagnostic = error.downcast_ref::<CompileError>().unwrap();
    assert_eq!(diagnostic.source_index, 2);
    assert_eq!(diagnostic.span.unwrap().start, 18);
}

#[test]
fn debug_tables_record_lines_and_live_source_variables() {
    let release = JavaVersion::Java25;
    let path = ClassPath::with_platform(release);
    let text = concat!(
        "class Example {\r\n",
        "  long compute(long x, java.util.List<String> values) {\r\n",
        "    var sum = x + values.size();\r\n",
        "    return sum;\r\n",
        "  }\r\n",
        "}",
    ).encode_utf16().collect::<Vec<_>>();
    for (lines, variables) in [(true, true), (true, false), (false, true), (false, false)] {
        let options = Options { compiler_release: release, parameter_names: false, source_file: true };
        let mut sources = ParsedSources::new(release, release, options).unwrap();
        sources.enable_debug_info(lines, variables);
        let classes = sources.compile(
            &[SourceFile { file_name: "Example.java", text: &text }],
            &path,
            &[],
        ).unwrap();
        let (file, model) = ClassFile::read_model(&classes[0].bytes).unwrap();
        let index = file.methods.iter().position(|m| m.name == "compute").unwrap();
        let code = &model.code[index];
        assert!(code.character_ranges.is_empty());
        if lines {
            assert_eq!(code.raw_lines.iter().map(|row| row.1).collect::<Vec<_>>(), [3, 4]);
        } else {
            assert!(code.raw_lines.is_empty());
        }
        if !variables {
            assert!(code.variables.is_empty());
            continue;
        }
        let end = file.methods[index].code.as_ref().unwrap().bytes.len();
        let vars = &code.variables;
        assert_eq!(vars.len(), 5);
        for (name, descriptor, slot) in [
            ("this", "LExample;", 0),
            ("x", "J", 1),
            ("values", "Ljava/util/List;", 3),
            ("sum", "J", 4),
        ] {
            let var = vars.iter().find(|v| !v.generic && v.name == name).unwrap();
            assert_eq!((var.descriptor.as_str(), var.slot, var.end), (descriptor, slot, end));
            assert_eq!(var.start == 0, name != "sum");
        }
        let generic = vars.iter().find(|v| v.generic).unwrap();
        assert_eq!(generic.name, "values");
        assert_eq!(generic.descriptor, "Ljava/util/List<Ljava/lang/String;>;");
        assert_eq!((generic.start, generic.end, generic.slot), (0, end, 3));
    }
}

#[test]
fn debug_signatures_omit_nested_intersections() {
    use crate::java::compiler::signature::{Argument, Type};
    let intersection = Type::Intersection(vec![
        Type::class("java/lang/Number"),
        Type::class("java/lang/Comparable"),
    ]);
    let list = Type::Class {
        name: "java/util/List".into(),
        arguments: vec![Argument::Extends(intersection)],
        owner: None,
    };
    assert!(!list.is_denotable());
    assert!(!Type::Array(Box::new(list)).is_denotable());
}

#[test]
fn character_ranges_track_conditional_bytecode_and_source_columns() {
    let release = JavaVersion::Java25;
    let text = "class Example { static int f(int n) {\r\n\tif (n > 0) return 1;\n\treturn 0;\n} }"
        .encode_utf16()
        .collect::<Vec<_>>();
    let classpath = ClassPath::with_platform(release);
    for enabled in [false, true] {
        let options = Options { compiler_release: release, parameter_names: false, source_file: true };
        let mut sources = ParsedSources::new(release, release, options).unwrap();
        if enabled {
            sources.enable_character_ranges();
        }
        let output = sources.compile(
            &[SourceFile { file_name: "Example.java", text: &text }],
            &classpath,
            &[],
        ).unwrap();
        let (file, model) = ClassFile::read_model(&output[0].bytes).unwrap();
        let index = file.methods.iter().position(|m| m.name == "f").unwrap();
        let code = &file.methods[index].code.as_ref().unwrap().bytes;
        let rows = &model.code[index].character_ranges;
        if !enabled {
            assert!(rows.is_empty());
            continue;
        }
        assert!(rows.iter().all(|r| r.start <= r.end && usize::from(r.end) < code.len()));
        assert!(rows.iter().any(|r| r.flags == ranges::BLOCK));
        assert!(rows.iter().any(|r| r.flags & ranges::FLOW_TARGET != 0));
        assert!(rows.iter().any(|r| r.flags == ranges::FLOW_CONTROLLER));
        let branch = rows.iter().find(|r| r.flags == ranges::BRANCH_TRUE).unwrap();
        assert_eq!(branch.end - branch.start, 2);
        assert_eq!(code[usize::from(branch.end) + 1], 0xc8);
        let last = rows.iter().find(|r| r.source_start == (3 << 10) + 9).unwrap();
        assert_eq!(last.source_end, (3 << 10) + 18);
        assert_eq!(last.flags, ranges::STATEMENT);
        assert_eq!(code[usize::from(last.end)], 0xac);
    }
}

#[test]
fn character_ranges_omit_overlong_columns_but_recover_after_newline() {
    let text = format!("{}\nabc", "x".repeat(1024)).encode_utf16().collect::<Vec<_>>();
    let map = ranges::Positions::new(&text);
    use crate::java::compiler::Span;
    assert_eq!(map.range(Span { start: 0, end: 1024 }), None);
    assert_eq!(map.range(Span { start: 1025, end: 1028 }), Some((2049, 2052)));
}

#[test]
fn class_transform_lambda_switches_on_element_subtypes() {
    let release = JavaVersion::Java25;
    let classpath = ClassPath::with_platform(release);
    let source = r#"import java.lang.classfile.*;
        import java.lang.classfile.attribute.RuntimeVisibleAnnotationsAttribute;
        import java.lang.classfile.attribute.RuntimeInvisibleAnnotationsAttribute;
        class Example {
            static MethodTransform methods = (b, e) -> {
                if (!(e instanceof RuntimeVisibleAnnotationsAttribute ||
                      e instanceof RuntimeInvisibleAnnotationsAttribute)) b.with(e);
            };
            static FieldTransform fields = (b, e) -> {
                if (!(e instanceof RuntimeVisibleAnnotationsAttribute ||
                      e instanceof RuntimeInvisibleAnnotationsAttribute)) b.with(e);
            };
            byte[] transform(ClassModel input) {
                return ClassFile.of().transformClass(input, (builder, element) -> {
                    switch (element) {
                        case MethodModel m -> builder.transformMethod(m, methods);
                        case FieldModel f -> builder.transformField(f, fields);
                        case ClassFileVersion v -> builder.withVersion(v.majorVersion() + 1, 0);
                        default -> builder.with(element);
                    }
                });
            }
        }"#;
    let compile_source = |text: &str| compile(
        &[SourceFile { file_name: "Example.java", text: &text.encode_utf16().collect::<Vec<_>>() }],
        release,
        &classpath,
    );
    compile_source(source).unwrap();
    assert!(compile_source(&source.replace("transformMethod(m, methods)", "transformMethod(m, fields)")).is_err());
}

#[test]
fn unbound_reference_uses_the_type_variable_bound() {
    let release = JavaVersion::Java25;
    let classpath = ClassPath::with_platform(release);
    let source = r#"import java.util.Collection;
        import java.util.Comparator;
        class Example {
            <T> void order(Collection<T> items, Comparator<T> comparator) {}
            <T extends Comparable> void sort(Collection<T> items) {
                order(items, T::compareTo);
            }
        }"#;
    let check = |text: &str| compile(
        &[SourceFile { file_name: "Example.java", text: &text.encode_utf16().collect::<Vec<_>>() }],
        release,
        &classpath,
    );
    check(source).unwrap();
    assert!(check(&source.replace(" extends Comparable", "")).is_err());
}

#[test]
fn local_receiver_hides_same_named_type_variable_in_a_method_reference() {
    compile_inference_example(
        r#"class Example {
            interface Getter { int get(); }
            <T extends Comparable> Getter getter(String T) { return T::length; }
        }"#,
    ).unwrap();
}

#[test]
fn nested_explicit_lambda_parameter_constrains_wildcard_and_sibling_argument() {
    let source = r#"import java.util.List;
        class Example {
            interface Sink<T> { void accept(List<? extends T> items); }
            <Z> void send(Sink<? extends Z> sink, Z marker) {}
            void test() { send((List<? extends String> p) -> {}, 1); }
        }"#;
    compile_inference_example(source).unwrap();
    let incompatible = source.replace("<Z>", "<Z extends Number>");
    assert!(compile_inference_example(&incompatible).is_err());
}

#[test]
fn nested_lambda_wildcards_must_agree_at_all_occurrences() {
    let source = r#"import java.util.List;
        class Example {
            interface Both<X> { void accept(List<X> items, X[] array); }
            Both<?> value = (List<String> names, String[] array) -> {};
        }"#;
    compile_inference_example(source).unwrap();
    assert!(compile_inference_example(&source.replace("String[]", "Integer[]")).is_err());
}

#[test]
fn event_inherits_object_members_without_exporting_its_internal_parent() {
    for release in [JavaVersion::Java17, JavaVersion::Java25] {
        let path = ClassPath::with_platform(release);
        let check = |source: &str| {
            compile(
                &[SourceFile {
                    file_name: "Example.java",
                    text: &source.encode_utf16().collect::<Vec<_>>(),
                }],
                release,
                &path,
            )
        };
        check("class Example extends jdk.jfr.Event { String label() { begin(); return toString(); } }").unwrap();
        assert!(check("class Example { jdk.internal.event.Event event; }").is_err());
    }
}

#[test]
fn infers_dependent_result_from_a_deferred_collector() {
    let source = r#"import java.util.*;
        import java.util.function.*;
        import java.util.stream.*;
        abstract class Example {
            interface Group<K,V> { Stream<V> values(); }
            abstract <K,V> Group<K,V> create();
            abstract <T,K,V,M extends Group<K,V>> Collector<T,?,M> collectWith(
                Function<? super T,? extends K> key,
                Function<? super T,? extends Stream<? extends V>> values, Supplier<M> factory);
            Object run(Map<String,Group<?,?>> map) {
                return map.entrySet().stream().collect(collectWith(
                    Map.Entry::getKey, e -> e.getValue().values(), this::create));
            }
        }"#;
    compile_inference_example(source).unwrap();
    assert!(compile_inference_example(&source.replace("Object run", "String run")).is_err());
}

#[test]
fn java10_processing_api_uses_major_54_and_excludes_java11_http() {
    let release = JavaVersion::Java10;
    let path = ClassPath::with_platform(release);
    let check = |source: &str| {
        compile(
            &[SourceFile {
                file_name: "Example.java",
                text: &source.encode_utf16().collect::<Vec<_>>(),
            }],
            release,
            &path,
        )
    };
    let output = check("class Example {
        void inspect(javax.annotation.processing.ProcessingEnvironment env) {
            env.getElementUtils().getTypeElement(\"Example\");
        }
    }").unwrap();
    assert_eq!(&output[0].bytes[6..8], &[0, 54]);
    assert!(check("class Example { java.net.http.HttpClient client; }").is_err());
}

#[test]
fn exact_method_reference_prefers_value_descriptor_over_void() {
    let source = r#"class Example {
        interface Action { void run(); }
        interface Get<T> { T get(); }
        void choose(Action action) {}
        String choose(Get<?> supplier) { return ""; }
        static int number() { return 1; }
        String test() { return choose(Example::number); }
    }"#;
    compile_inference_example(source).unwrap();
    assert!(compile_inference_example(&source.replace("int number()", "int number(int... x)")).is_err());
}

#[test]
fn unbound_method_reference_infers_receiver_without_a_sibling_argument() {
    let source = r#"class Example {
        <T> void register(java.util.Comparator<? super T> comparator) {}
        <C extends Comparable<? super C>> void choose() {
            register(C::compareTo);
        }
    }"#;
    compile_inference_example(source).unwrap();
    assert!(compile_inference_example(&source.replace("C::compareTo", "C::missing")).is_err());
}

#[test]
fn module_attribute_lookup_preserves_the_mapper_type() {
    let release = JavaVersion::Java25;
    let path = ClassPath::with_platform(release);
    let source = r#"import java.lang.classfile.*;
        import java.lang.classfile.attribute.*;
        class Example {
            ModuleAttribute read(java.nio.file.FileSystem fs) throws java.io.IOException {
                ClassModel model = ClassFile.of().parse(fs.getPath("module-info.class"));
                return model.findAttribute(Attributes.module()).orElseThrow();
            }
        }"#;
    let check = |text: &str| {
        compile(
            &[SourceFile {
                file_name: "Example.java",
                text: &text.encode_utf16().collect::<Vec<_>>(),
            }],
            release,
            &path,
        )
    };
    check(source).unwrap();
    assert!(check(&source.replace("Attributes.module()", "Attributes.modulePackages()")).is_err());
}

#[test]
fn consumer_inference_intersects_caller_variable_and_interface() {
    let source = r#"class Example {
        interface Box<T> { T get(); }
        <I> Box<I> both(Box<? super I> x, Box<? super I> y) { return null; }
        <E extends Cloneable> void consume(Box<? super E> box) {}
        <T> void test(Box<T> a, Box<Cloneable> b, Box<? super T> c) {
            T first = both(a, b).get();
            Cloneable second = both(b, a).get();
            consume(c);
        }
    }"#;
    compile_inference_example(source).unwrap();
    let unrelated = source.replace("Box<T> a", "Box<String> a");
    assert!(compile_inference_example(&unrelated).is_err());
}

#[test]
fn consumer_upper_bound_constrains_a_dependent_type_parameter() {
    let source = r#"abstract class Example {
        interface Job<E extends Exception> {}
        static class Problem extends Exception {}
        static class Queue<E extends Exception, J extends Job<E>> {}
        interface Order<X> {}
        abstract <E extends Exception, J extends Job<E>> Queue<E, J> make(Order<? super J> order);
        void test(Order<Job<Problem>> order) {
            Queue<Problem, Job<Problem>> result = make(order);
        }
    }"#;
    compile_inference_example(source).unwrap();
    let incompatible = source.replace("Order<Job<Problem>>", "Order<Job<Exception>>");
    assert!(compile_inference_example(&incompatible).is_err());
}

#[test]
fn target_upper_bound_constrains_inherited_type_arguments() {
    let source = r#"import java.util.List;
        import java.util.ArrayList;
        abstract class Example {
            interface Words extends Iterable<String> {}
            abstract <T, R extends List<T>> R list();
            abstract <T, R extends Iterable<T>> R items();
            ArrayList<String> strings = list();
            Words words = items();
        }"#;
    compile_inference_example(source).unwrap();
    let incompatible = source.replace("<T, R extends List", "<T extends Number, R extends List");
    assert!(compile_inference_example(&incompatible).is_err());
}

#[test]
fn receiver_specializes_class_variable_used_only_in_throws() {
    let source = r#"class Task<E extends Exception> {
            void run() throws E {}
        }
        class Example {
            void unchecked(Task<NullPointerException> task) { task.run(); }
            void checked(Task<java.io.IOException> task) throws java.io.IOException { task.run(); }
        }"#;
    compile_inference_example(source).unwrap();
    let unhandled = source.replace("throws java.io.IOException", "");
    let error = compile_inference_example(&unhandled).err().unwrap();
    assert!(format!("{error:#}").contains("unreported checked exception Ljava/io/IOException;"));
}

#[test]
fn nested_identity_factory_projects_its_input_onto_a_covariant_result() {
    let source = r#"import java.util.*;
        import java.util.function.*;
        import java.util.stream.Stream;
        class Example {
            interface Rows<T> extends Stream<T> {
                <U> List<U> flatten(Function<? super T, ? extends Collection<U>> f);
            }
            static <T> void process(Supplier<Stream<T>> input, Consumer<Supplier<Rows<T>>> use) {}
            void test(List<List<String>> rows) {
                process(rows::stream, source -> {
                    List<String> result = source.get().flatten(Function.identity());
                });
            }
        }"#;
    compile_inference_example(source).unwrap();
    let incompatible = source.replace("List<String> result", "List<Integer> result");
    assert!(compile_inference_example(&incompatible).is_err());
}

#[test]
fn identity_factory_preserves_collection_bound_with_only_an_object_target() {
    let source = r#"import java.util.*;
        import java.util.function.*;
        import java.util.stream.Stream;
        class Example {
            interface MyStream<T> extends Stream<T> {
                <U> List<U> toFlatList(Function<? super T, ? extends Collection<U>> mapper);
            }
            static class MyStreamSupplier<T> {
                public MyStream<T> get() { return null; }
            }
            public static <T> void myStream(Supplier<Stream<T>> base, Consumer<MyStreamSupplier<T>> consumer) {}
            public static void assertEquals(Object expected, Object actual) {}
            public void test() {
                List<List<String>> strings = Arrays.asList();
                List<String> expectedList = Arrays.asList();
                myStream(strings::stream, supplier -> {
                    assertEquals(expectedList, supplier.get().toFlatList(Function.identity()));
                });
            }
        }"#;
    compile_inference_example(source).unwrap();
    // A String cannot serve as the Collection returned by the mapper.
    let incompatible = source.replace("List<List<String>> strings", "List<String> strings");
    assert!(compile_inference_example(&incompatible).is_err());
}

#[test]
fn nested_diamond_takes_type_from_a_sibling_with_a_concrete_input() {
    let source = r#"import java.util.*;
        class Example {
            <T> Set<T> pass(Set<T> input) { return input; }
            <T> T first(Set<T> left, Set<T> right) { return null; }
            int test() { return first(LEFT, RIGHT).length(); }
        }"#;
    let chain = |ty: &str| {
        (0..4).fold(format!("new HashSet<{ty}>()"), |arg, _| format!("pass({arg})"))
    };
    for (a, b) in [("", "String"), ("String", "")] {
        compile_inference_example(&source.replace("LEFT", &chain(a)).replace("RIGHT", &chain(b)))
            .unwrap();
    }
    let incompatible = source.replace("LEFT", "pass(new HashSet<Integer>())")
        .replace("RIGHT", "pass(new HashSet<String>())");
    assert!(compile_inference_example(&incompatible).is_err());
}

#[test]
fn override_equivalent_returns_prefer_the_parameterized_subtype() {
    let source = r#"import java.util.*;
        interface Raw { List values(); }
        interface Typed<T> { List<T> values(); }
        interface Wide { List<?> values(); }
        interface Narrow { ArrayList values(); }
        interface Both<T> extends Raw, Typed<T> {}
        interface Reverse<T> extends Typed<T>, Raw {}
        interface Specific<T> extends Wide, Typed<T> {}
        interface Mixed<T> extends Typed<T>, Narrow {}
        class Example {
            String test(Both<String> a, Reverse<String> b, Specific<String> c) {
                String x = a.values().get(0);
                String y = b.values().get(0);
                return c.values().get(0);
            }
            <T> T read(Both<T> a) { return a.values().get(0); }
            ArrayList narrow(Mixed<Integer> m) { return m.values(); }
        }"#;
    compile_inference_example(source).unwrap();
    assert!(compile_inference_example(&source.replace("String x", "Integer x")).is_err());
}

#[test]
fn projection_preserves_a_shared_capture_in_invariant_and_covariant_positions() {
    let source = r#"class Example {
        interface Pair<A,B> {}
        static class Same<T> implements Pair<T,T> {}
        static class Different<A,B> implements Pair<A,B> {}
        <X> void accept(Pair<? extends X,X> pair) {}
        void test(Same<?> pair, Same<? extends Number> numbers) {
            accept(pair);
            accept(numbers);
        }
    }"#;
    compile_inference_example(source).unwrap();
    for distinct in ["Different<?,?>", "Pair<?,?>"] {
        assert!(compile_inference_example(&source.replace("Same<?>", distinct)).is_err());
    }
}

#[test]
fn nested_factory_keeps_its_result_type_without_constraining_siblings() {
    let source = r#"class Example {
        static class Seq<T> {
            int count() { return 0; }
            Seq<T> add(T value) { return this; }
        }
        static <T> Seq<T> empty() { return null; }
        static <T> T identity(T x) { return x; }
        static <T> Seq<T> add(T x, Seq<T> seq) { return seq; }
        void test() {
            int n = identity(empty()).count();
            identity(empty()).add("abc");
            Seq<String> a = identity(empty());
            Seq<String> b = add("str", identity(empty()));
            Seq<String> c = add("str", empty());
        }
    }"#;
    compile_inference_example(source).unwrap();
    let incompatible = source.replace("Seq<String> a", "String a");
    assert!(compile_inference_example(&incompatible).is_err());
}

#[test]
fn omitted_varargs_allow_capture_of_the_fixed_parameter() {
    let source = r#"class Example {
        interface Box<T> {}
        interface Sink { <T> void put(Box<T> box, T... values); }
        void test(Sink sink, Box<? extends Number> box) { sink.put(box); }
    }"#;
    compile_inference_example(source).unwrap();
    let unsafe_write = source.replace("sink.put(box)", "sink.put(box, 1)");
    assert!(compile_inference_example(&unsafe_write).is_err());
}

#[test]
fn conditional_generic_calls_use_the_target_to_bind_each_function_argument() {
    let source = r#"import java.util.Comparator;
        class Example {
            interface Mapper<T,U> { U key(T value); }
            interface Rows<T> { Rows<T> sort(Comparator<? super T> comparator); }
            static class Item { String name() { return ""; } }
            <T,U extends Comparable<? super U>> Comparator<T> by(Mapper<T,U> mapper) {
                return null;
            }
            void test(Rows<Item> rows, boolean flag) {
                Rows<Item> result = rows.sort(flag ? by(Item::name) : by(x -> x.name()));
                test(rows.sort((flag ? by(x -> x.name()) : by(Item::name))), true);
            }
        }"#;
    compile_inference_example(source).unwrap();
    let invalid = source.replace("x.name()", "x.missing()");
    assert!(compile_inference_example(&invalid).is_err());
}

#[test]
fn nested_conditional_references_wait_for_the_outer_invocation_target() {
    let source = r#"import java.util.function.Consumer;
        class Example {
            <T> void apply(Consumer<T> sink, T input) {}
            <T> T identity(T input) { return input; }
            void write(String s) {}
            void write(Integer i) {}
            void test(boolean flag) {
                apply(flag ? identity(flag ? this::write : this::write) : this::write, "str");
            }
        }"#;
    compile_inference_example(source).unwrap();
    let ambiguous = source.replace("\"str\"", "new Object()");
    assert!(compile_inference_example(&ambiguous).is_err());
}

#[test]
fn empty_try_blocks_do_not_duplicate_nested_finally_bodies() {
    let source = format!(
        "class Example {{ int f() {{ {} return 42; {} }} }}",
        "try {} finally {".repeat(18),
        "}".repeat(18),
    );
    let classes = compile_demo(&source, JavaVersion::Java25).unwrap();
    assert!(classes[0].bytes.len() < 4096);
    assert!(compile_demo(&source.replace("return 42;", "return unknown;"), JavaVersion::Java25).is_err());
}

#[test]
fn string_based_class_lookup_declares_class_not_found() {
    for arguments in ["name", "name, false, null"] {
        let call = format!("Class.forName({arguments});");
        let handled = format!("class Example {{
            void load(String name) {{
                try {{ {call} }} catch (ClassNotFoundException e) {{}}
            }}
        }}");
        compile_inference_example(&handled).unwrap();
        let unchecked = format!("class Example {{ void load(String name) {{ {call} }} }}");
        assert!(compile_inference_example(&unchecked).is_err());
    }
}

#[test]
fn recursive_nonminimal_supertypes_are_not_expanded_during_inference() {
    let source = r#"abstract class Example {
        interface I<T> {}
        interface A<T> extends I<A<A<T>>> {}
        abstract <T> T choose(T a, T b);
        void run(A<Integer> a, A<String> b) { A<?> value = choose(a, b); }
    }"#;
    compile_inference_example(source).unwrap();
    assert!(compile_inference_example(&source.replace("A<?> value", "A<String> value")).is_err());
}

#[test]
fn path_factories_accept_zero_or_more_trailing_segments() {
    let source = r#"import java.nio.file.*;
        class Example {
            Path file = Paths.get("file");
            Path nested = Paths.get("dir", "sub", "file");
        }"#;
    compile_inference_example(source).unwrap();
    assert!(compile_inference_example(&source.replace("get(\"file\")", "get()")).is_err());
}

#[test]
fn reflective_construction_preserves_class_parameter_and_varargs() {
    let source = r#"class Example {
        <W> W construct(Class<W> type, byte[] data) throws Exception {
            return type.getConstructor(byte[].class).newInstance(data);
        }
    }"#;
    compile_inference_example(source).unwrap();
    assert!(compile_inference_example(&source.replace("<W> W construct", "<W> Integer construct")).is_err());
}

#[test]
fn primitive_switch_patterns_require_preview_and_mark_the_class() {
    let release = JavaVersion::Java25;
    let source = r#"class Example {
        int select(int x) {
            return switch (x) { case byte b -> b; case Integer i -> i; };
        }
        int boxed(Byte x) {
            return switch (x) { case Byte b -> 1; case short s -> s; };
        }
        int constants(Byte x) {
            return switch (x) { case Byte b -> 1; case (short) 0 -> 2; };
        }
    }"#;
    let text = source.encode_utf16().collect::<Vec<_>>();
    let files = [SourceFile { file_name: "Example.java", text: &text }];
    let path = ClassPath::with_platform(release);
    assert!(compile(&files, release, &path).is_err());
    let mut parsed = ParsedSources::new(release, release, Options {
        compiler_release: release, parameter_names: false, source_file: true,
    }).unwrap();
    parsed.enable_preview();
    let output = parsed.compile(&files, &path, &[]).unwrap();
    assert_eq!(&output[0].bytes[4..8], &[255, 255, 0, 69]);
}

#[test]
fn standalone_switch_yield_keeps_captured_rule_locals() {
    let source = r#"class Example {
        void run(Object o) {
            Runnable r = () -> {
                var task = switch (o) {
                    default -> {
                        Integer i = 42;
                        yield new Runnable() { public void run() { i.toString(); } };
                    }
                };
                task.run();
            };
        }
    }"#;
    let release = JavaVersion::Java25;
    compile(
        &[SourceFile {
            file_name: "Example.java",
            text: &source.encode_utf16().collect::<Vec<_>>(),
        }],
        release,
        &ClassPath::with_platform(release),
    ).unwrap();
}

#[test]
fn switch_argument_allows_local_types_in_separate_rules() {
    let source = r#"class Example {
        void take(int n) {}
        void test(int i) {
            take(switch (i) {
                case 1 -> { class Local { static int n() { return 1; } } yield Local.n(); }
                case 2 -> { record Pair(int n) {} yield new Pair(2).n(); }
                default -> throw new AssertionError();
            });
        }
    }"#;
    let release = JavaVersion::Java25;
    compile(
        &[SourceFile {
            file_name: "Example.java",
            text: &source.encode_utf16().collect::<Vec<_>>(),
        }],
        release,
        &ClassPath::with_platform(release),
    ).unwrap();
}

#[test]
fn wildcard_enclosing_type_retains_the_callers_upper_bound() {
    let source = r#"class Example<E> {
        class Inner { E get() { return null; } }
        void read(Example<? extends E>.Inner inner) { E entry = inner.get(); }
    }"#;
    compile_inference_example(source).unwrap();
    assert!(compile_inference_example(&source.replace("? extends E", "? super E")).is_err());
}

#[test]
fn http_future_chain_infers_body_type_from_method_reference() {
    let version = JavaVersion::Java25;
    let source = r#"import java.net.http.*;
        import java.util.concurrent.*;
        class Example {
            void test(HttpClient client, HttpRequest request) {
                CompletableFuture<String> text = client.sendAsync(request, HttpResponse.BodyHandlers.ofString())
                    .thenApply(HttpResponse::body);
                text.thenAccept(System.out::println).join();
                CopyOnWriteArrayList<String> lines = new CopyOnWriteArrayList<>();
                text.thenAccept(lines::add);
            }
        }"#;
    let path = ClassPath::with_platform(version);
    let check = |text: &str| compile(
        &[SourceFile { file_name: "Example.java", text: &text.encode_utf16().collect::<Vec<_>>() }],
        version,
        &path,
    );
    check(source).unwrap();
    assert!(check(&source.replace("CompletableFuture<String>", "CompletableFuture<Integer>")).is_err());
}
