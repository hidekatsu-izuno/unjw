//! Active desktop properties cache configured values until the toolkit
//! publishes a change. A single event dispatch refreshes all application frames.
use super::*;
use unjw_swing::api::{
    UTILITIES,
    defaults::{ACTIVE, CREATE, LAZY},
    desktop_property as p,
    laf::MANAGER,
    resources::{COLOR, FONT},
};
const E: BlockType = BlockType::Empty;
const WEAK: &str = "java/lang/ref/WeakReference";
const WEAK_REF: &str = "Ljava/lang/ref/WeakReference;";
const TOOLKIT: &str = "java/awt/Toolkit";
const GET_LAF: &str = "()Ljavax/swing/LookAndFeel;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let (n, k, d) = (m.class.as_str(), m.name.as_str(), m.descriptor.as_str());
    if k == "installKeybindings" {
        return super::basic_look::bind(l, class, m);
    }
    let mut locals = vec![];
    let mut c = vec![];
    if k != "flushUnreferencedProperties" {
        nonnull(0, l, &mut c);
    }
    macro_rules! call {
        ($t:expr,$key:expr,$sig:expr) => {
            Call(
                l.virtual_call(class, &method($t, $key, $sig), matches!($t, LAZY | ACTIVE))?
                    .0,
            )
        };
    }
    macro_rules! stat {
        ($t:expr,$key:expr,$sig:expr) => {
            Call(l.call(class, &method($t, $key, $sig), false)?)
        };
    }
    macro_rules! toolkit {
        () => {
            stat!(TOOLKIT, "getDefaultToolkit", "()Ljava/awt/Toolkit;")
        };
    }
    macro_rules! get {
        ($key:expr,$sig:expr) => {
            field(class, read_slot(l, class, m, n, $key, $sig)?, 0, &mut c)
        };
    }
    macro_rules! put{($key:expr,$sig:expr,$($v:expr),+)=>{c.extend([LocalGet(0),cast(class),$($v,)+store(class,slot(l,class,m,n,$key,$sig)?)])}}
    macro_rules! pending {
        () => {
            l.field(
                class,
                m,
                &FieldRef {
                    class: p::DESKTOP.into(),
                    name: "pending".into(),
                    descriptor: "Z".into(),
                },
                true,
                false,
            )?
            .index
        };
    }
    macro_rules! ctor {
        ($ty:expr,$sig:expr,$id:expr) => {
            Call(
                l.construct(class, &method($ty, "<init>", $sig), $id, $id)?
                    .context("desktop property")?,
            )
        };
    }
    match (n, k) {
        (p::UPDATE, "<init>") => put!("owner", p::OWNER, LocalGet(1)),
        (p::UPDATE, "run") => {
            get!("owner", p::OWNER);
            c.extend([
                call!(p::DESKTOP, "updateAllUIs", "()V"),
                I32Const(0),
                GlobalSet(pending!()),
            ]);
        }
        (p::LISTENER, "<init>") => {
            let id = l.allocate(class, WEAK)?;
            locals.push(PAYLOAD);
            c.extend([
                l.new_object(id),
                LocalTee(2),
                LocalGet(1),
                ctor!(WEAK, "(Ljava/lang/Object;)V", id),
            ]);
            put!("target", WEAK_REF, LocalGet(2));
            put!("laf", p::LAF, stat!(MANAGER, "getLookAndFeel", GET_LAF));
            put!(
                "key",
                p::STRING,
                LocalGet(1),
                call!(p::DESKTOP, "getKey", p::GET_KEY)
            );
        }
        (p::LISTENER, "expired") => {
            get!("target", WEAK_REF);
            c.extend([call!(WEAK, "get", p::VALUE), RefIsNull]);
        }
        (p::LISTENER, "dispose") => {
            c.push(toolkit!());
            get!("key", p::STRING);
            c.extend([
                LocalGet(0),
                call!(TOOLKIT, "removePropertyChangeListener", p::REGISTER),
            ]);
        }
        (p::LISTENER, "propertyChange") => {
            locals.push(PAYLOAD);
            get!("target", WEAK_REF);
            c.extend([
                call!(WEAK, "get", p::VALUE),
                LocalTee(2),
                RefIsNull,
                stat!(MANAGER, "getLookAndFeel", GET_LAF),
            ]);
            get!("laf", p::LAF);
            c.extend([
                RefEq,
                I32Eqz,
                I32Or,
                If(E),
                LocalGet(0),
                call!(n, "dispose", "()V"),
                Return,
                End,
                LocalGet(2),
            ]);
            get!("laf", p::LAF);
            c.extend([
                call!(p::DESKTOP, "invalidate", p::INVALIDATE),
                LocalGet(2),
                call!(p::DESKTOP, "updateUI", "()V"),
            ]);
        }
        (p::DESKTOP, "<init>") => {
            put!("key", p::STRING, LocalGet(1));
            put!("fallback", p::OBJ, LocalGet(2));
            c.push(stat!(n, "flushUnreferencedProperties", "()V"));
        }
        (_, "<init>") => {}
        (_, "getKey") => get!("key", p::STRING),
        (_, "getDefaultValue") => get!("fallback", p::OBJ),
        (_, "invalidate") if d == p::INVALIDATE => {
            c.extend([LocalGet(0), call!(n, "invalidate", "()V")])
        }
        (_, "invalidate") => put!("value", p::OBJ, RefNull(NULL_REF)),
        (_, "createValue") => {
            locals.push(PAYLOAD);
            get!("value", p::OBJ);
            c.extend([LocalTee(2), RefIsNull, If(E)]);
            for method in ["getValueFromDesktop", "getDefaultValue"] {
                c.extend([
                    LocalGet(0),
                    LocalGet(0),
                    call!(n, method, p::VALUE),
                    call!(n, "configureValue", p::CONFIGURE),
                    LocalSet(2),
                ]);
                if method == "getValueFromDesktop" {
                    c.extend([LocalGet(2), RefIsNull, If(E)]);
                }
            }
            c.push(End);
            put!("value", p::OBJ, LocalGet(2));
            c.extend([End, LocalGet(2)]);
        }
        (_, "configureValue") => {
            locals.push(PAYLOAD);
            for (base, wrapper, ctor) in [
                ("java/awt/Color", COLOR, "(Ljava/awt/Color;)V"),
                ("java/awt/Font", FONT, "(Ljava/awt/Font;)V"),
            ] {
                let id = l.allocate(class, wrapper)?;
                c.extend([
                    LocalGet(1),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(base)?)),
                    If(E),
                    l.new_object(id),
                    LocalTee(2),
                    LocalGet(1),
                    ctor!(wrapper, ctor, id),
                    LocalGet(2),
                    Return,
                    End,
                ]);
            }
            for ty in [LAZY, ACTIVE] {
                let id = l.classes.load(ty)?;
                c.extend([
                    Call(l.class_mirror(id).1),
                    LocalGet(1),
                    call!("java/lang/Class", "isInstance", "(Ljava/lang/Object;)Z"),
                    If(E),
                    LocalGet(1),
                    RefNull(NULL_REF),
                    call!(ty, "createValue", CREATE),
                    Return,
                    End,
                ]);
            }
            c.push(LocalGet(1));
        }
        (_, "getValueFromDesktop" | "flushUnreferencedProperties") => {
            let list = "java/util/ArrayList";
            let idx = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: n.into(),
                        name: "listeners".into(),
                        descriptor: "Ljava/util/ArrayList;".into(),
                    },
                    true,
                    false,
                )?
                .index;
            if k == "getValueFromDesktop" {
                locals.push(PAYLOAD);
                let id = l.allocate(class, p::LISTENER)?;
                get!("listening", "Z");
                c.extend([
                    I32Eqz,
                    If(E),
                    l.new_object(id),
                    LocalTee(1),
                    LocalGet(0),
                    ctor!(p::LISTENER, p::TASK, id),
                    toolkit!(),
                    LocalGet(0),
                    call!(n, "getKey", p::GET_KEY),
                    LocalGet(1),
                    call!(TOOLKIT, "addPropertyChangeListener", p::REGISTER),
                    GlobalGet(idx),
                    LocalGet(1),
                    call!(list, "add", "(Ljava/lang/Object;)Z"),
                    Drop,
                ]);
                put!("listening", "Z", I32Const(1));
                c.extend([
                    End,
                    toolkit!(),
                    LocalGet(0),
                    call!(n, "getKey", p::GET_KEY),
                    call!(
                        TOOLKIT,
                        "getDesktopProperty",
                        "(Ljava/lang/String;)Ljava/lang/Object;"
                    ),
                ]);
            } else {
                locals.extend([PAYLOAD, ValType::I32, PAYLOAD]);
                let id = l.allocate(class, list)?;
                c.extend([
                    GlobalGet(idx),
                    LocalTee(0),
                    RefIsNull,
                    If(E),
                    l.new_object(id),
                    LocalTee(0),
                    Call(
                        l.construct(class, &method(list, "<init>", "()V"), id, id)?
                            .context("property listeners")?,
                    ),
                    LocalGet(0),
                    GlobalSet(idx),
                    Return,
                    End,
                    LocalGet(0),
                    call!(list, "size", "()I"),
                    LocalSet(1),
                    Block(E),
                    Loop(E),
                    LocalGet(1),
                    I32Eqz,
                    BrIf(1),
                    LocalGet(0),
                    LocalGet(1),
                    I32Const(1),
                    I32Sub,
                    LocalTee(1),
                    call!(list, "get", "(I)Ljava/lang/Object;"),
                    LocalTee(2),
                    call!(p::LISTENER, "expired", "()Z"),
                    If(E),
                    LocalGet(2),
                    call!(p::LISTENER, "dispose", "()V"),
                    LocalGet(0),
                    LocalGet(1),
                    call!(list, "remove", "(I)Ljava/lang/Object;"),
                    Drop,
                    End,
                    Br(0),
                    End,
                    End,
                ]);
            }
        }
        (_, "updateUI") => {
            let id = l.allocate(class, p::UPDATE)?;
            locals.push(PAYLOAD);
            c.extend([
                GlobalGet(pending!()),
                I32Eqz,
                If(E),
                I32Const(1),
                GlobalSet(pending!()),
                l.new_object(id),
                LocalTee(1),
                LocalGet(0),
                ctor!(p::UPDATE, p::TASK, id),
                LocalGet(1),
                stat!(UTILITIES, "invokeLater", "(Ljava/lang/Runnable;)V"),
                End,
            ]);
        }
        (_, "updateAllUIs" | "updateWindowUI") => {
            locals.extend([PAYLOAD, ValType::I32]);
            let arr = if k == "updateAllUIs" {
                c.push(stat!("java/awt/Frame", "getFrames", "()[Ljava/awt/Frame;"));
                l.classes.load("[Ljava/awt/Frame;")?
            } else {
                c.extend([
                    LocalGet(0),
                    stat!(
                        UTILITIES,
                        "updateComponentTreeUI",
                        "(Ljava/awt/Component;)V"
                    ),
                    LocalGet(0),
                    call!("java/awt/Window", "getOwnedWindows", "()[Ljava/awt/Window;"),
                ]);
                l.classes.load("[Ljava/awt/Window;")?
            };
            c.extend([
                LocalSet(1),
                Block(E),
                Loop(E),
                LocalGet(2),
                LocalGet(1),
                cast(arr),
                ArrayLen,
                I32GeS,
                BrIf(1),
                LocalGet(1),
                cast(arr),
                LocalGet(2),
                ArrayGet(arr),
                stat!(n, "updateWindowUI", "(Ljava/awt/Window;)V"),
                LocalGet(2),
                I32Const(1),
                I32Add,
                LocalSet(2),
                Br(0),
                End,
                End,
            ]);
        }
        _ => bail!("unknown desktop property {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
