use std::io::{Cursor, Write};

use super::*;
use crate::java::{
    JavaVersion,
    binary_archive::BinaryArchive,
    compiler::{classpath::Location, enter::enter, syntax::parse_compilation_unit, tokenize},
};

fn parsed(text: &str, release: JavaVersion) -> syntax::CompilationUnit {
    let utf16: Vec<_> = text.encode_utf16().collect();
    parse_compilation_unit(&tokenize(&utf16, release)).unwrap()
}

fn source<'a>(
    file_name: &'a str,
    module: Option<&'a str>,
    tree: &'a syntax::CompilationUnit,
) -> Source<'a> {
    Source {
        file_name,
        module,
        tree,
    }
}

fn resolve_name<'a>(
    resolver: &'a Resolver<'_, '_>,
    source: usize,
    owner: Option<TypeId>,
    name: &str,
) -> Result<&'a str, LookupError> {
    let parts: Vec<_> = name.split('.').collect();
    match resolver.resolve(source, owner, &parts)? {
        ResolvedType::Class(class) => Ok(resolver.binary_name(class)),
        ResolvedType::TypeParameter { .. }
        | ResolvedType::EnclosingParameter { .. }
        | ResolvedType::Primitive(_) => {
            panic!("expected a class")
        }
    }
}

#[test]
fn named_imports_shadow_the_package_and_wildcards_report_ambiguity_at_use() {
    let release = JavaVersion::Java8;
    let main = parsed(
        "package app; import lib.Name; import lib.*; import other.*; import static lib.Box.Nested; import static lib.Box.VALUE; public class Main {}",
        release,
    );
    let local = parsed("package app; class Name {}", release);
    let name = parsed("package lib; public class Name {}", release);
    let other = parsed("package other; public class Name {}", release);
    let lib_common = parsed("package lib; public class Common {}", release);
    let other_common = parsed("package other; public class Common {}", release);
    let box_class = parsed(
        "package lib; public class Box { public static class Nested {} public static int VALUE; public class Inner {} }",
        release,
    );
    let sources = [
        source("Main.java", None, &main),
        source("Name.java", None, &local),
        source("Name.java", None, &name),
        source("Name.java", None, &other),
        source("Common.java", None, &lib_common),
        source("Common.java", None, &other_common),
        source("Box.java", None, &box_class),
    ];
    let declarations = enter(&sources, release);
    let classpath = ClassPath::default();
    let resolver = Resolver::new(&sources, &declarations, &classpath);
    assert!(
        resolver.diagnostics().is_empty(),
        "{:?}",
        resolver.diagnostics()
    );
    assert_eq!(resolve_name(&resolver, 0, None, "Name"), Ok("lib.Name"));
    assert_eq!(
        resolve_name(&resolver, 0, None, "Nested"),
        Ok("lib.Box$Nested")
    );
    assert_eq!(
        resolve_name(&resolver, 0, None, "Box.Inner"),
        Ok("lib.Box$Inner")
    );
    assert_eq!(
        resolve_name(&resolver, 0, None, "VALUE"),
        Err(LookupError::Missing)
    );
    match resolve_name(&resolver, 0, None, "Common") {
        Err(LookupError::Ambiguous(left, right)) => {
            assert_eq!(resolver.binary_name(left), "lib.Common");
            assert_eq!(resolver.binary_name(right), "other.Common");
        }
        result => panic!("expected ambiguous Common, got {result:?}"),
    }
}

