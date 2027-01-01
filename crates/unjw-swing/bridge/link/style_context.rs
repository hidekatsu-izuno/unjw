//! A context owns named styles, pooled small sets and fonts. References to
//! application-supplied styles and parents always stay in the guest heap.
use super::*;
use unjw_swing::api::{
    attributes::{ADD, ALL, ATTR, BOOL, GET, MUT, NAMES, PARENT, SET, SIMPLE, STYLE, VALUE},
    component_events::{LISTENER_TYPE, LISTENERS},
    events::REGISTRY,
    style_context::{CONTEXT, CT, MAP, NAMED, NT, OPS, SMALL, STRING, *},
};
const E: BlockType = BlockType::Empty;
const HASH: &str = "java/util/HashMap";
const PUT: &str = "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;";
const FONT: &str = "java/awt/Font";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let owner = m.class.as_str();
    let next = 1 + l.signature(d)?.params.len() as u32;
    macro_rules! get {
        ($key:expr,$ty:expr) => {
            field(class, read_slot(l, class, m, owner, $key, $ty)?, 0, &mut c)
        };
    }
    macro_rules! put{($key:expr,$ty:expr,$($v:expr),+)=>{c.extend([LocalGet(0),cast(class),$($v,)+store(class,slot(l,class,m,owner,$key,$ty)?)])}}
    macro_rules! call {
        ($t:expr,$name:expr,$sig:expr) => {
            Call(
                l.virtual_call(class, &method($t, $name, $sig), matches!($t, ATTR | MUT))?
                    .0,
            )
        };
    }
    macro_rules! stat {
        ($t:expr,$name:expr,$sig:expr) => {
            Call(l.call(class, &method($t, $name, $sig), false)?)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! new{($t:expr,$sig:expr,$i:expr $(,$arg:expr)*)=>{{
 let id=l.allocate(class,$t)?;let init=l.construct(class,&method($t,"<init>",$sig),id,id)?.context("style constructor")?;
 c.extend([l.new_object(id),LocalTee($i),$($arg,)*Call(init)]);
 }}}
    macro_rules! constant {
        ($t:expr,$key:expr,$ty:expr) => {{
            let id = l.classes.load($t)?;
            let index = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: $t.into(),
                        name: $key.into(),
                        descriptor: $ty.into(),
                    },
                    true,
                    false,
                )?
                .index;
            c.extend([Call(l.initialize(id)), GlobalGet(index)]);
        }};
    }
    if k != "getDefaultStyleContext" {
        nonnull(0, l, &mut c);
    }
    if owner == CONTEXT {
        match k {
            "getDefaultStyleContext" => {
                let index = l
                    .field(
                        class,
                        m,
                        &FieldRef {
                            class: CONTEXT.into(),
                            name: "defaultContext".into(),
                            descriptor: CT.into(),
                        },
                        true,
                        true,
                    )?
                    .index;
                locals.push(PAYLOAD);
                c.extend([GlobalGet(index), RefIsNull, If(E)]);
                new!(CONTEXT, "()V", 0);
                c.extend([LocalGet(0), GlobalSet(index), End, GlobalGet(index)]);
            }
            "<init>" => {
                locals.push(PAYLOAD);
                for map in ["pool", "fonts"] {
                    new!(HASH, "()V", 1);
                    put!(map, MAP, LocalGet(1));
                }
                new!(NAMED, INNER, 1, LocalGet(0));
                put!("styles", NT, LocalGet(1));
                c.extend([
                    LocalGet(0),
                    lit!("default"),
                    RefNull(NULL_REF),
                    call!(CONTEXT, "addStyle", ADD_STYLE),
                    Drop,
                ]);
            }
            "addStyle" => {
                locals.push(PAYLOAD);
                new!(NAMED, NAMED_INIT, 3, LocalGet(0), LocalGet(1), LocalGet(2));
                c.extend([LocalGet(1), RefIsNull, I32Eqz, If(E)]);
                get!("styles", NT);
                c.extend([
                    LocalGet(1),
                    LocalGet(3),
                    call!(NAMED, "addAttribute", ADD),
                    End,
                    LocalGet(3),
                ]);
            }
            "removeStyle" => {
                get!("styles", NT);
                c.extend([
                    LocalGet(1),
                    call!(NAMED, "removeAttribute", "(Ljava/lang/Object;)V"),
                ]);
            }
            "getStyle" => {
                get!("styles", NT);
                c.extend([LocalGet(1), call!(NAMED, "getAttribute", GET)]);
            }
            "getStyleNames" => {
                get!("styles", NT);
                c.push(call!(NAMED, "getAttributeNames", NAMES));
            }
            _ if k.contains("ChangeListener") => {
                get!("styles", NT);
                c.extend((1..next).map(LocalGet));
                c.push(call!(NAMED, k, d));
            }
            "getEmptySet" => constant!(SIMPLE, "EMPTY", SET),
            "reclaim" => {}
            "getCompressionThreshold" => c.push(I32Const(9)),
            "createSmallAttributeSet" => {
                locals.push(PAYLOAD);
                new!(SMALL, SMALL_INIT, 2, LocalGet(0), LocalGet(1));
                c.push(LocalGet(2));
            }
            "createLargeAttributeSet" => {
                locals.push(PAYLOAD);
                new!(SIMPLE, ALL, 2, LocalGet(1));
                c.push(LocalGet(2));
            }
            "getForeground" | "getBackground" => c.extend([LocalGet(1), stat!(STYLE, k, d)]),
            "getFontMetrics" => c.extend([
                stat!(
                    "java/awt/Toolkit",
                    "getDefaultToolkit",
                    "()Ljava/awt/Toolkit;"
                ),
                LocalGet(1),
                call!("java/awt/Toolkit", k, d),
            ]),
            "getFont" if d == SET_FONT => {
                let flag = "(Ljavax/swing/text/AttributeSet;)Z";
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    stat!(
                        STYLE,
                        "getFontFamily",
                        "(Ljavax/swing/text/AttributeSet;)Ljava/lang/String;"
                    ),
                    LocalGet(1),
                    stat!(STYLE, "isBold", flag),
                    LocalGet(1),
                    stat!(STYLE, "isItalic", flag),
                    I32Const(1),
                    I32Shl,
                    I32Or,
                    LocalGet(1),
                    stat!(STYLE, "getFontSize", "(Ljavax/swing/text/AttributeSet;)I"),
                    LocalGet(1),
                    stat!(STYLE, "isSuperscript", flag),
                    LocalGet(1),
                    stat!(STYLE, "isSubscript", flag),
                    I32Or,
                    I32Const(1),
                    I32Shl,
                    I32Sub,
                    call!(CONTEXT, "getFont", FONT_GET),
                ]);
            }
            "getFont" => {
                locals.extend([PAYLOAD, PAYLOAD]);
                new!(
                    FONT,
                    "(Ljava/lang/String;II)V",
                    4,
                    LocalGet(1),
                    LocalGet(2),
                    LocalGet(3)
                );
                get!("fonts", MAP);
                c.extend([
                    LocalGet(4),
                    call!(HASH, "get", GET),
                    LocalTee(5),
                    RefIsNull,
                    If(E),
                ]);
                get!("fonts", MAP);
                c.extend([
                    LocalGet(4),
                    LocalGet(4),
                    call!(HASH, "put", PUT),
                    Drop,
                    LocalGet(4),
                    Return,
                    End,
                    LocalGet(5),
                ]);
            }
            _ => {
                let (_, op) = OPS
                    .into_iter()
                    .find(|(name, sig)| k == *name && d == edit(sig))
                    .context("style operation")?;
                locals.extend([PAYLOAD, PAYLOAD]);
                c.extend([LocalGet(1), call!(ATTR, "getAttributeCount", "()I")]);
                match k {
                    "addAttribute" => c.extend([I32Const(1), I32Add]),
                    "addAttributes" => {
                        c.extend([LocalGet(2), call!(ATTR, "getAttributeCount", "()I"), I32Add])
                    }
                    "removeAttribute" => c.extend([I32Const(1), I32Sub]),
                    _ => {}
                }
                c.extend([
                    LocalGet(0),
                    call!(CONTEXT, "getCompressionThreshold", "()I"),
                    I32GtS,
                    If(E),
                    LocalGet(1),
                ]);
                let mutable = l.classes.load(MUT)?;
                l.type_test(mutable, &mut c);
                c.extend([
                    If(BlockType::Result(PAYLOAD)),
                    LocalGet(1),
                    Else,
                    LocalGet(0),
                    LocalGet(1),
                    call!(CONTEXT, "createLargeAttributeSet", LARGE_CREATE),
                    End,
                    LocalTee(next),
                ]);
                c.extend((2..next).map(LocalGet));
                c.extend([call!(MUT, k, op), LocalGet(next), Return, End]);
                new!(SIMPLE, ALL, next, LocalGet(1));
                c.push(LocalGet(next));
                c.extend((2..next).map(LocalGet));
                c.extend([
                    call!(SIMPLE, k, op),
                    LocalGet(0),
                    LocalGet(1),
                    call!(CONTEXT, "reclaim", ALL),
                    LocalGet(0),
                    LocalGet(next),
                    call!(CONTEXT, "createSmallAttributeSet", SMALL_CREATE),
                    LocalSet(next),
                ]);
                get!("pool", MAP);
                c.extend([
                    LocalGet(next),
                    call!(HASH, "get", GET),
                    LocalTee(next + 1),
                    RefIsNull,
                    If(E),
                ]);
                get!("pool", MAP);
                c.extend([
                    LocalGet(next),
                    LocalGet(next),
                    call!(HASH, "put", PUT),
                    Drop,
                    LocalGet(next),
                    Return,
                    End,
                    LocalGet(next + 1),
                ]);
            }
        }
    } else if owner == NAMED && (k.contains("Listener") || k == "fireStateChanged") {
        if k == "getListeners" {
            get!("listenerList", LISTENER_TYPE);
            c.extend([LocalGet(1), call!(REGISTRY, k, LISTENERS)]);
        } else {
            return super::event_dispatch::bind(
                l,
                class,
                m,
                c,
                NAMED,
                LISTENER,
                EVENT,
                true,
                Some("changeEvent"),
            );
        }
    } else {
        let small = owner == SMALL;
        match k {
            "<init>" => {
                put!("this$0", CT, LocalGet(1));
                if small {
                    locals.extend([PAYLOAD, ValType::I32]);
                    if d == SMALL_INIT {
                        new!(SIMPLE, ALL, 3, LocalGet(2));
                    } else {
                        let array = l
                            .classes
                            .reference_array()
                            .context("style attribute pairs")?;
                        new!(SIMPLE, "()V", 3);
                        nonnull(2, l, &mut c);
                        c.extend([
                            LocalGet(2),
                            cast(array),
                            ArrayLen,
                            I32Const(1),
                            I32And,
                            If(E),
                        ]);
                        throw(Builtin::ArrayIndexOutOfBoundsException, l, &mut c);
                        c.push(End);
                        c.extend([
                            Block(E),
                            Loop(E),
                            LocalGet(4),
                            LocalGet(2),
                            cast(array),
                            ArrayLen,
                            I32GeU,
                            BrIf(1),
                            LocalGet(3),
                        ]);
                        for i in 0..2 {
                            c.extend([
                                LocalGet(2),
                                cast(array),
                                LocalGet(4),
                                I32Const(i),
                                I32Add,
                                ArrayGet(array),
                            ]);
                        }
                        c.extend([
                            call!(SIMPLE, "addAttribute", ADD),
                            LocalGet(4),
                            I32Const(2),
                            I32Add,
                            LocalSet(4),
                            Br(0),
                            End,
                            End,
                        ]);
                    }
                    put!("attributes", SET, LocalGet(3));
                } else {
                    locals.push(PAYLOAD);
                    new!(REGISTRY, "()V", next);
                    put!("listenerList", LISTENER_TYPE, LocalGet(next));
                    put!(
                        "attributes",
                        SET,
                        LocalGet(1),
                        call!(CONTEXT, "getEmptySet", PARENT)
                    );
                    if d == NAMED_INIT {
                        c.extend([
                            LocalGet(2),
                            RefIsNull,
                            I32Eqz,
                            If(E),
                            LocalGet(0),
                            LocalGet(2),
                            call!(NAMED, "setName", "(Ljava/lang/String;)V"),
                            End,
                        ]);
                    }
                    if d != INNER {
                        c.extend([
                            LocalGet(next - 1),
                            RefIsNull,
                            I32Eqz,
                            If(E),
                            LocalGet(0),
                            LocalGet(next - 1),
                            call!(NAMED, "setResolveParent", ALL),
                            End,
                        ]);
                    }
                }
            }
            "getName" => {
                c.push(LocalGet(0));
                constant!(STYLE, "NameAttribute", VALUE);
                c.extend([
                    call!(NAMED, "isDefined", BOOL),
                    If(BlockType::Result(PAYLOAD)),
                    LocalGet(0),
                ]);
                constant!(STYLE, "NameAttribute", VALUE);
                c.extend([
                    call!(NAMED, "getAttribute", GET),
                    call!("java/lang/Object", "toString", STRING),
                    Else,
                    RefNull(NULL_REF),
                    End,
                ]);
            }
            "setName" => {
                c.extend([LocalGet(1), RefIsNull, I32Eqz, If(E), LocalGet(0)]);
                constant!(STYLE, "NameAttribute", VALUE);
                c.extend([LocalGet(1), call!(NAMED, "addAttribute", ADD), End]);
            }
            "setResolveParent" => {
                c.extend([LocalGet(1), RefIsNull, If(E), LocalGet(0)]);
                constant!(STYLE, "ResolveAttribute", VALUE);
                c.extend([
                    call!(NAMED, "removeAttribute", "(Ljava/lang/Object;)V"),
                    Else,
                    LocalGet(0),
                ]);
                constant!(STYLE, "ResolveAttribute", VALUE);
                c.extend([LocalGet(1), call!(NAMED, "addAttribute", ADD), End]);
            }
            "clone" | "copyAttributes" if small => c.push(LocalGet(0)),
            "copyAttributes" => {
                locals.extend([PAYLOAD, PAYLOAD]);
                get!("this$0", CT);
                c.push(LocalSet(2));
                new!(NAMED, INNER, 1, LocalGet(2));
                c.extend([LocalGet(1), cast(class)]);
                get!("attributes", SET);
                c.extend([
                    call!(ATTR, "copyAttributes", PARENT),
                    store(class, slot(l, class, m, NAMED, "attributes", SET)?),
                    LocalGet(1),
                ]);
            }
            "equals" | "hashCode" => {
                get!("attributes", SET);
                c.extend((1..next).map(LocalGet));
                c.push(call!(SIMPLE, k, d));
            }
            "toString" => {
                let b = "java/lang/StringBuilder";
                let append = call!(b, "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;");
                locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD]);
                new!(b, "()V", 1);
                if small {
                    let it = "java/util/Enumeration";
                    c.extend([
                        LocalGet(1),
                        lit!("{"),
                        append.clone(),
                        Drop,
                        LocalGet(0),
                        call!(SMALL, "getAttributeNames", NAMES),
                        LocalSet(2),
                        Block(E),
                        Loop(E),
                        LocalGet(2),
                        Call(
                            l.virtual_call(class, &method(it, "hasMoreElements", "()Z"), true)?
                                .0,
                        ),
                        I32Eqz,
                        BrIf(1),
                        LocalGet(1),
                        LocalGet(2),
                        Call(
                            l.virtual_call(
                                class,
                                &method(it, "nextElement", "()Ljava/lang/Object;"),
                                true,
                            )?
                            .0,
                        ),
                        LocalTee(3),
                        append.clone(),
                        lit!("="),
                        append.clone(),
                        LocalGet(0),
                        LocalGet(3),
                        call!(SMALL, "getAttribute", GET),
                        LocalTee(4),
                    ]);
                    let ty = l.classes.load(ATTR)?;
                    l.type_test(ty, &mut c);
                    c.extend([
                        If(BlockType::Result(PAYLOAD)),
                        lit!("AttributeSet"),
                        Else,
                        LocalGet(4),
                        End,
                        append.clone(),
                        lit!(","),
                        append.clone(),
                        Drop,
                        Br(0),
                        End,
                        End,
                        LocalGet(1),
                        lit!("}"),
                        append,
                    ]);
                } else {
                    c.extend([
                        LocalGet(1),
                        lit!("NamedStyle:"),
                        append.clone(),
                        LocalGet(0),
                        call!(NAMED, "getName", STRING),
                        append.clone(),
                        lit!(" "),
                        append.clone(),
                    ]);
                    get!("attributes", SET);
                    c.push(append);
                }
                c.push(call!(b, "toString", STRING));
            }
            _ if OPS.contains(&(k, d)) => {
                c.extend([LocalGet(0), cast(class)]);
                let clear = k == "removeAttributes" && d == ALL;
                if clear {
                    c.extend([
                        LocalGet(1),
                        LocalGet(0),
                        RefEq,
                        If(BlockType::Result(PAYLOAD)),
                    ]);
                    get!("this$0", CT);
                    c.extend([call!(CONTEXT, "getEmptySet", PARENT), Else]);
                }
                get!("this$0", CT);
                get!("attributes", SET);
                c.extend((1..next).map(LocalGet));
                c.push(call!(CONTEXT, k, &edit(d)));
                if clear {
                    c.push(End);
                }
                c.extend([
                    store(class, slot(l, class, m, NAMED, "attributes", SET)?),
                    LocalGet(0),
                    call!(NAMED, "fireStateChanged", "()V"),
                ]);
            }
            _ => {
                get!("attributes", SET);
                c.extend((1..next).map(LocalGet));
                c.push(call!(ATTR, k, d));
            }
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
