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

const RELEASE: JavaVersion = JavaVersion::Java25;

fn parsed(text: &str) -> syntax::CompilationUnit {
    let raw: Vec<_> = text.encode_utf16().collect();
    parse_compilation_unit(&tokenize(&raw, RELEASE)).unwrap()
}

fn source<'a>(file_name: &'a str, tree: &'a syntax::CompilationUnit) -> Source<'a> {
    Source {
        file_name,
        module: None,
        tree,
    }
}

#[test]
fn strict_widening_beats_boxing_and_fixed_arity_beats_varargs() {
    let object = parsed("package java.lang; public class Object {} ");
    let wrapper = parsed("package java.lang; public class Integer extends Object {} ");
    let app = parsed(
        "class App { static void pick(long a) {} static void pick(Integer a) {} static void boxed(Integer a) {} static void unbox(long a) {} static void range(int... a) {} static void range(long... a) {} static void loose(Integer a) {} static void loose(int... a) {} }",
    );
    let sources = [
        source("Object.java", &object),
        source("Integer.java", &wrapper),
        source("App.java", &app),
    ];
    let declarations = enter(&sources, RELEASE);
    let classpath = ClassPath::default();
    let resolver = Resolver::new(&sources, &declarations, &classpath);
    let app = declarations.canonical_type(None, "App").unwrap();
    let site = MethodQualifier::Type(Class::Source(app));
    let call = |name: &str, args: &[ArgumentType<'_>]| {
        resolver.resolve_method(app, site, name, args).unwrap()
    };
    let binding = call("pick", &[ArgumentType::Descriptor("I")]);
    assert_eq!(
        (binding.descriptor.as_str(), binding.phase),
        ("(J)V", InvocationPhase::Strict)
    );
    assert_eq!(
        binding.argument_conversions,
        [InvocationConversion::WidenPrimitive]
    );
    assert_eq!(
        call("boxed", &[ArgumentType::Descriptor("I")]).argument_conversions,
        [InvocationConversion::Box]
    );
    assert_eq!(
        call("unbox", &[ArgumentType::Descriptor("Ljava/lang/Integer;")]).argument_conversions,
        [InvocationConversion::UnboxAndWidenPrimitive]
    );
    assert_eq!(
        call("loose", &[ArgumentType::Descriptor("I")]).descriptor,
        "(Ljava/lang/Integer;)V"
    );
    let range = call("range", &[]);
    assert_eq!(
        (range.descriptor.as_str(), range.phase),
        ("([I)V", InvocationPhase::VariableArity)
    );
    let range = call("range", &[ArgumentType::Descriptor("[I")]);
    assert_eq!(
        (range.descriptor.as_str(), range.phase),
        ("([I)V", InvocationPhase::Strict)
    );
}

#[test]
fn inherited_overloads_override_by_signature_and_keep_the_qualifier() {
    let parent = parsed(
        "package p; public class Parent { public int pick(long n) { return 2; } public int pick(int n) { return 1; } public static int number(long a) { return 4; } }",
    );
    let child = parsed(
        "package p; public class Child extends Parent { public int pick(int n) { return 3; } }",
    );
    let app = parsed(
        "package q; import static p.Child.number; import p.Child; public class App extends Child {}",
    );
    let sources = [
        source("Parent.java", &parent),
        source("Child.java", &child),
        source("App.java", &app),
    ];
    let declarations = enter(&sources, RELEASE);
    let classpath = ClassPath::default();
    let resolver = Resolver::new(&sources, &declarations, &classpath);
    let child = Class::Source(declarations.canonical_type(None, "p.Child").unwrap());
    let parent = Class::Source(declarations.canonical_type(None, "p.Parent").unwrap());
    let app = declarations.canonical_type(None, "q.App").unwrap();
    let inherited = resolver
        .resolve_method(
            app,
            MethodQualifier::Expression(child),
            "pick",
            &[ArgumentType::Descriptor("J")],
        )
        .unwrap();
    assert_eq!(inherited.method.declaring_class, parent);
    assert_eq!(inherited.qualifying_class, child);
    let overrode = resolver
        .resolve_method(
            app,
            MethodQualifier::Super(app),
            "pick",
            &[ArgumentType::Descriptor("I")],
        )
        .unwrap();
    assert_eq!(overrode.method.declaring_class, child);
    let number = resolver
        .resolve_method(
            app,
            MethodQualifier::Simple {
                static_context: true,
            },
            "number",
            &[ArgumentType::Descriptor("I")],
        )
        .unwrap();
    assert_eq!(number.method.declaring_class, parent);
    assert_eq!(number.qualifying_class, Class::Source(app));
    assert!(resolver.diagnostics().is_empty());
}