#[test]
fn inaccessible_member_type_does_not_shadow_a_package() {
    let release = JavaVersion::Java25;
    let app = parsed(
        "package app;
         class Base { public class app {} }
         class Child extends app.Middle { app.Child field; }
         class Middle extends app.Base { private class app {} }
         class Peer extends app.Base {}",
        release,
    );
    let sources = [source("Example.java", None, &app)];
    let declarations = enter(&sources, release);
    let classpath = ClassPath::default();
    let resolver = Resolver::new(&sources, &declarations, &classpath);
    let child = declarations.canonical_type(None, "app.Child").unwrap();
    let peer = declarations.canonical_type(None, "app.Peer").unwrap();
    let hidden = declarations.canonical_type(None, "app.Middle.app").unwrap();
    assert_eq!(
        resolve_name(&resolver, 0, Some(child), "app.Child"),
        Ok("app.Child")
    );
    for name in ["app", "app.Missing"] {
        assert_eq!(
            resolve_name(&resolver, 0, Some(child), name),
            Err(LookupError::Inaccessible(Class::Source(hidden)))
        );
    }
    // An accessible inherited member still shadows the package.
    assert_eq!(
        resolve_name(&resolver, 0, Some(peer), "app"),
        Ok("app.Base$app")
    );
    assert_eq!(
        resolve_name(&resolver, 0, Some(peer), "app.Child"),
        Err(LookupError::Missing)
    );
}

#[test]
fn member_types_and_type_parameters_are_resolved_in_their_lexical_scopes() {
    let release = JavaVersion::Java25;
    let app = parsed(
        "package app; import lib.Inner; class Outer<T> { private class Inner {} class Peer { class Helper {} } static class StaticPeer {} }",
        release,
    );
    let use_site = parsed("package app; class Use {}", release);
    let imported = parsed("package lib; public class Inner {}", release);
    let sources = [
        source("Outer.java", None, &app),
        source("Use.java", None, &use_site),
        source("Inner.java", None, &imported),
    ];
    let declarations = enter(&sources, release);
    let classpath = ClassPath::default();
    let resolver = Resolver::new(&sources, &declarations, &classpath);
    let outer = declarations.canonical_type(None, "app.Outer").unwrap();
    let peer = declarations.member_type(outer, "Peer").unwrap();
    assert_eq!(
        resolve_name(&resolver, 0, Some(peer), "Inner"),
        Ok("app.Outer$Inner")
    );
    assert_eq!(
        resolve_name(&resolver, 0, Some(peer), "Outer.Inner"),
        Ok("app.Outer$Inner")
    );
    assert_eq!(
        resolve_name(&resolver, 0, Some(peer), "Helper"),
        Ok("app.Outer$Peer$Helper")
    );
    assert_eq!(
        resolver.resolve(0, Some(peer), &["T"]),
        Ok(ResolvedType::TypeParameter {
            owner: outer,
            index: 0
        })
    );
    let static_peer = declarations.member_type(outer, "StaticPeer").unwrap();
    assert_eq!(
        resolver.resolve(0, Some(static_peer), &["T"]),
        Err(LookupError::NonStaticTypeParameter {
            owner: outer,
            index: 0
        })
    );
    assert!(matches!(
        resolve_name(&resolver, 1, None, "Outer.Inner"),
        Err(LookupError::Inaccessible(_))
    ));
}

#[test]
fn reports_conflicting_single_imports_and_hides_instance_members_from_static_imports() {
    let release = JavaVersion::Java17;
    let first = parsed(
        "package p; public class Same { public class Inner {} }",
        release,
    );
    let second = parsed("package q; public class Same {}", release);
    let bad = parsed(
        "package app; import p.Same; import q.Same; import static p.Same.Inner; class App {}",
        release,
    );
    let sources = [
        source("Same.java", None, &first),
        source("Same.java", None, &second),
        source("App.java", None, &bad),
    ];
    let declarations = enter(&sources, release);
    let classpath = ClassPath::default();
    let resolver = Resolver::new(&sources, &declarations, &classpath);
    assert!(matches!(
        resolver.diagnostics(),
        [
            ImportDiagnostic {
                source: 2,
                kind: ImportError::ConflictingImport { .. },
                ..
            },
            ImportDiagnostic {
                source: 2,
                kind: ImportError::Type(LookupError::Missing),
                ..
            },
        ]
    ));
    assert!(matches!(
        resolve_name(&resolver, 2, None, "Same"),
        Err(LookupError::Ambiguous(..))
    ));
}

