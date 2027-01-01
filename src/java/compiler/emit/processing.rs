//! JVM interfaces presented to build-only annotation processors. These
//! bindings are linked into the processor Wasm, never into the application.
mod annotations;
mod declared;
mod directives;
mod driver;
mod elements;
mod enter;
mod filer;
mod files;
mod helpers;
mod implicit;
mod literals;
mod lookup;
mod members;
mod messager;
mod metadata;
mod mirrors;
mod model;
mod printing;
mod relations;
mod resolution;
mod round;
mod round_input;
mod targets;
mod type_input;
mod uses;
mod values;
use super::binding::{Binding, Method};
use crate::java::classfile::{PUBLIC, STATIC};
use anyhow::Result;

pub const ENV: &str = "UnjwProcessingEnvironment";
const ROUND_ENV: &str = "UnjwRoundEnvironment";
const ROUND: &str = "javax/annotation/processing/RoundEnvironment";
const NONNULL: u8 = 0xc7;
const FALSE: u8 = 0x99;
const DIFFERENT: u8 = 0xa6;
const NAME: &str = "javax/lang/model/element/Name";
const SEQ: &str = "java/lang/CharSequence";
const STRINGS: &str = "[Ljava/lang/String;";
const ARRAY_LIST: &str = "java/util/ArrayList";
const DIAGNOSTIC: &str = "javax/tools/Diagnostic$Kind";
const ANNOTATED: &str = "UnjwAnnotated";
const ANNOTATION_MIRROR: &str = "javax/lang/model/element/AnnotationMirror";
const MIRROR: &str = "UnjwMirror";
const REF: &str = "UnjwDeclaredType";
const USE: &str = "UnjwAnnotationMirror";
const VALUE: &str = "UnjwAnnotationValue";
pub(crate) const MODEL: &str = "UnjwProcessorModel";
const OBJ: &str = "java/lang/Object";
const STR: &str = "java/lang/String";
const PROCESSOR: &str = "javax/annotation/processing/Processor";
const COLLECTIONS: &str = "java/util/Collections";
const SET: &str = "java/util/Set";
const MAP: &str = "java/util/Map";
const VERSION: &str = "javax/lang/model/SourceVersion";
const KIND: &str = "javax/lang/model/type/TypeKind";
const TYPE: &str = "javax/lang/model/type/TypeMirror";
const INVALID: &str = "java/lang/IllegalArgumentException";
const TRUE: u8 = 0x9a;
const NULL: u8 = 0xc6;
const EQUAL: u8 = 0xa5;