#[test]
fn null_prefers_a_subtype_and_unrelated_overloads_are_ambiguous() {
    let types = parsed(
        "class Kind {} class Sub extends Kind {} class Other {} class App { void pick(Kind a) {} void pick(Sub a) {} void clash(Kind a) {} void clash(Other a) {} static void mixed(long a) {} void mixed(int a) {} <T> T generic(T x) { return x; } }",
    );
    let sources = [source("Types.java", &types)];
    let declarations = enter(&sources, RELEASE);
    let classpath = ClassPath::default();
    let resolver = Resolver::new(&sources, &declarations, &classpath);
    let app = declarations.canonical_type(None, "App").unwrap();
    let site = MethodQualifier::Expression(Class::Source(app));
    let pick = resolver
        .resolve_method(app, site, "pick", &[ArgumentType::Null])
        .unwrap();
    assert_eq!(pick.descriptor, "(LSub;)V");
    assert!(matches!(
        resolver.resolve_method(app, site, "clash", &[ArgumentType::Null]),
        Err(MethodLookupError::Ambiguous(..))
    ));
    assert!(matches!(
        resolver.resolve_method(
            app,
            MethodQualifier::Type(Class::Source(app)),
            "mixed",
            &[ArgumentType::Descriptor("I")]
        ),
        Err(MethodLookupError::NonStatic(_))
    ));
    assert!(matches!(
        resolver.resolve_method(app, site, "generic", &[ArgumentType::Null]),
        Err(MethodLookupError::NeedsTypeInference(_))
    ));
}

#[test]
fn object_methods_use_the_interface_or_object_as_the_symbolic_qualifier() {
    let object = parsed(
        "package java.lang; public class Object { public int hashCode() { return 1; } protected Object clone() { return this; } }",
    );
    let app = parsed("interface View {} class App {}");
    let sources = [source("Object.java", &object), source("App.java", &app)];
    let declarations = enter(&sources, RELEASE);
    let classpath = ClassPath::default();
    let resolver = Resolver::new(&sources, &declarations, &classpath);
    let object = Class::Source(
        declarations
            .canonical_type(None, "java.lang.Object")
            .unwrap(),
    );
    let view = Class::Source(declarations.canonical_type(None, "View").unwrap());
    let app = declarations.canonical_type(None, "App").unwrap();
    let through_interface = resolver
        .resolve_method(app, MethodQualifier::Expression(view), "hashCode", &[])
        .unwrap();
    assert_eq!(through_interface.method.declaring_class, object);
    assert_eq!(through_interface.qualifying_class, view);
    assert_eq!(
        resolver
            .resolve_method(
                app,
                MethodQualifier::Expression(Class::Source(app)),
                "hashCode",
                &[]
            )
            .unwrap()
            .qualifying_class,
        object
    );
    assert!(matches!(
        resolver.resolve_method(app, MethodQualifier::Expression(view), "clone", &[]),
        Err(MethodLookupError::NoApplicableMethod)
    ));
}

#[test]
fn abstract_superclass_and_default_method_choose_covariant_result() {
    let types = parsed(
        r#"interface A {
               default String m() { return ""; }
               default Object reverse() { return null; }
           }
           abstract class B {
               public abstract Object m();
               public abstract String reverse();
           }
           abstract class Child extends B implements A {
               int length() { return m().length() + reverse().length(); }
           }
           interface Other { default String m() { return ""; } }
           abstract class Conflict implements A, Other {}"#,
    );
    let sources = [source("Types.java", &types)];
    let declarations = enter(&sources, RELEASE);
    let classpath = ClassPath::with_platform(RELEASE);
    let resolver = Resolver::new(&sources, &declarations, &classpath);
    let call = |class: &str, name: &str| {
        let owner = declarations.canonical_type(None, class).unwrap();
        resolver.resolve_method(owner, MethodQualifier::Expression(Class::Source(owner)), name, &[])
    };
    for name in ["m", "reverse"] {
        assert_eq!(call("Child", name).unwrap().descriptor, "()Ljava/lang/String;");
    }
    assert!(matches!(call("Conflict", "m"), Err(MethodLookupError::Ambiguous(..))));
}