#[test]
fn module_imports_follow_transitive_exports_and_yield_to_wildcards() {
    let release = JavaVersion::Java25;
    let app_module = parsed("module app { requires bridge; }", release);
    let bridge = parsed(
        "module bridge { requires transitive dep; exports api; exports friends to app; exports denied to dep; }",
        release,
    );
    let dep = parsed("module dep { exports data; }", release);
    let api = parsed("package api; public class Item {}", release);
    let friends = parsed("package friends; public class Friend {}", release);
    let denied = parsed("package denied; public class Secret {}", release);
    let dependency = parsed("package data; public class Item {}", release);
    let main = parsed(
        "package app; import module bridge; import api.*; public class Main {}",
        release,
    );
    let ambiguous = parsed("package app; import module bridge; class Other {}", release);
    let sources = [
        source("module-info.java", Some("app"), &app_module),
        source("module-info.java", Some("bridge"), &bridge),
        source("module-info.java", Some("dep"), &dep),
        source("Item.java", Some("bridge"), &api),
        source("Friend.java", Some("bridge"), &friends),
        source("Secret.java", Some("bridge"), &denied),
        source("Item.java", Some("dep"), &dependency),
        source("Main.java", Some("app"), &main),
        source("Other.java", Some("app"), &ambiguous),
    ];
    let declarations = enter(&sources, release);
    let classpath = ClassPath::default();
    let resolver = Resolver::new(&sources, &declarations, &classpath);
    assert!(
        resolver.diagnostics().is_empty(),
        "{:?}",
        resolver.diagnostics()
    );
    assert_eq!(resolve_name(&resolver, 7, None, "Item"), Ok("api.Item"));
    assert_eq!(
        resolve_name(&resolver, 7, None, "Friend"),
        Ok("friends.Friend")
    );
    assert_eq!(
        resolve_name(&resolver, 7, None, "Secret"),
        Err(LookupError::Missing)
    );
    assert_eq!(
        resolve_name(&resolver, 7, None, "data.Item"),
        Ok("data.Item")
    );
    assert!(matches!(
        resolve_name(&resolver, 8, None, "Item"),
        Err(LookupError::Ambiguous(..))
    ));
}

#[test]
fn binary_library_uses_innerclasses_metadata_and_implicit_java_lang() {
    let release = JavaVersion::Java8;
    let classes = [
        ("java/lang/Sample", binary("java/lang/Sample", None)),
        (
            "lib/Box",
            test_class("lib/Box", "java/lang/Object", None, true),
        ),
        ("lib/Sub", binary_with_parent("lib/Sub", "lib/Box", None)),
        (
            "lib/Box$Nested",
            binary("lib/Box$Nested", Some((Some("lib/Box"), "Nested"))),
        ),
        (
            "lib/Box$1Local",
            binary("lib/Box$1Local", Some((None, "Local"))),
        ),
        ("lib/Legal$Name", binary("lib/Legal$Name", None)),
    ];
    let mut jar = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, bytes) in &classes {
        jar.start_file(
            format!("{name}.class"),
            zip::write::SimpleFileOptions::default(),
        )
        .unwrap();
        jar.write_all(bytes).unwrap();
    }
    let archive = BinaryArchive::open(jar.finish().unwrap(), release, false).unwrap();
    let mut classpath = ClassPath::default();
    classpath
        .add_archive(archive, Location::ClassPath, release, false)
        .unwrap();
    let app = parsed(
        "package app; import static lib.Sub.*; import lib.*; class App extends Sub {}",
        release,
    );
    let sources = [source("App.java", None, &app)];
    let declarations = enter(&sources, release);
    let resolver = Resolver::new(&sources, &declarations, &classpath);
    assert!(
        resolver.diagnostics().is_empty(),
        "{:?}",
        resolver.diagnostics()
    );
    assert_eq!(
        resolve_name(&resolver, 0, None, "Sample"),
        Ok("java.lang.Sample")
    );
    assert_eq!(
        resolve_name(&resolver, 0, None, "Nested"),
        Ok("lib.Box$Nested")
    );
    let app = declarations.sources()[0].top_level_types[0];
    assert_eq!(
        resolver
            .direct_supertypes(Class::Source(app))
            .iter()
            .map(|&class| resolver.binary_name(class))
            .collect::<Vec<_>>(),
        ["lib.Sub"]
    );
    assert_eq!(
        resolve_name(&resolver, 0, Some(app), "lib.Sub.Nested"),
        Ok("lib.Box$Nested")
    );
    let sub = resolver.direct_supertypes(Class::Source(app))[0];
    let shared = resolver
        .resolve_field(app, FieldQualifier::Type(sub), "shared")
        .unwrap();
    assert_eq!(
        resolver.binary_name(shared.field.declaring_class),
        "lib.Box"
    );
    assert_eq!(shared.qualifying_class, sub);
    assert_eq!(shared.descriptor, "[I");
    assert_eq!(
        resolve_name(&resolver, 0, None, "Legal$Name"),
        Ok("lib.Legal$Name")
    );
    assert_eq!(
        resolve_name(&resolver, 0, None, "Box$1Local"),
        Err(LookupError::Missing)
    );
    assert_eq!(
        resolve_name(&resolver, 0, None, "Box$Nested"),
        Err(LookupError::Missing)
    );
}

