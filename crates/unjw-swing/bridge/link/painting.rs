//! Swing's internal drawing, hit-testing and component utilities.
use super::*;
use p::UTILS as U;
use unjw_swing::api::{
    basic_borders as bg,
    component::{COMPONENT as JC, MENU_ITEM as ITEM},
    laf::MANAGER,
    menu::SUBMENU as MENU,
    menu_layout as ml, painting as p,
};
const E: BlockType = BlockType::Empty;
const I: ValType = ValType::I32;
const A: &str = "java/awt/Component";
const G: &str = "java/awt/Graphics";
const G2: &str = "java/awt/Graphics2D";
const TX: &str = "java/awt/geom/AffineTransform";
const RECT: &str = "java/awt/Rectangle";
const FM: &str = "java/awt/FontMetrics";
const FONT: &str = "java/awt/Font";
const STR: &str = "java/lang/String";
const INT: &str = "java/lang/Integer";
const BOOL: &str = "java/lang/Boolean";
const SW: &str = "javax/swing/SwingUtilities";
const TEXT: &str = "javax/swing/text/JTextComponent";
const MOUSE: &str = "java/awt/event/MouseEvent";
const GET: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
const PUT: &str = "(Ljava/lang/Object;Ljava/lang/Object;)V";
fn lit<R: Read + Seek>(l: &mut Linker<R>, s: &str) -> W<'static> {
    Call(l.string_literal(&s.encode_utf16().collect::<Vec<_>>()).1)
}
fn global<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    n: &str,
    k: &str,
    d: &str,
    write: bool,
) -> Result<W<'static>> {
    let i = l
        .field(
            class,
            m,
            &FieldRef {
                class: n.into(),
                name: k.into(),
                descriptor: d.into(),
            },
            true,
            write,
        )?
        .index;
    Ok(if write { GlobalSet(i) } else { GlobalGet(i) })
}
macro_rules! ops {
    ($l:ident,$class:ident,$m:ident,$c:ident) => {
        macro_rules! call {
            ($o:expr,$k:expr,$d:expr) => {{
                let owner = $l.classes.load($o)?;
                Call(
                    $l.virtual_call($class, &method($o, $k, $d), $l.classes.is_interface(owner))?
                        .0,
                )
            }};
        }
        #[allow(unused_macros)]
        macro_rules! stat {
            ($o:expr,$k:expr,$d:expr) => {
                Call($l.call($class, &method($o, $k, $d), false)?)
            };
        }
        macro_rules! test {
            ($o:expr) => {
                RefTestNonNull(HeapType::Concrete($l.classes.load($o)?))
            };
        }
        #[allow(unused_macros)]
        macro_rules! read {
            ($o:expr,$i:expr,$k:expr) => {
                field(
                    $l.classes.load($o)?,
                    read_slot($l, $class, $m, $o, $k, "I")?,
                    $i,
                    &mut $c,
                )
            };
        }
        #[allow(unused_macros)]
        macro_rules! ctor {
            ($o:expr,$d:expr,$i:expr) => {
                Call(
                    $l.construct($class, &method($o, "<init>", $d), $i, $i)?
                        .context("Swing utility value")?,
                )
            };
        }
    };
}
mod graphics;
mod menu;
mod text;
mod widgets;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    ops!(l, class, m, c);
    match k {
        "<init>" => nonnull(0, l, &mut c),
        "canAccessSystemClipboard" => c.extend([
            stat!("java/awt/GraphicsEnvironment", "isHeadless", "()Z"),
            I32Eqz,
        ]),
        "<clinit>" => {
            locals.push(PAYLOAD);
            for (name, ty, s) in p::KEYS {
                let o = if name == p::TEXT_KEY {
                    ml::KEY
                } else {
                    "java/lang/StringBuffer"
                };
                let id = l.allocate(class, o)?;
                c.extend([
                    l.new_object(id),
                    LocalTee(0),
                    lit(l, s),
                    ctor!(o, "(Ljava/lang/String;)V", id),
                    LocalGet(0),
                    global(l, class, m, U, name, ty, true)?,
                ]);
            }
            let frc = "java/awt/font/FontRenderContext";
            let id = l.allocate(class, frc)?;
            c.extend([
                lit(l, "CR"),
                global(l, class, m, U, "IMPLIED_CR", ml::STR, true)?,
                l.new_object(id),
                LocalTee(0),
                RefNull(NULL_REF),
                I32Const(0),
                I32Const(0),
                ctor!(frc, "(Ljava/awt/geom/AffineTransform;ZZ)V", id),
                LocalGet(0),
                global(l, class, m, U, "DEFAULT_FRC", p::FRC, true)?,
            ]);
        }
        "getSystemMnemonicKeyMask" => c.push(I32Const(8)),
        "setAltGraphMask" => c.extend([LocalGet(0), I32Const(8192), I32Or]),
        "clipRound" => c.extend([
            LocalGet(0),
            F64Const(0.5f64.into()),
            F64Sub,
            F64Ceil,
            I32TruncSatF64S,
        ]),
        "submit" => {
            nonnull(0, l, &mut c);
            let future = "java/util/concurrent/FutureTask";
            let id = l.allocate(class, future)?;
            let args = d.split(')').next().unwrap();
            let i = if args.contains("Runnable") { 2 } else { 1 };
            locals.push(PAYLOAD);
            c.extend([l.new_object(id), LocalTee(i), LocalGet(0)]);
            if i == 2 {
                c.push(LocalGet(1));
            }
            c.extend([
                ctor!(future, &format!("{args})V"), id),
                LocalGet(i),
                stat!(SW, "invokeLater", "(Ljava/lang/Runnable;)V"),
                LocalGet(i),
            ]);
        }
        "makeIcon" => c.extend([
            LocalGet(0),
            LocalGet(2),
            stat!(
                "javax/swing/LookAndFeel",
                k,
                "(Ljava/lang/Class;Ljava/lang/String;)Ljava/lang/Object;"
            ),
        ]),
        "getBoolean" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(JC, "getClientProperty", GET),
                LocalTee(2),
                test!(BOOL),
                If(BlockType::Result(I)),
                LocalGet(2),
                call!(BOOL, "booleanValue", "()Z"),
                Else,
                LocalGet(1),
                stat!(MANAGER, k, "(Ljava/lang/Object;)Z"),
                End,
            ]);
        }
        "getUIDefaultsInt" => {
            let i = l.signature(d)?.params.len() as u32;
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                if d.contains("Locale") {
                    LocalGet(1)
                } else {
                    RefNull(NULL_REF)
                },
                stat!(
                    MANAGER,
                    "get",
                    "(Ljava/lang/Object;Ljava/util/Locale;)Ljava/lang/Object;"
                ),
                LocalTee(i),
                test!(INT),
                If(E),
                LocalGet(i),
                call!(INT, "intValue", "()I"),
                Return,
                End,
                LocalGet(i),
                test!(STR),
                If(E),
                Block(BlockType::Result(PAYLOAD)),
                TryTable(
                    E,
                    std::borrow::Cow::Borrowed(&[wasm_encoder::Catch::One {
                        tag: exceptions::TAG,
                        label: 0,
                    }]),
                ),
                LocalGet(i),
                stat!(INT, "parseInt", "(Ljava/lang/String;)I"),
                Return,
                End,
                Unreachable,
                End,
                LocalTee(i),
                test!("java/lang/NumberFormatException"),
                I32Eqz,
                If(E),
                LocalGet(i),
                Throw(exceptions::TAG),
                End,
                End,
                if d.ends_with("I)I") {
                    LocalGet(i - 1)
                } else {
                    I32Const(0)
                },
            ]);
        }
        "liesInHorizontal" | "liesInVertical" => {
            let h = k == "liesInHorizontal";
            let axis = if h { "x" } else { "y" };
            let n = if h { 4 } else { 3 };
            let (origin, point, len, bound) = (n, n + 1, n + 2, n + 3);
            locals.extend([I; 4]);
            let id = l.classes.load(p::SECTION)?;
            c.push(Call(l.initialize(id)));
            read!(RECT, 0, axis);
            c.push(LocalSet(origin));
            read!("java/awt/Point", 1, axis);
            c.push(LocalSet(point));
            read!(RECT, 0, if h { "width" } else { "height" });
            c.extend([
                LocalSet(len),
                LocalGet(n - 1),
                If(BlockType::Result(I)),
                I32Const(10),
                LocalGet(len),
                I32Const(3),
                I32DivS,
                LocalGet(len),
                I32Const(30),
                I32GeS,
                Select,
                Else,
                LocalGet(len),
                I32Const(2),
                I32DivS,
                End,
                LocalSet(bound),
            ]);
            for before in [true, false] {
                if before {
                    c.extend([
                        LocalGet(point),
                        LocalGet(origin),
                        LocalGet(bound),
                        I32Add,
                        I32LtS,
                        If(E),
                    ]);
                } else {
                    c.extend([
                        LocalGet(n - 1),
                        I32Eqz,
                        LocalGet(point),
                        LocalGet(origin),
                        LocalGet(len),
                        I32Add,
                        LocalGet(bound),
                        I32Sub,
                        I32GeS,
                        I32Or,
                        If(E),
                    ]);
                }
                for left in [true, false] {
                    if left {
                        c.extend([
                            if h { LocalGet(2) } else { I32Const(1) },
                            If(BlockType::Result(PAYLOAD)),
                        ]);
                    } else {
                        c.push(Else);
                    }
                    c.push(GlobalGet(super::sorter::enum_field(
                        l,
                        class,
                        m,
                        p::SECTION,
                        if before == left {
                            "LEADING"
                        } else {
                            "TRAILING"
                        },
                    )?));
                }
                c.extend([End, Return, End]);
            }
            c.push(GlobalGet(super::sorter::enum_field(
                l,
                class,
                m,
                p::SECTION,
                "MIDDLE",
            )?));
        }
        "paintCheckIcon" | "paintIcon" | "paintAccText" | "paintArrowIcon" => {
            return menu::bind(l, class, m);
        }
        "paintBorder"
        | "applyInsets"
        | "drawVLine"
        | "drawHLine"
        | "drawRect"
        | "isScaledGraphics"
        | "getGraphics2D"
        | "getAndSetAntialisingHintForScaledGraphics"
        | "setAntialiasingHintForScaledGraphics"
        | "isFloatingPointScale"
        | "isScaleChanged"
        | "putAATextInfo" => return graphics::bind(l, class, m),
        "getTreePath"
        | "adjustFocus"
        | "shouldIgnore"
        | "loc2IndexFileList"
        | "pointOutsidePrefSize"
        | "setLeadAnchorWithoutSelection"
        | "compositeRequestFocus"
        | "tabbedPaneChangeFocusTo"
        | "setSkipClickCount"
        | "getAdjustedClickCount"
        | "convertColumnIndexToModel"
        | "convertColumnIndexToView" => return widgets::bind(l, class, m),
        _ => return text::bind(l, class, m),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
