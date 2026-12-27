//! Jakarta REST URI factories and copy-on-write URI template snapshots.
use super::*;
use crate::wasm::{
    archive_runtime::{Import, uri::rest as op},
    bytecode::{
        collections::constructor,
        documents::{cast, field, nonnull_with, throw, virtual_call},
        instant::static_call,
    },
};
use W::*;
use wasm_encoder::RefType;
const BASE: &str = "jakarta/ws/rs/core/UriBuilder";
pub(super) const IMPL: &str = "jakarta/ws/rs/core/UriBuilder$UnjwBuilder";
const INIT: &str = "()Ljakarta/ws/rs/core/UriBuilder;";
const TEXT: &str = "()Ljava/lang/String;";
const OBJECTS: &str = "[Ljava/lang/Object;";
const PATH_ANNOTATION: &str = "jakarta/ws/rs/Path";
const METHOD: &str = "java/lang/reflect/Method";
const LIST: &str = "java/util/ArrayList";
const INVALID: Builtin = Builtin::IllegalArgumentException;
const EXT: ValType = ValType::Ref(RefType::EXTERNREF);
const E: BlockType = BlockType::Empty;
type Code = Vec<W<'static>>;

pub(super) fn register(api: &mut Vec<Interface>) {
    let base = api
        .iter()
        .find(|it| it.owner == BASE)
        .expect("REST UriBuilder API");
    let methods = base
        .methods
        .iter()
        .filter(|m| m.access & ABSTRACT != 0)
        .map(|m| Entry {
            name: m.name,
            descriptor: m.descriptor,
            access: m.access & !ABSTRACT,
            exceptions: m.exceptions.clone(),
            signature: m.signature,
        })
        .collect();
    api.push(Interface {
        owner: IMPL,
        parents: vec![],
        signature: None,
        methods,
        access: 0x11,
    });
}
pub(super) fn handles(owner: &str) -> bool {
    matches!(owner, BASE | IMPL)
}
pub(super) fn parent(owner: &str) -> Option<Builtin> {
    (owner == IMPL).then(|| builtin(BASE))
}
pub(super) fn fields(owner: &str) -> Option<&'static [ValType]> {
    if owner == IMPL { Some(&[EXT]) } else { None }
}

fn call<R: Read + Seek>(
    owner: &str,
    name: &str,
    desc: &str,
    l: &mut Linker<R>,
) -> Result<W<'static>> {
    Ok(Call(virtual_call(builtin(owner), name, desc, l)?))
}
fn factory<R: Read + Seek>(
    id: u32,
    name: &str,
    desc: &str,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    match name {
        "<init>" => {}
        "clone" => c.extend([LocalGet(0), call(BASE, "clone", INIT, l)?]),
        "newInstance" => {
            let slot = super::delegate::is_default(id, l, c)?;
            c.extend([
                If(BlockType::Result(PAYLOAD)),
                StructNewDefault(l.builtin_instance(builtin(IMPL))),
                Else,
                GlobalGet(slot),
                call(
                    "jakarta/ws/rs/ext/RuntimeDelegate",
                    "createUriBuilder",
                    INIT,
                    l,
                )?,
                End,
            ]);
        }
        "fromLink" => {
            nonnull_with(0, INVALID, l, c);
            c.extend([
                LocalGet(0),
                call("jakarta/ws/rs/core/Link", "getUri", "()Ljava/net/URI;", l)?,
                Call(static_call(
                    id,
                    builtin(BASE),
                    "fromUri",
                    "(Ljava/net/URI;)Ljakarta/ws/rs/core/UriBuilder;",
                    l,
                )?),
            ]);
        }
        _ => {
            c.extend([
                Call(static_call(id, builtin(BASE), "newInstance", INIT, l)?),
                LocalGet(0),
            ]);
            if name == "fromMethod" {
                c.push(LocalGet(1));
            }
            c.push(call(
                BASE,
                if name == "fromUri" { "uri" } else { "path" },
                desc,
                l,
            )?);
        }
    }
    Ok(())
}