fn binary(name: &str, inner: Option<(Option<&str>, &str)>) -> Vec<u8> {
    binary_with_parent(name, "java/lang/Object", inner)
}

fn binary_with_parent(name: &str, parent: &str, inner: Option<(Option<&str>, &str)>) -> Vec<u8> {
    test_class(name, parent, inner, false)
}

fn test_class(
    name: &str,
    parent: &str,
    inner: Option<(Option<&str>, &str)>,
    field: bool,
) -> Vec<u8> {
    fn utf8(out: &mut Vec<u8>, text: &str) {
        out.push(1);
        out.extend((text.len() as u16).to_be_bytes());
        out.extend(text.as_bytes());
    }
    let mut out = b"\xca\xfe\xba\xbe\0\0\0\x34".to_vec();
    let field_name = if inner.is_some() { 9 } else { 5 };
    out.extend([0, field_name + if field { 2 } else { 0 }]);
    utf8(&mut out, name);
    out.extend([7, 0, 1]);
    utf8(&mut out, parent);
    out.extend([7, 0, 3]);
    if let Some((owner, simple)) = inner {
        utf8(&mut out, "InnerClasses");
        utf8(&mut out, owner.unwrap_or(name));
        out.extend([7, 0, 6]);
        utf8(&mut out, simple);
    }
    if field {
        utf8(&mut out, "shared");
        utf8(&mut out, "[I");
    }
    out.extend(b"\0!\0\x02\0\x04\0\0");
    out.extend([0, u8::from(field)]);
    if field {
        out.extend([0, 9, 0, field_name, 0, field_name + 1, 0, 0]);
    }
    out.extend([0, 0]);
    if let Some((owner, _)) = inner {
        out.extend(b"\0\x01\0\x05\0\0\0\x0a\0\x01\0\x02");
        out.extend([0, if owner.is_some() { 7 } else { 0 }, 0, 8, 0, 9]);
    } else {
        out.extend([0, 0]);
    }
    out
}

#[test]
fn static_imports_and_qualified_names_reach_public_members_of_hidden_ancestors() {
    let release = JavaVersion::Java25;
    let origin = parsed(
        "package p; class Hidden { public static class Member {} }",
        release,
    );
    let facade = parsed("package p; public class Facade extends Hidden {}", release);
    let app = parsed(
        "package q; import static p.Facade.Member; class App extends Member {}",
        release,
    );
    let star = parsed("package q; import p.Facade.*; class Star {}", release);
    let invalid = parsed("package q; import p.Facade.Member; class Bad {}", release);
    let sources = [
        source("Hidden.java", None, &origin),
        source("Facade.java", None, &facade),
        source("App.java", None, &app),
        source("Star.java", None, &star),
        source("Bad.java", None, &invalid),
    ];
    let declarations = enter(&sources, release);
    let classpath = ClassPath::default();
    let resolver = Resolver::new(&sources, &declarations, &classpath);
    let app = declarations.sources()[2].top_level_types[0];
    let member = resolver.direct_supertypes(Class::Source(app))[0];
    assert_eq!(resolver.binary_name(member), "p.Hidden$Member");
    assert_eq!(
        resolve_name(&resolver, 2, Some(app), "p.Facade.Member"),
        Ok("p.Hidden$Member")
    );
    assert_eq!(
        resolve_name(&resolver, 3, None, "Member"),
        Err(LookupError::Missing)
    );
    assert!(
        matches!(resolver.diagnostics(), [ImportDiagnostic { source: 4, kind: ImportError::NonCanonicalType(ty), .. }] if *ty == member)
    );
    assert!(resolver.hierarchy_diagnostics().is_empty());
}

