//! Editor panes track a viewport only within the delegate's size bounds.
use super::*;
const DIM: &str = "java/awt/Dimension";
const AWT: &str = "java/awt/Component";
const UI: &str = "javax/swing/plaf/ComponentUI";
const GET_DIM: &str = "()Ljava/awt/Dimension;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let pref = m.name == "getPreferredSize";
    let mut c = vec![];
    nonnull(0, l, &mut c);
    let port = l.classes.load("javax/swing/JViewport")?;
    let dim = l.classes.load(DIM)?;
    macro_rules! call {
        ($t:expr,$name:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $name, $d), false)?.0)
        };
    }
    macro_rules! axis {
        ($key:expr) => {{
            c.extend([
                cast(dim),
                StructGet {
                    struct_type_index: dim,
                    field_index: read_slot(l, class, m, DIM, $key, "I")?,
                },
            ])
        }};
    }
    macro_rules! bound {
        ($method:expr,$key:expr) => {{
            c.extend([
                LocalGet(2),
                RefIsNull,
                If(BlockType::Result(ValType::I32)),
                LocalGet(0),
                call!(AWT, $method, GET_DIM),
            ]);
            axis!($key);
            c.extend([
                Else,
                LocalGet(2),
                LocalGet(0),
                call!(
                    UI,
                    $method,
                    "(Ljavax/swing/JComponent;)Ljava/awt/Dimension;"
                ),
            ]);
            axis!($key);
            c.push(End);
        }};
    }
    if pref {
        c.extend([
            LocalGet(0),
            Call(
                l.special_call(
                    class,
                    &method(TEXT_COMPONENT, "getPreferredSize", GET_DIM),
                    false,
                )?
                .0,
            ),
            LocalSet(3),
        ]);
    }
    c.extend([
        LocalGet(0),
        call!(AWT, "getParent", "()Ljava/awt/Container;"),
        LocalTee(1),
        RefTestNonNull(HeapType::Concrete(port)),
        I32Eqz,
        If(E),
        if pref { LocalGet(3) } else { I32Const(0) },
        Return,
        End,
        LocalGet(0),
        call!(
            TEXT_COMPONENT,
            "getUI",
            unjw_swing::api::highlighter::GET_TEXT_UI
        ),
        LocalSet(2),
    ]);
    for (key, get, tracks, out) in [
        ("width", "getWidth", "getScrollableTracksViewportWidth", 6),
        (
            "height",
            "getHeight",
            "getScrollableTracksViewportHeight",
            7,
        ),
    ] {
        if pref {
            c.push(LocalGet(3));
            axis!(key);
            c.extend([
                LocalSet(out),
                LocalGet(0),
                call!(PANE, tracks, "()Z"),
                I32Eqz,
                If(E),
            ]);
        } else if m.name != tracks {
            continue;
        }
        c.extend([LocalGet(1), call!(AWT, get, "()I"), LocalSet(4)]);
        bound!("getMinimumSize", key);
        c.push(LocalSet(5));
        if pref {
            c.extend([
                LocalGet(4),
                I32Eqz,
                I32Eqz,
                LocalGet(4),
                LocalGet(5),
                I32LtS,
                I32And,
                If(E),
                LocalGet(5),
                LocalGet(out),
                I32Ne,
                If(E),
                I32Const(1),
                LocalSet(8),
                LocalGet(5),
                LocalSet(out),
                End,
                End,
                End,
            ]);
        } else {
            c.extend([
                LocalGet(4),
                LocalGet(5),
                I32GeS,
                If(BlockType::Result(ValType::I32)),
                LocalGet(4),
            ]);
            bound!("getMaximumSize", key);
            c.extend([I32LeS, Else, I32Const(0), End]);
        }
    }
    if pref {
        let id = l.allocate(class, DIM)?;
        let init = l
            .construct(class, &method(DIM, "<init>", "(II)V"), id, id)?
            .context("pane size")?;
        c.extend([
            LocalGet(8),
            If(E),
            l.new_object(id),
            LocalTee(3),
            LocalGet(6),
            LocalGet(7),
            Call(init),
            End,
            LocalGet(3),
        ]);
    }
    c.push(End);
    let mut locals = vec![PAYLOAD; 3];
    locals.extend([ValType::I32; 5]);
    Ok(Body::new(locals, c))
}