fn annotation<R: Read + Seek>(owner: &str, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let path = l.classes.load_builtin(builtin(PATH_ANNOTATION));
    c.extend([
        Call(l.class_mirror(path).1),
        call(
            owner,
            "getAnnotation",
            "(Ljava/lang/Class;)Ljava/lang/annotation/Annotation;",
            l,
        )?,
    ]);
    Ok(())
}
fn resource<R: Read + Seek>(desc: &str, temp: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    nonnull_with(1, INVALID, l, c);
    if desc.contains("Class;Ljava/lang/String;") {
        nonnull_with(2, INVALID, l, c);
        let methods = l.classes.load("[Ljava/lang/reflect/Method;")?;
        let idx = temp + 4;
        c.extend([
            LocalGet(1),
            call(
                "java/lang/Class",
                "getMethods",
                "()[Ljava/lang/reflect/Method;",
                l,
            )?,
            LocalSet(temp + 1),
            Block(E),
            Loop(E),
            LocalGet(idx),
            LocalGet(temp + 1),
            cast(methods),
            ArrayLen,
            I32GeU,
            BrIf(1),
            LocalGet(temp + 1),
            cast(methods),
            LocalGet(idx),
            ArrayGet(methods),
            LocalTee(temp + 2),
            call(METHOD, "getName", TEXT, l)?,
            LocalGet(2),
            Call(l.string_equals()),
            If(E),
            LocalGet(temp + 2),
        ]);
        annotation(METHOD, l, c)?;
        c.extend([
            LocalTee(temp + 3),
            RefIsNull,
            I32Eqz,
            If(E),
            LocalGet(temp),
            RefIsNull,
            I32Eqz,
            If(E),
        ]);
        throw(INVALID, l, c);
        c.extend([
            End,
            LocalGet(temp + 3),
            LocalSet(temp),
            End,
            End,
            LocalGet(idx),
            I32Const(1),
            I32Add,
            LocalSet(idx),
            Br(0),
            End,
            End,
        ]);
    } else {
        c.push(LocalGet(1));
        annotation(
            if desc.contains("Class;") {
                "java/lang/Class"
            } else {
                METHOD
            },
            l,
            c,
        )?;
        c.push(LocalSet(temp));
    }
    nonnull_with(temp, INVALID, l, c);
    c.extend([LocalGet(temp), call(PATH_ANNOTATION, "value", TEXT, l)?]);
    Ok(())
}

// Convert the Java argument list before entering the native URI parser.
// User-defined toString() calls therefore run in the guest, with Java exception semantics.
fn arguments<R: Read + Seek>(
    id: u32,
    kind: i32,
    desc: &str,
    temp: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let objects = l.classes.load(OBJECTS)?;
    if matches!(kind, op::PORT | op::TEMPLATE) {
        c.extend([I32Const(0), ArrayNewDefault(objects)]);
        return Ok(());
    }
    if !desc.contains('[') && !desc.contains("Ljava/util/Map;") {
        let mut n = 1;
        if desc.contains("Ljava/lang/Class;") || desc.contains("Ljava/lang/reflect/Method;") {
            resource(desc, temp, l, c)?;
        } else if desc.contains("Ljava/net/URI;") {
            nonnull_with(1, INVALID, l, c);
            c.extend([LocalGet(1), call("java/net/URI", "toString", TEXT, l)?]);
        } else {
            c.push(LocalGet(1));
            if kind == op::RESOLVE {
                nonnull_with(2, INVALID, l, c);
                c.extend([LocalGet(2), Call(l.object_to_string()?)]);
                n = 2;
            }
        }
        c.push(ArrayNewFixed {
            array_type_index: objects,
            array_size: n,
        });
        return Ok(());
    }
    let (list, init) = constructor(id, builtin(LIST), "()V", l)?;
    let add = call(LIST, "add", "(Ljava/lang/Object;)Z", l)?;
    c.extend([StructNewDefault(list), LocalTee(temp), Call(init)]);
    let arg = if desc.starts_with("(Ljava/lang/String;") {
        2
    } else {
        1
    };
    if arg == 2 {
        nonnull_with(1, INVALID, l, c);
        c.extend([LocalGet(temp), LocalGet(1), add.clone(), Drop]);
    }
    let replace = matches!(kind, op::REPLACE_MATRIX_PARAM | op::REPLACE_QUERY_PARAM);
    if replace {
        c.extend([LocalGet(arg), RefIsNull, I32Eqz, If(E)]);
    } else {
        nonnull_with(arg, INVALID, l, c);
    }
    if desc.contains("Ljava/util/Map;") {
        let iter = "java/util/Iterator";
        c.extend([
            LocalGet(1),
            call("java/util/Map", "entrySet", "()Ljava/util/Set;", l)?,
            call("java/util/Set", "iterator", "()Ljava/util/Iterator;", l)?,
            LocalSet(temp + 1),
            Block(E),
            Loop(E),
            LocalGet(temp + 1),
            call(iter, "hasNext", "()Z", l)?,
            I32Eqz,
            BrIf(1),
            LocalGet(temp + 1),
            call(iter, "next", "()Ljava/lang/Object;", l)?,
            LocalSet(temp + 2),
        ]);
        for getter in ["getKey", "getValue"] {
            c.extend([
                LocalGet(temp + 2),
                call("java/util/Map$Entry", getter, "()Ljava/lang/Object;", l)?,
                LocalSet(temp + 3),
            ]);
            nonnull_with(temp + 3, INVALID, l, c);
            c.extend([
                LocalGet(temp),
                LocalGet(temp + 3),
                Call(l.object_to_string()?),
                add.clone(),
                Drop,
            ]);
        }
        c.extend([Br(0), End, End]);
    } else {
        // Java accepts any reference array here, including segment(String...).
        // The concrete Wasm array types are siblings, with shared element storage.
        let storage = l.classes.reference_array().expect("reference array");
        let idx = temp + 4;
        c.extend([
            Block(E),
            Loop(E),
            LocalGet(idx),
            LocalGet(arg),
            cast(storage),
            ArrayLen,
            I32GeU,
            BrIf(1),
            LocalGet(arg),
            cast(storage),
            LocalGet(idx),
            ArrayGet(storage),
            LocalSet(temp + 1),
        ]);
        nonnull_with(temp + 1, INVALID, l, c);
        c.extend([
            LocalGet(temp),
            LocalGet(temp + 1),
            Call(l.object_to_string()?),
            add,
            Drop,
            LocalGet(idx),
            I32Const(1),
            I32Add,
            LocalSet(idx),
            Br(0),
            End,
            End,
        ]);
    }
    if replace {
        c.push(End);
    }
    c.extend([
        LocalGet(temp),
        call(LIST, "toArray", "()[Ljava/lang/Object;", l)?,
        cast(objects),
    ]);
    Ok(())
}