#[test]
fn access_uses_the_declaration_and_the_inheritance_path() {
    let release = JavaVersion::Java17;
    let base = parsed(
        "package p; public class Base { class PackageType {} private class PrivateType {} protected static class ProtectedType {} }",
        release,
    );
    let middle = parsed("package q; public class Middle extends p.Base {}", release);
    let reentry = parsed("package p; class Reentry extends q.Middle {}", release);
    let outsider = parsed("package q; class Outsider {}", release);
    let sources = [
        source("Base.java", None, &base),
        source("Middle.java", None, &middle),
        source("Reentry.java", None, &reentry),
        source("Outsider.java", None, &outsider),
    ];
    let declarations = enter(&sources, release);
    let classpath = ClassPath::default();
    let resolver = Resolver::new(&sources, &declarations, &classpath);
    let middle = declarations.sources()[1].top_level_types[0];
    let reentry = declarations.sources()[2].top_level_types[0];
    assert_eq!(
        resolve_name(&resolver, 1, Some(middle), "ProtectedType"),
        Ok("p.Base$ProtectedType")
    );
    assert_eq!(
        resolve_name(&resolver, 1, Some(middle), "p.Base.ProtectedType"),
        Ok("p.Base$ProtectedType")
    );
    assert!(matches!(
        resolve_name(&resolver, 1, Some(middle), "PrivateType"),
        Err(LookupError::Inaccessible(_))
    ));
    assert!(matches!(
        resolve_name(&resolver, 2, Some(reentry), "PackageType"),
        Err(LookupError::Inaccessible(_))
    ));
    assert!(matches!(
        resolve_name(&resolver, 3, None, "Middle.ProtectedType"),
        Err(LookupError::Inaccessible(_))
    ));
    assert!(resolver.hierarchy_diagnostics().is_empty());
}

#[test]
fn method_owner_cache_keeps_both_package_paths_and_order() {
    let release = JavaVersion::Java17;
    let root = parsed("package p; public interface Root {}", release);
    let other = parsed(
        "package q; public interface Away extends p.Root {}",
        release,
    );
    let library = parsed(
        "package p; interface Local extends Root {} interface Leaf extends q.Away, Local {}",
        release,
    );
    let sources = [
        source("Root.java", None, &root),
        source("Away.java", None, &other),
        source("Library.java", None, &library),
    ];
    let declarations = enter(&sources, release);
    let classpath = ClassPath::default();
    let resolver = Resolver::new(&sources, &declarations, &classpath);
    assert!(resolver.hierarchy_diagnostics().is_empty());
    let class = |name| Class::Source(declarations.canonical_type(None, name).unwrap());
    let leaf = class("p.Leaf");
    let root = class("p.Root");
    let order = resolver.method_owners(leaf);
    assert_eq!(
        &*order,
        &[
            (leaf, true),
            (class("q.Away"), false),
            (root, false),
            (class("p.Local"), true),
            (root, true),
        ]
    );
    for _ in 0..3 {
        assert!(std::rc::Rc::ptr_eq(&order, &resolver.method_owners(leaf)));
        assert!(resolver.is_subclass(leaf, root));
        assert!(resolver.is_subclass(leaf, class("q.Away")));
        assert!(!resolver.is_subclass(class("q.Away"), leaf));
    }
    resolver.hierarchy.clear();
    let refreshed = resolver.method_owners(leaf);
    assert!(!std::rc::Rc::ptr_eq(&order, &refreshed));
    assert_eq!(order, refreshed);
}

