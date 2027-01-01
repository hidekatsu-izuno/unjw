//! Class loading, prototypes and local overrides are per guest application.
//! Let the guest class loader, constructor and clone implementations run.
use super::*;
use crate::java::classfile::{ABSTRACT, INTERFACE, PUBLIC};
use unjw_swing::api::editor_kit::{
    pane::{FOR_TYPE, HANDLERS_MAP, PLAIN_KIT, REGISTER},
    registry::{BUILTINS, REGISTER_LOADER, REGISTER_NAME, REGISTRIES},
};

const HASH: &str = "java/util/HashMap";
const GET: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
const PUT: &str = "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;";
const THREAD: &str = "java/lang/Thread";
const LOADER: &str = "java/lang/ClassLoader";
fn registry<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    key: usize,
) -> Result<u32> {
    Ok(l.field(
        class,
        m,
        &FieldRef {
            class: PANE.into(),
            name: REGISTRIES[key].into(),
            descriptor: HANDLERS_MAP.into(),
        },
        true,
        m.name == "loadDefaultKitsIfNecessary",
    )?
    .index)
}
fn kit_classes<R: Read + Seek>(l: &mut Linker<R>) -> Vec<String> {
    // Kit classes may only be named by strings. Track application descendants
    // without making every no-argument constructor a reflection target.
    let graph = l.classes.bean_subtypes(|_| {});
    let mut pending = vec![
        KIT.to_owned(),
        DEFAULT.to_owned(),
        STYLED.to_owned(),
        PLAIN_KIT.to_owned(),
        unjw_swing::api::rtf::KIT.to_owned(),
        unjw_swing::api::html_kit::KIT.to_owned(),
    ];
    let mut names = std::collections::BTreeSet::new();
    while let Some(name) = pending.pop() {
        if names.insert(name.clone()) {
            pending.extend(graph.get(&name).into_iter().flatten().cloned());
        }
    }
    names
        .into_iter()
        .filter(|name| {
            matches!(
                name.as_str(),
                DEFAULT
                    | STYLED
                    | PLAIN_KIT
                    | unjw_swing::api::html_kit::KIT
                    | unjw_swing::api::rtf::KIT
            ) || l.classes.bean_file(name).is_some_and(|f| {
                f.access & (PUBLIC | ABSTRACT | INTERFACE) == PUBLIC
                    && f.methods.iter().any(|m| {
                        m.name == "<init>" && m.descriptor == "()V" && m.access & PUBLIC != 0
                    })
            })
        })
        .collect()
}
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut locals = vec![];
    let mut c = vec![];
    let key = m.name.as_str();
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! stat {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($t, $k, $d), false)?)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! reg {
        ($i:expr) => {
            GlobalGet(registry(l, class, m, $i)?)
        };
    }
    macro_rules! put {
        ($idx:expr,$value:expr) => {
            c.extend([
                reg!($idx),
                LocalGet(0),
                $value,
                call!(HASH, "put", PUT),
                Drop,
            ])
        };
    }
    macro_rules! context_loader {
        () => {
            c.extend([
                stat!(THREAD, "currentThread", "()Ljava/lang/Thread;"),
                call!(THREAD, "getContextClassLoader", "()Ljava/lang/ClassLoader;"),
            ])
        };
    }
    if key != "loadDefaultKitsIfNecessary" {
        nonnull(0, l, &mut c);
    }
    // A native static method may be the first use of JEditorPane.
    // Follow JEditorPane's on-demand registration before any map read.
    if matches!(
        key,
        "createEditorKitForContentType"
            | "registerEditorKitForContentType"
            | "getEditorKitClassNameForContentType"
    ) {
        c.push(stat!(PANE, "loadDefaultKitsIfNecessary", "()V"));
    }
    match key {
        "loadDefaultKitsIfNecessary" => {
            c.extend([reg!(0), RefIsNull, I32Eqz, If(E), Return, End]);
            locals.extend([PAYLOAD, PAYLOAD]);
            let id = l.allocate(class, HASH)?;
            let init = l
                .construct(class, &method(HASH, "<init>", "()V"), id, id)?
                .context("kit type registry")?;
            for i in 0..3 {
                c.extend([
                    l.new_object(id),
                    LocalTee(0),
                    Call(init),
                    LocalGet(0),
                    GlobalSet(registry(l, class, m, i)?),
                ]);
            }
            context_loader!();
            c.push(LocalSet(1));
            for (mime, ty) in BUILTINS {
                c.extend([
                    reg!(0),
                    lit!(mime),
                    lit!(ty),
                    call!(HASH, "put", PUT),
                    Drop,
                    reg!(1),
                    lit!(mime),
                    LocalGet(1),
                    call!(HASH, "put", PUT),
                    Drop,
                ]);
            }
        }
        "registerEditorKitForContentType" if m.descriptor == REGISTER_NAME => {
            c.extend([LocalGet(0), LocalGet(1)]);
            context_loader!();
            c.push(stat!(PANE, key, REGISTER_LOADER));
        }
        "registerEditorKitForContentType" => {
            nonnull(1, l, &mut c);
            put!(0, LocalGet(1));
            c.extend([
                LocalGet(2),
                RefIsNull,
                If(E),
                reg!(1),
                LocalGet(0),
                call!(HASH, "remove", GET),
                Drop,
                Else,
            ]);
            put!(1, LocalGet(2));
            c.extend([End, reg!(2), LocalGet(0), call!(HASH, "remove", GET), Drop]);
        }
        "getEditorKitClassNameForContentType" => {
            c.extend([reg!(0), LocalGet(0), call!(HASH, "get", GET)])
        }
        "createEditorKitForContentType" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);

            c.extend([
                reg!(2),
                LocalGet(0),
                call!(HASH, "get", GET),
                LocalTee(1),
                RefIsNull,
                If(E),
                reg!(0),
                LocalGet(0),
                call!(HASH, "get", GET),
                LocalTee(2),
                RefIsNull,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
                reg!(1),
                LocalGet(0),
                call!(HASH, "get", GET),
                LocalSet(3),
                Block(E),
            ]);
            exceptions::open_catch(&mut c);
            // The VM already knows the application class graph. Directly
            // dispatch the eligible no-argument constructors, including the
            // package-private PlainEditorKit accessible from JEditorPane.
            // A custom loader must still resolve the requested class.
            c.extend([LocalGet(3), RefIsNull, If(E)]);
            context_loader!();
            c.extend([
                LocalSet(3),
                End,
                LocalGet(3),
                stat!(LOADER, "getSystemClassLoader", "()Ljava/lang/ClassLoader;"),
                RefEq,
                LocalGet(3),
                RefIsNull,
                I32Or,
                If(E),
                RefNull(NULL_REF),
                LocalSet(3),
                Else,
                LocalGet(3),
                LocalGet(2),
                call!(LOADER, "loadClass", "(Ljava/lang/String;)Ljava/lang/Class;"),
                LocalTee(3),
                RefIsNull,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
                End,
                Block(E),
            ]);
            for name in kit_classes(l) {
                if l.classes.load(&name).is_err() {
                    continue;
                }
                let ty = l.allocate(class, &name)?;
                let init = l
                    .construct(class, &method(&name, "<init>", "()V"), ty, ty)?
                    .context("editor kit constructor")?;
                c.extend([
                    LocalGet(3),
                    RefIsNull,
                    If(BlockType::Result(ValType::I32)),
                    LocalGet(2),
                    lit!(name.replace('/', ".")),
                    call!("java/lang/String", "equals", "(Ljava/lang/Object;)Z"),
                    Else,
                    LocalGet(3),
                    Call(l.class_mirror(ty).1),
                    RefEq,
                    End,
                    If(E),
                    Call(l.initialize(ty)),
                    l.new_object(ty),
                    LocalTee(1),
                    Call(init),
                    Br(1),
                    End,
                ]);
            }
            c.extend([RefNull(NULL_REF), Return, End]);
            put!(2, LocalGet(1));
            c.push(Br(2));
            exceptions::close_catch(&mut c);
            c.extend([
                Drop,
                RefNull(NULL_REF),
                Return,
                End,
                End,
                LocalGet(1),
                call!(KIT, "clone", "()Ljava/lang/Object;"),
            ]);
        }
        "getEditorKitForContentType" | "setEditorKitForContentType" => {
            nonnull(1, l, &mut c);
            if key == "setEditorKitForContentType" {
                nonnull(2, l, &mut c);
            }
            field(
                class,
                read_slot(l, class, m, PANE, "typeHandlers", HANDLERS_MAP)?,
                0,
                &mut c,
            );
            if key == "setEditorKitForContentType" {
                c.extend([LocalGet(1), LocalGet(2), call!(HASH, "put", PUT), Drop]);
            } else {
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(1),
                    call!(HASH, "get", GET),
                    LocalTee(2),
                    RefIsNull,
                    If(E),
                    LocalGet(1),
                    stat!(PANE, "createEditorKitForContentType", FOR_TYPE),
                    LocalTee(2),
                    RefIsNull,
                    If(E),
                    LocalGet(0),
                    call!(PANE, "createDefaultEditorKit", GET_KIT),
                    Return,
                    End,
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    call!(PANE, "setEditorKitForContentType", REGISTER),
                    End,
                    LocalGet(2),
                ]);
            }
        }
        _ => bail!("unknown editor kit registry method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
