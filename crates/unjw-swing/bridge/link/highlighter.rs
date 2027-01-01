//! Highlight tags own document Positions rather than copied integer offsets.
//! They remain valid across edits and while a highlighter is detached.
mod painter;
mod view;
use super::*;
use unjw_swing::api::{
    component::COMPONENT,
    highlighter::{
        ARRAY, COLOR, CONTRACT, DEFAULT, DEFAULT_TYPE, EDITOR, GET_TEXT_UI, HIGHLIGHT_TYPE, INFO,
        INSTALL, LAYER_INFO, LAYER_PAINTER, LAYERED, LAYERS, MODEL_VIEW, ONE_VIEW, PAINT,
        PAINT_LAYER, PAINTER, PAINTER_API, PAINTER_TYPE, POS, RESOURCE, SET, VECTOR_TYPE, VIEW,
    },
    laf as look,
    text::{BAD, CREATE_POS, DOC, ELEMENT, GET_DOC, POSITION, TEXT_COMPONENT},
};
const EMPTY: BlockType = BlockType::Empty;
const AWT: &str = "java/awt/Component";
const VECTOR: &str = "java/util/Vector";
const RECT: &str = "java/awt/Rectangle";
const RECT_TYPE: &str = "Ljava/awt/Rectangle;";
const SHAPE: &str = "java/awt/Shape";
const GRAPHICS: &str = "java/awt/Graphics";
const COLOR_TYPE: &str = "javax/swing/plaf/ColorUIResource";
const CHANGE: &str = "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V";
const MAP_POS: &str = "(Ljavax/swing/text/JTextComponent;I)Ljava/awt/Rectangle;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    if n == VIEW && unjw_swing::api::highlighter::view::handles(k, &m.descriptor) {
        return view::bind(l, class, m);
    }
    if matches!(n, VIEW | PAINTER) || k == "draw" {
        return painter::bind(l, class, m);
    }
    let mut c = vec![];
    let mut locals = vec![];
    if k != "<clinit>" {
        nonnull(0, l, &mut c);
    }
    macro_rules! vf {
        ($t:expr,$k:expr,$d:expr) => {
            l.virtual_call(
                class,
                &method($t, $k, $d),
                matches!($t, CONTRACT | DOC | POSITION),
            )?
            .0
        };
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(vf!($t, $k, $d))
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, n, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($k:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, n, $k, $d)?),
            ])
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! new{($ty:expr,$id:expr,$sig:expr $(,$v:expr)*)=>{{
        let ty=l.allocate(class,$ty)?;
        let ctor=l.construct(class,&method($ty,"<init>",$sig),ty,ty)?.context("highlighter dependency")?;
        c.extend([Call(l.initialize(ty)),l.new_object(ty),LocalTee($id),$($v,)*Call(ctor)]);
    }};}
    macro_rules! global {
        ($key:expr,$d:expr) => {
            l.field(
                class,
                m,
                &FieldRef {
                    class: DEFAULT.into(),
                    name: $key.into(),
                    descriptor: $d.into(),
                },
                true,
                k == "<clinit>",
            )?
            .index
        };
    }
    macro_rules! vec_ref {
        () => {
            get!("highlights", VECTOR_TYPE)
        };
    }
    macro_rules! check_tag {
        () => {{
            nonnull(1, l, &mut c);
            let info = l.classes.load(INFO)?;
            c.extend([
                LocalGet(1),
                RefTestNonNull(HeapType::Concrete(info)),
                I32Eqz,
                If(EMPTY),
            ]);
            throw(Builtin::ClassCastException, l, &mut c);
            c.push(End);
        }};
    }
    macro_rules! damage {
        () => {{
            get!("component", EDITOR);
            c.extend([RefIsNull, I32Eqz, If(EMPTY)]);
            get!("component", EDITOR);
            c.extend([call!(AWT, "repaint", "()V"), End]);
        }};
    }
    match (n, k) {
        (TEXT_COMPONENT, "initHighlighter") => {
            locals.push(PAYLOAD);
            new!(RESOURCE, 1, "()V");
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(TEXT_COMPONENT, "setHighlighter", SET),
            ]);
            for (key, property, fallback) in [
                ("selectionColor", "TextArea.selectionBackground", 0xb8cfe5),
                (
                    "selectedTextColor",
                    "TextArea.selectionForeground",
                    0x333333,
                ),
                ("disabledTextColor", "TextArea.inactiveForeground", 0x999999),
            ] {
                c.extend([
                    lit!(property),
                    Call(l.call(
                        class,
                        &method(
                            look::MANAGER,
                            "getColor",
                            "(Ljava/lang/Object;)Ljava/awt/Color;",
                        ),
                        false,
                    )?),
                    LocalTee(1),
                    RefIsNull,
                    If(EMPTY),
                ]);
                new!(COLOR_TYPE, 1, "(I)V", I32Const(fallback));
                c.push(End);
                put!(key, COLOR, LocalGet(1));
            }
        }
        (TEXT_COMPONENT, "getUI") => field(
            class,
            read_slot(
                l,
                class,
                m,
                COMPONENT,
                "ui",
                "Ljavax/swing/plaf/ComponentUI;",
            )?,
            0,
            &mut c,
        ),
        (TEXT_COMPONENT, "setUI") => c.extend([
            LocalGet(0),
            LocalGet(1),
            Call(
                l.special_call(
                    class,
                    &method(COMPONENT, "setUI", "(Ljavax/swing/plaf/ComponentUI;)V"),
                    false,
                )?
                .0,
            ),
        ]),
        (TEXT_COMPONENT, "modelToView") => c.extend([
            LocalGet(0),
            call!(TEXT_COMPONENT, "getUI", GET_TEXT_UI),
            LocalGet(0),
            LocalGet(1),
            call!(look::TEXT_DELEGATE, k, MAP_POS),
        ]),
        (TEXT_COMPONENT, "getHighlighter") => get!("highlighter", HIGHLIGHT_TYPE),
        (TEXT_COMPONENT, "getSelectionColor") => get!("selectionColor", COLOR),
        (TEXT_COMPONENT, "getSelectedTextColor") => get!("selectedTextColor", COLOR),
        (TEXT_COMPONENT, "getDisabledTextColor") => get!("disabledTextColor", COLOR),
        (
            TEXT_COMPONENT,
            "setHighlighter"
            | "setSelectionColor"
            | "setSelectedTextColor"
            | "setDisabledTextColor",
        ) => {
            let high = k == "setHighlighter";
            let (key, ty) = match k {
                "setHighlighter" => ("highlighter", HIGHLIGHT_TYPE),
                "setSelectedTextColor" => ("selectedTextColor", COLOR),
                "setDisabledTextColor" => ("disabledTextColor", COLOR),
                _ => ("selectionColor", COLOR),
            };
            locals.push(PAYLOAD);
            get!(key, ty);
            c.push(LocalSet(2));
            if high {
                c.extend([
                    LocalGet(2),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(2),
                    LocalGet(0),
                    call!(CONTRACT, "deinstall", INSTALL),
                    End,
                ]);
            }
            put!(key, ty, LocalGet(1));
            if high {
                c.extend([
                    LocalGet(1),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(1),
                    LocalGet(0),
                    call!(CONTRACT, "install", INSTALL),
                    End,
                ]);
            }
            c.extend([
                LocalGet(0),
                lit!(key),
                LocalGet(2),
                LocalGet(1),
                call!(COMPONENT, "firePropertyChange", CHANGE),
            ]);
            if !high {
                c.extend([LocalGet(0), call!(AWT, "repaint", "()V")]);
            }
        }
        (DEFAULT, "<clinit>") => {
            locals.push(PAYLOAD);
            let arr = l.classes.load(ARRAY)?;
            c.extend([
                I32Const(0),
                l.new_array(arr),
                GlobalSet(global!("noHighlights", ARRAY)),
            ]);
            new!(PAINTER, 0, "(Ljava/awt/Color;)V", RefNull(NULL_REF));
            c.extend([
                LocalGet(0),
                GlobalSet(global!("DefaultPainter", DEFAULT_TYPE)),
            ]);
        }
        (RESOURCE | DEFAULT, "<init>") => {
            let parent = if n == RESOURCE { DEFAULT } else { LAYERED };
            let ty = l.classes.load(parent)?;
            if let Some(init) = l.construct(class, &method(parent, k, "()V"), ty, class)? {
                c.extend([LocalGet(0), Call(init)]);
            }
            if n == DEFAULT {
                locals.push(PAYLOAD);
                new!(VECTOR, 1, "()V");
                put!("highlights", VECTOR_TYPE, LocalGet(1));
                put!("drawsLayeredHighlights", "Z", I32Const(1));
            }
        }
        (LAYERED | LAYER_PAINTER, "<init>") => {}
        (DEFAULT, "install") => {
            put!("component", EDITOR, LocalGet(1));
            c.extend([LocalGet(0), call!(DEFAULT, "removeAllHighlights", "()V")]);
        }
        (DEFAULT, "deinstall") => put!("component", EDITOR, RefNull(NULL_REF)),
        (DEFAULT, "getDrawsLayeredHighlights") => get!("drawsLayeredHighlights", "Z"),
        (DEFAULT, "setDrawsLayeredHighlights") => put!("drawsLayeredHighlights", "Z", LocalGet(1)),
        (DEFAULT, "getHighlights") => {
            let arr = l.classes.load(ARRAY)?;
            locals.extend([ValType::I32, PAYLOAD]);
            vec_ref!();
            c.extend([
                call!(VECTOR, "size", "()I"),
                LocalTee(1),
                I32Eqz,
                If(EMPTY),
                GlobalGet(global!("noHighlights", ARRAY)),
                Return,
                End,
            ]);
            vec_ref!();
            c.extend([
                LocalGet(1),
                l.new_array(arr),
                LocalTee(2),
                call!(VECTOR, "copyInto", "([Ljava/lang/Object;)V"),
                LocalGet(2),
            ]);
        }
        (DEFAULT, "addHighlight" | "changeHighlight") => {
            let add = k == "addHighlight";
            let start = if add { 1 } else { 2 };
            let end = start + 1;
            locals.extend([PAYLOAD, PAYLOAD]);
            let bad = l.allocate(class, BAD)?;
            let ctor = l
                .construct(
                    class,
                    &method(BAD, "<init>", "(Ljava/lang/String;I)V"),
                    bad,
                    bad,
                )?
                .context("highlight offset")?;
            for (id, min, msg) in [
                (
                    start,
                    I32Const(0),
                    if add {
                        "Invalid start offset"
                    } else {
                        "Invalid beginning of the range"
                    },
                ),
                (
                    end,
                    LocalGet(start),
                    if add {
                        "Invalid end offset"
                    } else {
                        "Invalid end of the range"
                    },
                ),
            ] {
                c.extend([
                    LocalGet(id),
                    min,
                    I32LtS,
                    If(EMPTY),
                    l.new_object(bad),
                    LocalTee(4),
                    lit!(msg),
                    LocalGet(id),
                    Call(ctor),
                    LocalGet(4),
                    Throw(exceptions::TAG),
                    End,
                ]);
            }
            get!("component", EDITOR);
            c.extend([call!(TEXT_COMPONENT, "getDocument", GET_DOC), LocalSet(4)]);
            let info = l.allocate(class, INFO)?;
            if add {
                let layer = l.allocate(class, LAYER_INFO)?;
                c.extend([
                    LocalGet(0),
                    call!(DEFAULT, "getDrawsLayeredHighlights", "()Z"),
                    LocalGet(3),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(LAYER_PAINTER)?)),
                    I32And,
                    If(BlockType::Result(PAYLOAD)),
                    l.new_object(layer),
                    Else,
                    l.new_object(info),
                    End,
                    LocalTee(5),
                    cast(info),
                    LocalGet(3),
                    store(info, slot(l, class, m, INFO, "painter", PAINTER_TYPE)?),
                ]);
            } else {
                check_tag!();
                c.extend([LocalGet(1), LocalSet(5)]);
                let layer = l.classes.load(LAYER_INFO)?;
                c.extend([
                    LocalGet(1),
                    RefTestNonNull(HeapType::Concrete(layer)),
                    If(EMPTY),
                    LocalGet(1),
                    cast(layer),
                    RefNull(NULL_REF),
                    store(layer, slot(l, class, m, LAYER_INFO, "damage", RECT_TYPE)?),
                    End,
                ]);
            }
            for (key, id) in [("p0", start), ("p1", end)] {
                c.extend([
                    LocalGet(5),
                    cast(info),
                    LocalGet(4),
                    LocalGet(id),
                    call!(DOC, "createPosition", CREATE_POS),
                    store(info, slot(l, class, m, INFO, key, POS)?),
                ]);
            }
            if add {
                vec_ref!();
                c.extend([
                    LocalGet(5),
                    call!(VECTOR, "addElement", "(Ljava/lang/Object;)V"),
                ]);
            }
            damage!();
            if add {
                c.push(LocalGet(5));
            }
        }
        (DEFAULT, "removeHighlight") => {
            check_tag!();
            vec_ref!();
            c.extend([
                LocalGet(1),
                call!(VECTOR, "removeElement", "(Ljava/lang/Object;)Z"),
                Drop,
            ]);
            damage!();
        }
        (DEFAULT, "removeAllHighlights") => {
            get!("component", EDITOR);
            c.extend([RefIsNull, If(EMPTY)]);
            throw(Builtin::NullPointerException, l, &mut c);
            c.push(End);
            vec_ref!();
            c.extend([call!(VECTOR, "size", "()I"), If(EMPTY)]);
            vec_ref!();
            c.push(call!(VECTOR, "removeAllElements", "()V"));
            damage!();
            c.push(End);
        }
        (INFO, "getPainter") => get!("painter", PAINTER_TYPE),
        (INFO, "getStartOffset" | "getEndOffset") => {
            get!(if k == "getStartOffset" { "p0" } else { "p1" }, POS);
            c.push(call!(POSITION, "getOffset", "()I"));
        }
        (INFO, "query") => {
            for (id, key) in [(0, "getStartOffset"), (1, "getEndOffset")] {
                c.extend([
                    LocalGet(1),
                    I32Const(id),
                    I32Eq,
                    If(EMPTY),
                    LocalGet(0),
                    call!(INFO, key, "()I"),
                    Return,
                    End,
                ]);
            }
            c.extend([
                LocalGet(0),
                RefTestNonNull(HeapType::Concrete(l.classes.load(LAYER_INFO)?)),
            ]);
        }
        (DEFAULT, "paint" | "paintLayeredHighlights") => {
            let layered = k == "paintLayeredHighlights";
            vec_ref!();
            c.push(LocalGet(1));
            if layered {
                for id in 2..=6 {
                    c.push(LocalGet(id));
                }
            } else {
                locals.extend([PAYLOAD, PAYLOAD]);
                get!("component", EDITOR);
                c.extend([RefIsNull, If(EMPTY), Return, End]);
                get!("component", EDITOR);
                c.extend([
                    call!(AWT, "getBounds", "()Ljava/awt/Rectangle;"),
                    LocalSet(2),
                ]);
                get!("component", EDITOR);
                c.extend([
                    call!(COMPONENT, "getInsets", "()Ljava/awt/Insets;"),
                    LocalSet(3),
                ]);
                let r = l.classes.load(RECT)?;
                let inset = "java/awt/Insets";
                let it = l.classes.load(inset)?;
                for (key, leading, trailing) in [
                    ("x", "left", ""),
                    ("y", "top", ""),
                    ("width", "left", "right"),
                    ("height", "top", "bottom"),
                ] {
                    c.extend([LocalGet(2), cast(r)]);
                    if !trailing.is_empty() {
                        field(r, read_slot(l, class, m, RECT, key, "I")?, 2, &mut c);
                    }
                    field(it, read_slot(l, class, m, inset, leading, "I")?, 3, &mut c);
                    if !trailing.is_empty() {
                        field(it, read_slot(l, class, m, inset, trailing, "I")?, 3, &mut c);
                        c.extend([I32Add, I32Sub]);
                    }
                    c.push(store(r, slot(l, class, m, RECT, key, "I")?));
                }
                c.extend([I32Const(0), I32Const(0), LocalGet(2)]);
                get!("component", EDITOR);
                c.push(RefNull(NULL_REF));
            }
            c.extend([
                I32Const(i32::from(layered)),
                RefFunc(vf!(VECTOR, "size", "()I")),
                RefFunc(vf!(VECTOR, "elementAt", "(I)Ljava/lang/Object;")),
                RefFunc(vf!(INFO, "query", "(I)I")),
                RefFunc(vf!(INFO, "draw", LAYERS)),
                Call(l.import(Import::SwingHighlightPaint)),
            ]);
        }
        _ => bail!("unknown highlighter method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
