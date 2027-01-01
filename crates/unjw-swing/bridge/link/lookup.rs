//! The AWT implementation has one event queue per guest VM. The context
//! follows that queue and all widget references stay on its guest heap.
use super::*;
use u::{ACTION, CONTEXT as CTX, LOOKUP as LOOK};
use unjw_swing::api::{
    component::COMPONENT as JC,
    laf::MANAGER,
    lookup as u, synth as s,
    text_views::themes::{GET_CONTEXT, SYNTH_UI},
};
const E: BlockType = BlockType::Empty;
const I: ValType = ValType::I32;
const MAP: &str = "java/util/HashMap";
const PUT: &str = "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;";
const BY_LOCALE: &str = "(Ljava/lang/Object;Ljava/util/Locale;)Ljava/lang/Object;";
pub(super) mod style;
fn global<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    name: &str,
    ty: &str,
) -> Result<W<'static>> {
    let write = m.name == "<clinit>";
    let idx = l
        .field(
            class,
            m,
            &FieldRef {
                class: m.class.clone(),
                name: name.into(),
                descriptor: ty.into(),
            },
            true,
            write,
        )?
        .index;
    Ok(if write {
        GlobalSet(idx)
    } else {
        GlobalGet(idx)
    })
}
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($o, $k, $d), $o == SYNTH_UI)?
                    .0,
            )
        };
    }
    macro_rules! stat {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($o, $k, $d), false)?)
        };
    }
    macro_rules! make {
        ($o:expr,$i:expr) => {{
            let id = l.allocate(class, $o)?;
            let init = l
                .construct(class, &method($o, "<init>", "()V"), id, id)?
                .context("Swing context value")?;
            c.extend([l.new_object(id), LocalTee($i), Call(init), LocalGet($i)]);
        }};
    }
    macro_rules! read {
        ($key:expr,$d:expr) => {
            field(class, read_slot(l, class, m, n, $key, $d)?, 0, &mut c)
        };
    }
    if n == ACTION
        || matches!(k, "<init>" | "getDefault")
        || (n == CTX && !matches!(k, "current" | "<clinit>"))
    {
        nonnull(0, l, &mut c);
    }
    match (n, k) {
        (CTX, "<clinit>") => {
            locals.push(PAYLOAD);
            make!(CTX, 0);
            c.push(global(l, class, m, "instance", u::CTX)?);
        }
        (CTX, "<init>") => {
            locals.push(PAYLOAD);
            c.extend([LocalGet(0), cast(class)]);
            make!(MAP, 1);
            c.push(store(class, slot(l, class, m, n, "values", s::MAP)?));
        }
        (CTX, "current") => c.push(global(l, class, m, "instance", u::CTX)?),
        (CTX, _) => {
            read!("values", s::MAP);
            c.push(LocalGet(1));
            if k == "put" {
                c.extend([LocalGet(2), call!(MAP, k, PUT), W::Drop]);
            } else {
                c.push(call!(MAP, k, u::GET));
            }
        }
        (ACTION, "<init>") => c.extend([
            LocalGet(0),
            cast(class),
            LocalGet(1),
            store(class, slot(l, class, m, n, "name", s::STR)?),
        ]),
        (ACTION, "getName") => read!("name", s::STR),
        (ACTION, "getValue") => {
            c.extend([
                LocalGet(1),
                Call(
                    l.string_literal(&"Name".encode_utf16().collect::<Vec<_>>())
                        .1,
                ),
                RefEq,
                If(BlockType::Result(PAYLOAD)),
            ]);
            read!("name", s::STR);
            c.extend([Else, RefNull(NULL_REF), End]);
        }
        (ACTION, "isEnabled") => c.extend([
            LocalGet(0),
            RefNull(NULL_REF),
            call!(ACTION, "accept", "(Ljava/lang/Object;)Z"),
        ]),
        (ACTION, "accept") => c.push(I32Const(1)),
        // An immutable UIAction has no mutable values or property listeners.
        (
            ACTION,
            "putValue"
            | "setEnabled"
            | "addPropertyChangeListener"
            | "removePropertyChangeListener",
        ) => {}
        (LOOK | u::SYNTH, "<init>") => {}
        (LOOK, "setDefaultLookup" | "get") => {
            let context = l.classes.load(CTX)?;
            c.extend([
                Call(l.initialize(context)),
                stat!(CTX, "current", u::CURRENT),
                Call(l.class_mirror(class).1),
            ]);
            if k == "setDefaultLookup" {
                c.extend([LocalGet(0), call!(CTX, "put", u::PUT)]);
            } else {
                locals.push(PAYLOAD);
                c.extend([
                    call!(CTX, "get", u::GET),
                    LocalTee(3),
                    RefIsNull,
                    If(BlockType::Result(PAYLOAD)),
                    LocalGet(2),
                    LocalGet(0),
                    call!(JC, "getLocale", "()Ljava/util/Locale;"),
                    stat!(MANAGER, "get", BY_LOCALE),
                    Else,
                    LocalGet(3),
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    call!(LOOK, "getDefault", u::VALUE),
                    End,
                ]);
            }
        }
        (LOOK, "getDefault") => c.extend([
            LocalGet(3),
            LocalGet(1),
            call!(JC, "getLocale", "()Ljava/util/Locale;"),
            stat!(MANAGER, "get", BY_LOCALE),
        ]),
        (u::SYNTH, "getDefault") => {
            locals.push(PAYLOAD);
            let option = l.classes.load(unjw_swing::api::option_pane::SYNTH)?;
            let ui = l.classes.load(SYNTH_UI)?;
            let parent = l.special_call(class, &method(LOOK, k, u::VALUE), false)?.0;
            c.extend([
                LocalGet(2),
                RefTestNonNull(HeapType::Concrete(option)),
                If(E),
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                Call(parent),
                LocalTee(4),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(4),
                Return,
                End,
                End,
                LocalGet(2),
            ]);
            l.type_test(ui, &mut c);
            c.extend([
                If(BlockType::Result(PAYLOAD)),
                LocalGet(2),
                LocalGet(1),
                call!(SYNTH_UI, "getContext", GET_CONTEXT),
                LocalTee(4),
                call!(s::CONTEXT, "getStyle", s::GET_STYLE),
                LocalGet(4),
                LocalGet(3),
                call!(s::STYLE, "get", s::READ),
                Else,
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                Call(parent),
                End,
            ]);
        }
        (LOOK, _) => {
            let (_, d) = u::TYPES
                .into_iter()
                .find(|(name, _)| *name == k)
                .context("typed DefaultLookup")?;
            let (ty, fallback) = match d {
                "I" => ("java/lang/Number", I32Const(-1)),
                "Z" => ("java/lang/Boolean", I32Const(0)),
                _ => (&d[1..d.len() - 1], RefNull(NULL_REF)),
            };
            let v = l.signature(&m.descriptor)?.params.len() as u32;
            let id = l.classes.load(ty)?;
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                stat!(LOOK, "get", u::VALUE),
                LocalTee(v),
            ]);
            l.type_test(id, &mut c);
            c.extend([
                If(BlockType::Result(if d.starts_with('L') {
                    PAYLOAD
                } else {
                    I
                })),
                LocalGet(v),
            ]);
            match d {
                "I" => c.push(call!(ty, "intValue", "()I")),
                "Z" => c.push(call!(ty, "booleanValue", "()Z")),
                _ => {}
            }
            c.extend([Else, if v == 4 { LocalGet(3) } else { fallback }, End]);
        }
        _ => bail!("unknown Swing lookup {n}.{k}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
