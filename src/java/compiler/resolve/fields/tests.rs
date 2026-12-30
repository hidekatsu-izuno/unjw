use super::*;
use crate::java::{
    JavaVersion,
    compiler::{
        classpath::ClassPath,
        enter::{Source, enter},
        syntax::parse_compilation_unit,
        tokenize,
    },
};

fn parsed(text: &str, release: JavaVersion) -> syntax::CompilationUnit {
    let utf16: Vec<_> = text.encode_utf16().collect();
    parse_compilation_unit(&tokenize(&utf16, release)).unwrap()
}

fn source<'a>(file_name: &'a str, tree: &'a syntax::CompilationUnit) -> Source<'a> {
    Source {
        file_name,
        module: None,
        tree,
    }
}

fn simple() -> FieldQualifier {
    FieldQualifier::Simple {
        static_context: false,
    }
}

#[test]
fn field_references_use_the_qualifier_and_erase_the_declaration_type() {
    let release = JavaVersion::Java8;
    let base = parsed(
        "package p; interface Mark {} class Bound {} public class Base<T extends Bound & Mark> { public T[] values[]; public static int shared; }",
        release,
    );
    let child = parsed("package p; public class Child extends Base {}", release);
    let app = parsed(
        "package q; import p.Child; class App extends Child {}",
        release,
    );
    let sources = [
        source("Base.java", &base),
        source("Child.java", &child),
        source("App.java", &app),
    ];
    let declarations = enter(&sources, release);
    let classpath = ClassPath::default();
    let resolver = Resolver::new(&sources, &declarations, &classpath);
    let base = Class::Source(declarations.canonical_type(None, "p.Base").unwrap());
    let child = Class::Source(declarations.canonical_type(None, "p.Child").unwrap());
    let app = declarations.sources()[2].top_level_types[0];
    let bare = resolver.resolve_field(app, simple(), "values").unwrap();
    assert_eq!(bare.field.declaring_class, base);
    assert_eq!(bare.qualifying_class, Class::Source(app));
    assert_eq!(bare.descriptor, "[[Lp/Bound;");
    let qualified = resolver
        .resolve_field(app, FieldQualifier::Expression(child), "values")
        .unwrap();
    assert_eq!(qualified.qualifying_class, child);
    assert_eq!(qualified.field, bare.field);
    let parent = resolver
        .resolve_field(app, FieldQualifier::Super(app), "values")
        .unwrap();
    assert_eq!(parent, qualified);
    let shared = resolver
        .resolve_field(app, FieldQualifier::Type(child), "shared")
        .unwrap();
    assert_eq!(
        (shared.qualifying_class, shared.descriptor.as_str()),
        (child, "I")
    );
    assert!(matches!(
        resolver.resolve_field(app, FieldQualifier::Type(child), "values"),
        Err(FieldLookupError::NonStatic(_))
    ));
    assert!(matches!(
        resolver.resolve_field(
            app,
            FieldQualifier::Simple {
                static_context: true
            },
            "values"
        ),
        Err(FieldLookupError::NonStatic(_))
    ));
}

#[test]
fn inherited_static_imports_keep_the_import_qualifier() {
    let release = JavaVersion::Java17;
    let base = parsed(
        "package p; class Hidden { public static int shared; }",
        release,
    );
    let facade = parsed("package p; public class Facade extends Hidden {}", release);
    let named = parsed(
        "package q; import static p.Facade.shared; class Named {}",
        release,
    );
    let star = parsed(
        "package q; import static p.Facade.*; class Star {}",
        release,
    );
    let sources = [
        source("Hidden.java", &base),
        source("Facade.java", &facade),
        source("Named.java", &named),
        source("Star.java", &star),
    ];
    let declarations = enter(&sources, release);
    let classpath = ClassPath::default();
    let resolver = Resolver::new(&sources, &declarations, &classpath);
    assert!(resolver.diagnostics().is_empty());
    for unit in &declarations.sources()[2..] {
        let field = resolver
            .resolve_field(unit.top_level_types[0], simple(), "shared")
            .unwrap();
        assert_eq!(
            resolver.binary_name(field.field.declaring_class),
            "p.Hidden"
        );
        assert_eq!(resolver.binary_name(field.qualifying_class), "p.Facade");
    }
}