pub(super) fn emit<R: Read + Seek>(
    owner: &str,
    name: &str,
    desc: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    if owner == BASE {
        factory(id, name, desc, l, c)?;
        return Ok(vec![]);
    }
    if name == "clone" {
        field(id, 0, 0, c);
        c.push(StructNew(id));
        return Ok(vec![]);
    }
    let kind = match name {
        "uri" => op::URI,
        "scheme" => op::SCHEME,
        "schemeSpecificPart" => op::SPECIFIC,
        "userInfo" => op::USER,
        "host" => op::HOST,
        "port" => op::PORT,
        "replacePath" => op::REPLACE_PATH,
        "path" => op::PATH,
        "segment" => op::SEGMENTS,
        "replaceMatrix" => op::MATRIX,
        "matrixParam" => op::MATRIX_PARAM,
        "replaceMatrixParam" => op::REPLACE_MATRIX_PARAM,
        "replaceQuery" => op::QUERY,
        "queryParam" => op::QUERY_PARAM,
        "replaceQueryParam" => op::REPLACE_QUERY_PARAM,
        "fragment" => op::FRAGMENT,
        "resolveTemplate"
        | "resolveTemplateFromEncoded"
        | "resolveTemplates"
        | "resolveTemplatesFromEncoded" => op::RESOLVE,
        "buildFromMap" | "buildFromEncodedMap" => op::MAP,
        "build" | "buildFromEncoded" => op::BUILD,
        "toTemplate" => op::TEMPLATE,
        _ => anyhow::bail!("unexpected UriBuilder method {name}"),
    };
    let params = desc.split_once(')').unwrap().0;
    let boolean = params.ends_with('Z');
    let temp = 1 + params.matches(';').count() as u32 + u32::from(boolean || kind == op::PORT);
    let chars = l.classes.load("[C")?;
    field(id, 0, 0, c);
    c.push(I32Const(kind));
    arguments(id, kind, desc, temp, l, c)?;
    if kind == op::PORT {
        c.push(LocalGet(1));
    } else if boolean {
        c.extend([
            LocalGet(temp - 1),
            I32Eqz,
            I32Const(op::ALLOW_SLASH),
            I32Mul,
        ]);
    } else {
        c.push(I32Const(if name.contains("Encoded") {
            op::ENCODED
        } else {
            0
        }));
    }
    c.extend([
        I32Const(0),
        ArrayNewDefault(chars),
        Call(l.import(Import::RestUriTransform)),
        LocalSet(temp + 4),
        LocalSet(temp),
        LocalSet(temp + 5),
        LocalGet(temp + 4),
        I32Const(2),
        I32Eq,
        If(E),
    ]);
    throw(builtin("jakarta/ws/rs/core/UriBuilderException"), l, c);
    c.extend([End, LocalGet(temp + 4), If(E)]);
    throw(INVALID, l, c);
    c.push(End);
    if matches!(kind, op::TEMPLATE | op::BUILD | op::MAP) {
        c.extend([LocalGet(temp), cast(chars), StructNew(l.runtime_string())]);
        if kind != op::TEMPLATE {
            c.push(Call(static_call(
                id,
                builtin("java/net/URI"),
                "create",
                "(Ljava/lang/String;)Ljava/net/URI;",
                l,
            )?));
        }
    } else {
        c.extend([
            LocalGet(0),
            cast(id),
            LocalGet(temp + 5),
            StructSet {
                struct_type_index: id,
                field_index: 0,
            },
            LocalGet(0),
        ]);
    }
    Ok(vec![PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32, EXT])
}