#[test]
fn diamond_paths_deduplicate_members_but_distinct_inherited_types_are_ambiguous() {
    let release = JavaVersion::Java11;
    let library = parsed(
        "package p; interface Root { class T {} } interface Left extends Root {} interface Right extends Root {} interface Rival { class T {} } class Diamond implements Left, Right {} class Ambiguous implements Left, Rival {} class Hide implements Left, Rival { class T {} }",
        release,
    );
    let client = parsed(
        "package p; import static p.Ambiguous.T; class Client {}",
        release,
    );
    let sources = [
        source("Library.java", None, &library),
        source("Client.java", None, &client),
    ];
    let declarations = enter(&sources, release);
    let classpath = ClassPath::default();
    let resolver = Resolver::new(&sources, &declarations, &classpath);
    assert_eq!(
        resolve_name(&resolver, 1, None, "Diamond.T"),
        Ok("p.Root$T")
    );
    assert_eq!(resolve_name(&resolver, 1, None, "Hide.T"), Ok("p.Hide$T"));
    assert!(matches!(
        resolve_name(&resolver, 1, None, "T"),
        Err(LookupError::Ambiguous(_, _))
    ));
    assert!(resolver.diagnostics().is_empty());
    assert!(resolver.hierarchy_diagnostics().is_empty());
}

#[test]
fn rejects_hierarchy_cycles_and_invalid_supertype_kinds() {
    let release = JavaVersion::Java25;
    let tree = parsed(
        "class A extends B {} class B extends A {} class Enclosing extends Enclosing.Child { static class Child {} } interface I {} final class Closed {} class X extends I {} interface J extends Closed {} class Y extends Closed implements I, I {} class Z extends Unbound {}",
        release,
    );
    let sources = [source("Classes.java", None, &tree)];
    let declarations = enter(&sources, release);
    let classpath = ClassPath::default();
    let resolver = Resolver::new(&sources, &declarations, &classpath);
    let kinds: Vec<_> = resolver
        .hierarchy_diagnostics()
        .iter()
        .map(|diagnostic| diagnostic.kind)
        .collect();
    assert!(
        matches!(
            kinds.as_slice(),
            [
                HierarchyError::CyclicInheritance,
                HierarchyError::CyclicInheritance,
                HierarchyError::ExpectedClass,
                HierarchyError::ExpectedInterface,
                HierarchyError::FinalSuperclass(_),
                HierarchyError::DuplicateSuperinterface(_),
                HierarchyError::Unresolved(LookupError::Missing),
            ]
        ),
        "{kinds:?}"
    );
}

#[test]
#[ignore = "measure repeated hierarchy visits on shallow and diamond graphs"]
fn measure_hierarchy_reuse() {
    use std::{hint::black_box, time::Instant};
    let release = JavaVersion::Java17;
    let tree = parsed(
        "interface Root {} interface Left extends Root {} interface Right extends Root {}
         interface Diamond extends Left, Right {} interface Other {}",
        release,
    );
    let sources = [source("Graph.java", None, &tree)];
    let declarations = enter(&sources, release);
    let classpath = ClassPath::default();
    let resolver = Resolver::new(&sources, &declarations, &classpath);
    let class = |name| Class::Source(declarations.canonical_type(None, name).unwrap());
    for graph in ["Left", "Diamond"] {
        let leaf = class(graph);
        let target = class("Other");
        let uncached = || resolver.uncached_subclass(leaf, target);
        resolver.hierarchy.clear();
        let owners = resolver.method_owners(leaf);
        assert_eq!(uncached(), resolver.is_subclass(leaf, target));
        let mut samples = [Vec::new(), Vec::new()];
        for round in 0..5 {
            for mode in [round % 2, 1 - round % 2] {
                let start = Instant::now();
                for _ in 0..10000 {
                    black_box(if mode == 0 {
                        uncached()
                    } else {
                        resolver.is_subclass(leaf, target)
                    });
                }
                samples[mode].push(start.elapsed().as_micros());
            }
        }
        let [plain, cached] = samples.map(|mut v| {
            v.sort_unstable();
            v[2]
        });
        println!(
            "{graph} 10000 negative queries (us) {plain} -> {cached}, owner slice {} B",
            std::mem::size_of_val(owners.as_ref())
        );
    }
}