#[test]
fn protected_instance_selection_requires_a_receiver_of_the_accessing_subclass() {
    let release = JavaVersion::Java21;
    let base = parsed(
        "package p; public class Base { protected int instance; protected static int shared; }",
        release,
    );
    let app = parsed(
        "package q; class App extends p.Base { class Inner {} }",
        release,
    );
    let sources = [source("Base.java", &base), source("App.java", &app)];
    let declarations = enter(&sources, release);
    let classpath = ClassPath::default();
    let resolver = Resolver::new(&sources, &declarations, &classpath);
    let base = Class::Source(declarations.sources()[0].top_level_types[0]);
    let app = declarations.sources()[1].top_level_types[0];
    let inner = declarations.member_type(app, "Inner").unwrap();
    assert!(matches!(
        resolver.resolve_field(inner, FieldQualifier::Expression(base), "instance"),
        Err(FieldLookupError::Inaccessible(_))
    ));
    assert!(
        resolver
            .resolve_field(
                inner,
                FieldQualifier::Expression(Class::Source(app)),
                "instance"
            )
            .is_ok()
    );
    assert!(
        resolver
            .resolve_field(inner, FieldQualifier::Super(app), "instance")
            .is_ok()
    );
    assert!(
        resolver
            .resolve_field(inner, FieldQualifier::Type(base), "shared")
            .is_ok()
    );
}

#[test]
fn inaccessible_protected_instance_does_not_hide_static_interface_field() {
    let release = JavaVersion::Java25;
    let parent = parsed(
        "package p; class Base { protected int value; }
         interface Constants { int value = 1; }
         public class Parent extends Base implements Constants {}",
        release,
    );
    let child = parsed("package q; class Child extends p.Parent {}", release);
    let sources = [source("Parent.java", &parent), source("Child.java", &child)];
    let declarations = enter(&sources, release);
    let classpath = ClassPath::default();
    let resolver = Resolver::new(&sources, &declarations, &classpath);
    let parent = Class::Source(declarations.sources()[0].top_level_types[2]);
    let child = declarations.sources()[1].top_level_types[0];
    let field = resolver
        .resolve_field(child, FieldQualifier::Type(parent), "value")
        .unwrap();
    assert_eq!(
        field.field.declaring_class,
        Class::Source(declarations.sources()[0].top_level_types[1])
    );
}

#[test]
fn fields_in_diamonds_are_deduplicated_and_hidden_fields_follow_the_qualifier() {
    let release = JavaVersion::Java25;
    let tree = parsed(
        "interface I { int item = 1; } interface Left extends I {} interface Right extends I {} interface Other { long item = 2; } class Diamond implements Left, Right {} class Ambiguous implements Left, Other {} class Hide extends Ambiguous { int item; }",
        release,
    );
    let sources = [source("Types.java", &tree)];
    let declarations = enter(&sources, release);
    let classpath = ClassPath::default();
    let resolver = Resolver::new(&sources, &declarations, &classpath);
    let diamond = declarations.canonical_type(None, "Diamond").unwrap();
    let ambiguous = declarations.canonical_type(None, "Ambiguous").unwrap();
    let hide = declarations.canonical_type(None, "Hide").unwrap();
    let item = resolver.resolve_field(diamond, simple(), "item").unwrap();
    assert_eq!(resolver.binary_name(item.field.declaring_class), "I");
    assert_eq!(item.access, PUBLIC | STATIC | FINAL);
    assert!(matches!(
        resolver.resolve_field(ambiguous, simple(), "item"),
        Err(FieldLookupError::Ambiguous(_, _))
    ));
    assert_eq!(
        resolver
            .resolve_field(hide, simple(), "item")
            .unwrap()
            .field
            .declaring_class,
        Class::Source(hide)
    );
    assert!(matches!(
        resolver.resolve_field(hide, FieldQualifier::Super(hide), "item"),
        Err(FieldLookupError::Ambiguous(_, _))
    ));
}

#[test]
fn implicit_fields_have_erased_descriptors_and_outer_instances_respect_static_boundaries() {
    let release = JavaVersion::Java25;
    let tree = parsed(
        "enum Mode { CURRENT } record Bundle<T>(T... values) {} class Outer { int number; static class Nested {} class Inner {} }",
        release,
    );
    let sources = [source("Types.java", &tree)];
    let declarations = enter(&sources, release);
    let classpath = ClassPath::default();
    let resolver = Resolver::new(&sources, &declarations, &classpath);
    let mode = declarations.canonical_type(None, "Mode").unwrap();
    let record = declarations.canonical_type(None, "Bundle").unwrap();
    let outer = declarations.canonical_type(None, "Outer").unwrap();
    let current = resolver.resolve_field(mode, simple(), "CURRENT").unwrap();
    assert_eq!(
        (current.descriptor.as_str(), current.access),
        ("LMode;", PUBLIC | STATIC | FINAL | ENUM)
    );
    let values = resolver.resolve_field(record, simple(), "values").unwrap();
    assert_eq!(
        (values.descriptor.as_str(), values.access),
        ("[Ljava/lang/Object;", PRIVATE | FINAL)
    );
    let nested = declarations.member_type(outer, "Nested").unwrap();
    let inner = declarations.member_type(outer, "Inner").unwrap();
    assert!(matches!(
        resolver.resolve_field(nested, simple(), "number"),
        Err(FieldLookupError::NonStatic(_))
    ));
    assert_eq!(
        resolver
            .resolve_field(inner, simple(), "number")
            .unwrap()
            .qualifying_class,
        Class::Source(outer)
    );
}