/// Option values are passed as launch arguments, never embedded in the class files.
pub struct ProcessorBindings {
    pub classes: Vec<(&'static str, Vec<u8>)>,
    pub arguments: Vec<String>,
}

pub fn bindings(
    processors: &[String],
    options: &[String],
    preview: bool,
) -> Result<ProcessorBindings> {
    let mut arguments = Vec::new();
    let env = environment(processors, options, preview, &mut arguments)?;
    let mut classes = vec![
        (ENV, env),
        (ROUND_ENV, round::emit()?),
        (VALUE, values::value()?),
        (USE, uses::annotation()?),
        (ANNOTATED, annotations::annotated()?),
        (model::TEXT, model::name()?),
        (model::SOURCE, model::source()?),
        (model::DEFERRED, model::deferred()?),
        (filer::READER, filer::reader()?),
        (files::INPUTS, files::inputs()?),
        (files::OUTPUT, files::output()?),
        (files::STREAM, files::stream()?),
        (MODEL, language_model()?),
        (SYMBOL, symbol_type()?),
        (COMPOUND, intersection_element()?),
    ];
    elements::emit(&mut classes)?;
    directives::emit(&mut classes)?;
    declared::emit(&mut classes)?;
    mirrors::emit(&mut classes)?;
    Ok(ProcessorBindings { classes, arguments })
}

fn environment(
    processors: &[String],
    options: &[String],
    preview: bool,
    arguments: &mut Vec<String>,
) -> Result<Vec<u8>> {
    let mut b = Binding::new(ENV, OBJ);
    driver::emit(&mut b, processors)?;
    filer::emit(&mut b)?;
    messager::emit(&mut b)?;
    const LOCALE: &str = "java/util/Locale";
    b.field(0, "locale", LOCALE);
    b.method(PUBLIC | STATIC, "main", &[STRINGS], "V", |m| {
        m.new_object(ENV)?;
        m.call(ENV, "<init>", &[], "V")?;
        m.store(1, ENV)?;
        for (field, value) in [
            ("preview", preview),
            ("headerOutput", options.iter().any(|s| s == "-h")),
            (
                "releaseView",
                options
                    .iter()
                    .any(|s| s == "--release" || s.starts_with("--release=")),
            ),
            ("quiet", options.iter().any(|s| s == "-nowarn")),
            ("warningsAsErrors", options.iter().any(|s| s == "-Werror")),
        ] {
            if value {
                m.load(1)?;
                m.op(0x04, 0, 1)?;
                m.put_on(ENV, field, "Z")?;
            }
        }
        // javac stores the complete option spelling as a key before splitting
        // at '='. A repeated identical spelling retains its original position.
        let mut seen_options = std::collections::HashSet::new();
        for (i, option) in options.iter().enumerate() {
            if let Some(module) = option.strip_prefix("--default-module-for-created-files=") {
                m.load(1)?;
                m.literal(module)?;
                m.put_on(ENV, "defaultModule", STR)?;
                continue;
            }
            let level = match option.as_str() {
                "--release" | "--source" | "-source" => options.get(i + 1).map(String::as_str),
                _ => option
                    .strip_prefix("--release=")
                    .or_else(|| option.strip_prefix("--source=")),
            };
            if let Some(level) = level {
                let level = level.strip_prefix("1.").unwrap_or(level);
                m.load(1)?;
                m.literal(&format!("RELEASE_{level}"))?;
                m.static_call(VERSION, "valueOf", &[STR], VERSION)?;
                m.put_on(ENV, "version", VERSION)?;
            }
            let Some(value) = option.strip_prefix("-A") else {
                continue;
            };
            anyhow::ensure!(
                !value.is_empty(),
                "error: -A requires an argument; use '-Akey' or '-Akey=value'"
            );
            if !seen_options.insert(value) {
                continue;
            }
            let (key, value) = value.split_once('=').unwrap_or((value, ""));
            // Processor keys are dot-separated identifiers. Keywords are
            // valid segments here, unlike in a qualified Java type name.
            let valid = key.split('.').all(|part| {
                crate::java::source_version::NameQuery::Identifier.check(
                    &part.encode_utf16().collect::<Vec<_>>(),
                    25,
                    25,
                ) == Some(true)
            });
            anyhow::ensure!(
                valid,
                "error: key in annotation processor option '{option}' is not a \
                 dot-separated sequence of identifiers"
            );
            m.load(1)?;
            m.read_from(ENV, "options", MAP)?;
            m.literal(key)?;
            if value.is_empty() {
                m.op(0x01, 0, 1)?;
            } else {
                m.load(0)?;
                m.integer(arguments.len().try_into()?)?;
                m.op(0x32, 2, 1)?;
                arguments.push(value.into());
            }
            m.interface(MAP, "put", &[OBJ, OBJ], OBJ)?;
            m.op(0x57, 1, 0)?;
        }
        // Capture the compiler's locale and freeze its option map before
        // processor initialization. Both are shared by all rounds.
        m.load(1)?;
        m.static_call(LOCALE, "getDefault", &[], LOCALE)?;
        m.put_on(ENV, "locale", LOCALE)?;
        m.load_all(&[1, 1])?;
        m.read_from(ENV, "options", MAP)?;
        m.static_call(COLLECTIONS, "unmodifiableMap", &[MAP], MAP)?;
        m.put_on(ENV, "options", MAP)?;
        m.load(1)?;
        m.call(ENV, "run", &[], "V")?;
        m.ret("V")
    })?;
    for (name, ty) in [
        ("getFiler", "javax/annotation/processing/Filer"),
        ("getMessager", "javax/annotation/processing/Messager"),
    ] {
        b.method(PUBLIC, name, &[], ty, |m| {
            m.load(0)?;
            m.ret(ty)
        })?;
    }
    for (name, ty) in [
        ("getTypeUtils", "javax/lang/model/util/Types"),
        ("getElementUtils", "javax/lang/model/util/Elements"),
    ] {
        b.method(PUBLIC, name, &[], ty, |m| {
            m.get("model", MODEL)?;
            m.ret(ty)
        })?;
    }
    for (name, field, ty) in [
        ("isPreviewEnabled", "preview", "Z"),
        ("getSourceVersion", "version", VERSION),
    ] {
        b.method(PUBLIC, name, &[], ty, |m| {
            m.get(field, ty)?;
            m.ret(ty)
        })?;
    }
    b.method(PUBLIC, "getOptions", &[], MAP, |m| {
        m.get("options", MAP)?;
        m.ret(MAP)
    })?;
    b.method(PUBLIC, "getLocale", &[], LOCALE, |m| {
        m.get("locale", LOCALE)?;
        m.ret(LOCALE)
    })?;
    b.finish_public(25)
}

fn invalid(m: &mut Method, local: u16, prefix: &str) -> Result<()> {
    m.new_object(INVALID)?;
    if !prefix.is_empty() {
        m.literal(prefix)?;
    }
    m.load(local)?;
    m.call(OBJ, "toString", &[], STR)?;
    if !prefix.is_empty() {
        m.call(STR, "concat", &[STR], STR)?;
    }
    m.call(INVALID, "<init>", &[STR], "V")?;
    m.op(0xbf, 1, 0)
}

fn kind(m: &mut Method, local: u16) -> Result<()> {
    m.load(local)?;
    m.interface(TYPE, "getKind", &[], KIND)
}

fn validate(m: &mut Method, local: u16, executable: bool) -> Result<()> {
    for name in ["PACKAGE", "MODULE", "EXECUTABLE"] {
        if executable && name == "EXECUTABLE" {
            continue;
        }
        kind(m, local)?;
        m.constant(KIND, name)?;
        let ok = m.branch(0xa6)?;
        invalid(m, local, "")?;
        m.join(&[ok])?;
    }
    Ok(())
}

fn language_model() -> Result<Vec<u8>> {
    let mut b = model::base()?;
    symbols(&mut b)?;
    lookup::emit(&mut b)?;
    resolution::emit(&mut b)?;
    round_input::emit(&mut b)?;
    enter::emit(&mut b)?;
    implicit::emit(&mut b)?;
    metadata::emit(&mut b)?;
    members::emit(&mut b)?;
    printing::emit(&mut b)?;
    type_input::emit(&mut b)?;
    relations::emit(&mut b)?;
    literals::emit(&mut b)?;
    targets::emit(&mut b)?;
    b.method(PUBLIC | STATIC, "join", &[LIST], STR, declared::join)?;
    b.method(
        PUBLIC,
        "getNullType",
        &[],
        "javax/lang/model/type/NullType",
        |m| {
            m.new_object(mirrors::NIL)?;
            m.call(mirrors::NIL, "<init>", &[], "V")?;
            m.ret(TYPE)
        },
    )?;
    b.method(
        PUBLIC,
        "getName",
        &["java/lang/CharSequence"],
        "javax/lang/model/element/Name",
        |m| {
            m.new_object(model::TEXT)?;
            m.load(1)?;
            m.call(OBJ, "toString", &[], STR)?;
            m.call(model::TEXT, "<init>", &[STR], "V")?;
            m.ret(NAME)
        },
    )?;
    b.method(
        PUBLIC,
        "getPrimitiveType",
        &[KIND],
        "javax/lang/model/type/PrimitiveType",
        |m| {
            m.load(1)?;
            m.call(KIND, "isPrimitive", &[], "Z")?;
            let ok = m.branch(TRUE)?;
            invalid(m, 1, "Not a primitive type: ")?;
            m.join(&[ok])?;
            m.new_object(mirrors::PRIMITIVE)?;
            m.load(1)?;
            m.call(mirrors::PRIMITIVE, "<init>", &[KIND], "V")?;
            m.ret(TYPE)
        },
    )?;
    b.method(
        PUBLIC,
        "getNoType",
        &[KIND],
        "javax/lang/model/type/NoType",
        |m| {
            for (k, name) in [("VOID", "void"), ("NONE", "none")] {
                m.load(1)?;
                m.constant(KIND, k)?;
                let next = m.branch(0xa6)?;
                m.new_object(SYMBOL)?;
                m.load(1)?;
                m.literal(name)?;
                m.op(0x01, 0, 1)?;
                m.call(SYMBOL, "<init>", &[KIND, STR, ELEMENT], "V")?;
                m.ret(TYPE)?;
                m.join(&[next])?;
            }
            invalid(m, 1, "")
        },
    )?;
    for (name, array) in [("getArrayType", true), ("getWildcardType", false)] {
        let (args, result, class): (&[&str], _, _) = if array {
            (&[TYPE], "javax/lang/model/type/ArrayType", mirrors::ARRAY)
        } else {
            (
                &[TYPE, TYPE],
                "javax/lang/model/type/WildcardType",
                mirrors::WILD,
            )
        };
        b.method(PUBLIC, name, args, result, |m| {
            if !array {
                m.load(1)?;
                let no_upper = m.branch(NULL)?;
                m.load(2)?;
                let no_lower = m.branch(NULL)?;
                m.new_object(INVALID)?;
                m.literal("Extends and super bounds cannot both be provided")?;
                m.call(INVALID, "<init>", &[STR], "V")?;
                m.op(0xbf, 1, 0)?;
                m.join(&[no_upper, no_lower])?;
            }
            for i in 1..=args.len() as u16 {
                let mut valid = vec![];
                if array {
                    kind(m, i)?;
                    m.call(KIND, "isPrimitive", &[], "Z")?;
                    valid.push(m.branch(TRUE)?);
                } else {
                    m.load(i)?;
                    valid.push(m.branch(NULL)?);
                }
                for k in ["ARRAY", "DECLARED", "TYPEVAR", "ERROR"] {
                    kind(m, i)?;
                    m.constant(KIND, k)?;
                    valid.push(m.branch(EQUAL)?);
                }
                invalid(m, i, "")?;
                m.join(&valid)?;
            }
            m.new_object(class)?;
            for i in 1..=args.len() as u16 {
                m.load(i)?;
            }
            m.call(class, "<init>", args, "V")?;
            m.ret(TYPE)
        })?;
    }
    for (name, implementation) in [
        ("isSubtype", "subtype"),
        ("isAssignable", "assignable"),
        ("contains", "containsType"),
    ] {
        b.method(PUBLIC, name, &[TYPE, TYPE], "Z", |m| {
            validate(m, 1, false)?;
            validate(m, 2, false)?;
            // NONE has no symbol. javac can compare NONE to itself, but
            // cannot use it as a target for a different source kind.
            if name != "contains" {
                kind(m, 2)?;
                m.constant(KIND, "NONE")?;
                let target = m.branch(0xa6)?;
                kind(m, 1)?;
                m.constant(KIND, "NONE")?;
                let same = m.branch(EQUAL)?;
                m.new_object("java/lang/NullPointerException")?;
                m.call("java/lang/NullPointerException", "<init>", &[], "V")?;
                m.op(0xbf, 1, 0)?;
                m.join(&[target, same])?;
            }
            m.load(0)?;
            m.load(1)?;
            m.load(2)?;
            m.call(MODEL, implementation, &[TYPE, TYPE], "Z")?;
            m.ret("Z")
        })?;
    }
    for (name, implementation, result) in [
        ("directSupertypes", "parents", "java/util/List"),
        ("capture", "captured", TYPE),
        ("erasure", "erased", TYPE),
    ] {
        b.method(PUBLIC, name, &[TYPE], result, |m| {
            validate(m, 1, name == "erasure")?;
            if name == "erasure" {
                wildcard_erasure(m)?;
            }
            m.load(0)?;
            m.load(1)?;
            m.call(MODEL, implementation, &[TYPE], result)?;
            m.ret(result)
        })?;
    }
    b.finish_public(25)
}

const SYMBOL: &str = "UnjwNoType";
const NO_TYPE: &str = "javax/lang/model/type/NoType";
const ELEMENT: &str = "javax/lang/model/element/Element";
const NODE: &str = "UnjwElement";
const DECL: &str = "UnjwTypeElement";
const COMPOUND: &str = "UnjwIntersectionElement";
const INTERSECTION: &str = "javax/lang/model/type/IntersectionType";
const LIST: &str = "java/util/List";

// Package and module mirrors retain their declaration. Repeating the lookup
// by qualified name would select the wrong owner in a split package.
fn symbol_type() -> Result<Vec<u8>> {
    const VISITOR: &str = "javax/lang/model/type/TypeVisitor";
    let mut b = Binding::new(SYMBOL, MIRROR);
    b.field(crate::java::classfile::FINAL, "element", ELEMENT);
    b.method(0, "<init>", &[KIND, STR, ELEMENT], "V", |m| {
        m.load(0)?;
        m.load(1)?;
        m.load(2)?;
        m.call(MIRROR, "<init>", &[KIND, STR], "V")?;
        m.load(0)?;
        m.load(3)?;
        m.put("element", ELEMENT)?;
        m.ret("V")
    })?;
    b.method(PUBLIC, "accept", &[VISITOR, OBJ], OBJ, |m| {
        m.load(1)?;
        m.load(0)?;
        m.load(2)?;
        m.interface(VISITOR, "visitNoType", &[NO_TYPE, OBJ], OBJ)?;
        m.ret(OBJ)
    })?;
    b.implement(NO_TYPE);
    b.finish(25)
}

fn intersection_element() -> Result<Vec<u8>> {
    const ELEMENT_KIND: &str = "javax/lang/model/element/ElementKind";
    const MODIFIER: &str = "javax/lang/model/element/Modifier";
    let mut b = Binding::new(COMPOUND, DECL);
    b.field(crate::java::classfile::FINAL, "bound", INTERSECTION);
    b.method(0, "<init>", &[MODEL, INTERSECTION], "V", |m| {
        m.load(0)?;
        m.load(1)?;
        m.op(0x01, 0, 1)?;
        m.constant(ELEMENT_KIND, "CLASS")?;
        m.literal("")?;
        m.literal("")?;
        m.call(DECL, "<init>", &[MODEL, NODE, ELEMENT_KIND, STR, STR], "V")?;
        m.load(0)?;
        m.load(2)?;
        m.put("bound", INTERSECTION)?;
        m.load(0)?;
        m.op(0x04, 0, 1)?;
        m.put_on(DECL, "anonymous", "Z")?;
        for flag in ["PUBLIC", "ABSTRACT"] {
            m.load(0)?;
            m.read_from(NODE, "flags", SET)?;
            m.constant(MODIFIER, flag)?;
            m.interface(SET, "add", &[OBJ], "Z")?;
            m.op(0x57, 1, 0)?;
        }
        m.ret("V")
    })?;
    b.method(PUBLIC, "asType", &[], TYPE, |m| {
        m.get("bound", INTERSECTION)?;
        m.ret(TYPE)
    })?;
    b.method(PUBLIC, "toString", &[], STR, |m| {
        m.literal("<anonymous >")?;
        m.ret(STR)
    })?;
    for (name, result) in [("getSuperclass", TYPE), ("getInterfaces", LIST)] {
        b.method(PUBLIC, name, &[], result, |m| {
            m.get("bound", INTERSECTION)?;
            m.interface(INTERSECTION, "getBounds", &[], LIST)?;
            m.store(1, LIST)?;
            m.load(1)?;
            m.integer(0)?;
            m.interface(LIST, "get", &["I"], OBJ)?;
            m.cast(TYPE)?;
            m.store(2, TYPE)?;
            m.load(0)?;
            m.read_from(NODE, "model", MODEL)?;
            m.load(2)?;
            m.call(MODEL, "asElement", &[TYPE], ELEMENT)?;
            m.interface(ELEMENT, "getKind", &[], ELEMENT_KIND)?;
            m.call(ELEMENT_KIND, "isInterface", &[], "Z")?;
            let has_class = m.branch(0x99)?;
            if result == TYPE {
                m.load(0)?;
                m.read_from(NODE, "model", MODEL)?;
                m.literal("java.lang.Object")?;
                m.call(MODEL, "mirror", &[STR], TYPE)?;
            } else {
                m.load(1)?;
            }
            m.ret(result)?;
            m.join(&[has_class])?;
            if result == TYPE {
                m.load(2)?;
            } else {
                m.load(1)?;
                m.integer(1)?;
                m.load(1)?;
                m.interface(LIST, "size", &[], "I")?;
                m.interface(LIST, "subList", &["I", "I"], LIST)?;
            }
            m.ret(result)
        })?;
    }
    b.finish(25)
}

fn symbols(b: &mut Binding) -> Result<()> {
    b.method(0, "symbolType", &[KIND, STR, ELEMENT], TYPE, |m| {
        m.new_object(SYMBOL)?;
        for i in 1..=3 {
            m.load(i)?;
        }
        m.call(SYMBOL, "<init>", &[KIND, STR, ELEMENT], "V")?;
        m.ret(TYPE)
    })?;
    b.method(STATIC, "elementText", &[ELEMENT, STR], STR, |m| {
        m.load(1)?;
        m.call(STR, "isEmpty", &[], "Z")?;
        let mut named = vec![m.branch(0x99)?];
        for (ty, text) in [
            ("javax/lang/model/element/ModuleElement", "unnamed module"),
            ("javax/lang/model/element/PackageElement", "unnamed package"),
        ] {
            m.load(0)?;
            m.instance(ty)?;
            let next = m.branch(0x99)?;
            m.literal(text)?;
            m.ret(STR)?;
            if ty.ends_with("PackageElement") {
                named.push(next);
            } else {
                m.join(&[next])?;
            }
        }
        m.join(&named)?;
        m.load(1)?;
        m.ret(STR)
    })?;
    b.method(PUBLIC, "asElement", &[TYPE], ELEMENT, |m| {
        for ty in [
            "javax/lang/model/type/DeclaredType",
            "javax/lang/model/type/TypeVariable",
            SYMBOL,
            INTERSECTION,
        ] {
            m.load(1)?;
            m.instance(ty)?;
            let next = m.branch(0x99)?;
            if ty == INTERSECTION {
                m.new_object(COMPOUND)?;
                m.load(0)?;
            }
            m.load(1)?;
            m.cast(ty)?;
            if ty == SYMBOL {
                m.read_from(SYMBOL, "element", ELEMENT)?;
            } else if ty == INTERSECTION {
                m.call(COMPOUND, "<init>", &[MODEL, INTERSECTION], "V")?;
            } else {
                m.interface(ty, "asElement", &[], ELEMENT)?;
            }
            m.ret(ELEMENT)?;
            m.join(&[next])?;
        }
        m.op(0x01, 0, 1)?;
        m.ret(ELEMENT)
    })
}

fn wildcard_erasure(m: &mut Method) -> Result<()> {
    let ty = "javax/lang/model/type/WildcardType";
    m.load(1)?;
    m.instance(ty)?;
    let ordinary = m.branch(0x99)?;
    m.load(1)?;
    m.cast(ty)?;
    m.interface(ty, "getExtendsBound", &[], TYPE)?;
    m.store(1, TYPE)?;
    m.load(1)?;
    let bounded = m.branch(0xc7)?;
    m.load(0)?;
    m.literal("java.lang.Object")?;
    m.call(MODEL, "mirror", &[STR], TYPE)?;
    m.ret(TYPE)?;
    m.join(&[ordinary, bounded])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::java::{JavaVersion, classfile::ClassFile};
    #[test]
    fn processor_option_keys_and_repetitions() -> Result<()> {
        let processors = ["sample.Tool".into()];
        for (option, message) in [
            ("-A", "-A requires an argument"),
            ("-Akey..part", "dot-separated sequence of identifiers"),
            ("-A=value", "dot-separated sequence of identifiers"),
        ] {
            let error = bindings(&processors, &[option.into()], false)
                .err()
                .expect("invalid option");
            assert!(format!("{error:#}").contains(message));
        }
        let options = [
            "-Aclass.int=first",
            "-Aclass.int=second=value",
            "-Aclass.int=first",
            "-Aempty=",
        ];
        let result = bindings(&processors, &options.map(String::from), false)?;
        assert_eq!(result.arguments, ["first", "second=value"]);
        Ok(())
    }

    #[test]
    fn processor_bindings_are_readable_and_keep_values_out_of_classes() -> Result<()> {
        let bindings = bindings(
            &["sample.First".into(), "sample.Second".into()],
            &[
                "--release".into(),
                "17".into(),
                "-Aprobe=argument-value".into(),
                "-Werror".into(),
            ],
            false,
        )?;
        assert_eq!(bindings.arguments, ["argument-value"]);
        super::super::binding::verify_bindings(&bindings.classes)?;
        let mut classes = std::collections::HashMap::new();
        for (name, bytes) in bindings.classes {
            let class = ClassFile::read(&bytes, JavaVersion::Java25, false)?;
            assert_eq!(class.name, name);
            assert!(
                classes.insert(name, class).is_none(),
                "duplicate class {name}"
            );
            assert!(
                !bytes
                    .windows(b"argument-value".len())
                    .any(|s| s == b"argument-value")
            );
        }
        assert!(classes.contains_key(ENV));
        assert!(classes.contains_key(ROUND_ENV));
        assert!(classes.contains_key(MODEL));
        // Check even paths that the sample processor would never execute.
        for class in classes.values() {
            for i in 1..class.pool_size() {
                let Some([tag, _, _]) = class.pool_record(i) else {
                    continue;
                };
                let member = match tag {
                    9 => class.field_ref(i as u16)?,
                    10 | 11 => class.method_ref(i as u16)?.0,
                    _ => continue,
                };
                let Some(mut owner) = classes.get(member.class.as_str()) else {
                    continue;
                };
                loop {
                    let found = if tag == 9 {
                        owner
                            .fields
                            .iter()
                            .any(|f| f.name == member.name && f.descriptor == member.descriptor)
                    } else {
                        owner
                            .methods
                            .iter()
                            .any(|m| m.name == member.name && m.descriptor == member.descriptor)
                    };
                    if found {
                        break;
                    }
                    let parent = owner
                        .super_class
                        .as_deref()
                        .and_then(|name| classes.get(name));
                    if member.name != "<init>"
                        && let Some(parent) = parent
                    {
                        owner = parent;
                        continue;
                    }
                    panic!(
                        "{} references missing {}.{}{}",
                        class.name, member.class, member.name, member.descriptor
                    );
                }
            }
        }
        Ok(())
    }
}
