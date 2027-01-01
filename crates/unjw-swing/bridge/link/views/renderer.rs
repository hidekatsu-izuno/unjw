//! Renderer callbacks retain guest ownership of colours, borders and dimensions.
use super::*;
use unjw_swing::api::{
    laf, resources,
    table_component::LOCATION,
    table_header::GET_HEADER,
    views::renderer::{BORDER, COLUMN_HEADER, GET_BORDER},
};
const DIM: &str = "java/awt/Dimension";
const GET_COLOR: &str = "()Ljava/awt/Color;";
const SET_COLOR: &str = "(Ljava/awt/Color;)V";
pub(in super::super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let (owner, key, d) = (m.class.as_str(), m.name.as_str(), m.descriptor.as_str());
    if key != "<clinit>" {
        nonnull(0, l, &mut c);
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($t, $k, $d), $t == RENDERER)?
                    .0,
            )
        };
    }
    macro_rules! base {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.special_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! lookup {
        ($s:expr,$k:expr,$d:expr) => {
            c.extend([
                lit!($s),
                Call(l.call(class, &method(laf::MANAGER, $k, $d), false)?),
            ])
        };
    }
    macro_rules! border {
        ($s:expr) => {
            lookup!(
                $s,
                "getBorder",
                "(Ljava/lang/Object;)Ljavax/swing/border/Border;"
            )
        };
    }
    macro_rules! color {
        ($s:expr) => {
            lookup!($s, "getColor", "(Ljava/lang/Object;)Ljava/awt/Color;")
        };
    }
    macro_rules! static_border {
        ($s:expr) => {
            l.field(
                class,
                m,
                &FieldRef {
                    class: DEFAULT_RENDERER.into(),
                    name: $s.into(),
                    descriptor: BORDER.into(),
                },
                true,
                key == "<clinit>",
            )?
            .index
        };
    }
    macro_rules! resource {
        () => {{
            let r = l.classes.load(resources::RESOURCE)?;
            l.type_test(r, &mut c);
        }};
    }
    macro_rules! init{($t:expr,$d:expr,$id:expr $(,$arg:expr)*)=>{{
let ty=l.allocate(class,$t)?;
let ctor=l.construct(class,&method($t,"<init>",$d),ty,ty)?.context("table renderer")?;
c.extend([l.new_object(ty),LocalTee($id),$($arg,)*Call(ctor)]);
}}}
    match key {
        "<clinit>" => {
            locals.push(PAYLOAD);
            init!(
                resources::EMPTY_BORDER,
                "(IIII)V",
                0,
                I32Const(1),
                I32Const(1),
                I32Const(1),
                I32Const(1)
            );
            for s in ["DEFAULT_NO_FOCUS_BORDER", "noFocusBorder"] {
                c.extend([LocalGet(0), GlobalSet(static_border!(s))]);
            }
        }
        "getNoFocusBorder" => {
            c.push(Call(l.initialize(class)));
            locals.push(PAYLOAD);
            let user = static_border!("noFocusBorder");
            border!("Table.cellNoFocusBorder");
            c.extend([
                LocalTee(1),
                RefIsNull,
                I32Eqz,
                GlobalGet(user),
                RefIsNull,
                GlobalGet(user),
                GlobalGet(static_border!("DEFAULT_NO_FOCUS_BORDER")),
                RefEq,
                I32Or,
                I32And,
                If(BlockType::Result(PAYLOAD)),
                LocalGet(1),
                Else,
                GlobalGet(user),
                End,
            ]);
        }
        "sizeWidthToFit" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(0),
                call!(
                    COLUMN,
                    "getHeaderRenderer",
                    "()Ljavax/swing/table/TableCellRenderer;"
                ),
                LocalTee(1),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(1),
                RefNull(NULL_REF),
                LocalGet(0),
                call!(COLUMN, "getHeaderValue", "()Ljava/lang/Object;"),
                I32Const(0),
                I32Const(0),
                I32Const(0),
                I32Const(0),
                call!(RENDERER, "getTableCellRendererComponent", RENDER),
                LocalSet(2),
            ]);
            for (size, width) in [
                ("Minimum", "Min"),
                ("Maximum", "Max"),
                ("Preferred", "Preferred"),
            ] {
                c.extend([
                    LocalGet(0),
                    LocalGet(2),
                    call!(AWT, &format!("get{size}Size"), "()Ljava/awt/Dimension;"),
                    LocalSet(3),
                ]);
                field(
                    l.classes.load(DIM)?,
                    read_slot(l, class, m, DIM, "width", "I")?,
                    3,
                    &mut c,
                );
                c.push(call!(COLUMN, &format!("set{width}Width"), "(I)V"));
            }
            c.extend([
                LocalGet(0),
                LocalGet(0),
                call!(COLUMN, "getPreferredWidth", "()I"),
                call!(COLUMN, "setWidth", "(I)V"),
                End,
            ]);
        }
        "createDefaultHeaderRenderer" => {
            locals.push(PAYLOAD);
            init!(COLUMN_HEADER, "()V", 1);
            c.extend([
                LocalGet(1),
                I32Const(0),
                call!(LABEL, "setHorizontalAlignment", "(I)V"),
                LocalGet(1),
            ]);
        }
        "<init>" => {
            let base = l.classes.load(DEFAULT_RENDERER)?;
            let init = l
                .construct(class, &method(DEFAULT_RENDERER, key, d), base, class)?
                .context("column header renderer")?;
            c.extend([LocalGet(0), Call(init)]);
        }
        "getTableCellRendererComponent" if owner == COLUMN_HEADER => {
            locals.push(PAYLOAD);
            c.extend([
                Block(EMPTY),
                LocalGet(1),
                RefIsNull,
                BrIf(0),
                LocalGet(1),
                call!(TABLE, "getTableHeader", GET_HEADER),
                LocalTee(7),
                RefIsNull,
                BrIf(0),
            ]);
            for (s, t) in [
                ("Foreground", COLOR),
                ("Background", COLOR),
                ("Font", "Ljava/awt/Font;"),
            ] {
                c.extend([
                    LocalGet(0),
                    LocalGet(7),
                    call!(AWT, &format!("get{s}"), &format!("(){t}")),
                    call!(AWT, &format!("set{s}"), &format!("({t})V")),
                ]);
            }
            c.extend([
                End,
                LocalGet(0),
                LocalGet(2),
                call!(DEFAULT_RENDERER, "setValue", "(Ljava/lang/Object;)V"),
                LocalGet(0),
            ]);
            border!("TableHeader.cellBorder");
            c.extend([
                call!(COMPONENT, "setBorder", "(Ljavax/swing/border/Border;)V"),
                LocalGet(0),
            ]);
        }
        "getTableCellRendererComponent" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(1),
                RefIsNull,
                If(EMPTY),
                LocalGet(0),
                Return,
                End,
                LocalGet(0),
                LocalGet(1),
                call!(
                    AWT,
                    "getComponentOrientation",
                    "()Ljava/awt/ComponentOrientation;"
                ),
                call!(
                    AWT,
                    "setComponentOrientation",
                    "(Ljava/awt/ComponentOrientation;)V"
                ),
                Block(EMPTY),
                LocalGet(1),
                call!(
                    TABLE,
                    "getDropLocation",
                    "()Ljavax/swing/JTable$DropLocation;"
                ),
                LocalTee(7),
                RefIsNull,
                BrIf(0),
            ]);
            for (axis, index) in [("Row", 5), ("Column", 6)] {
                c.extend([
                    LocalGet(7),
                    call!(LOCATION, &format!("isInsert{axis}"), "()Z"),
                    BrIf(0),
                    LocalGet(7),
                    call!(LOCATION, &format!("get{axis}"), "()I"),
                    LocalGet(index),
                    I32Ne,
                    BrIf(0),
                ]);
            }
            c.extend([LocalGet(7), LocalSet(8), I32Const(1), LocalSet(3), End]);
            for k in ["Foreground", "Background"] {
                c.extend([
                    LocalGet(3),
                    If(EMPTY),
                    LocalGet(8),
                    RefIsNull,
                    I32Eqz,
                    If(BlockType::Result(PAYLOAD)),
                ]);
                color!((format!("Table.dropCell{k}")));
                c.extend([
                    Else,
                    RefNull(NULL_REF),
                    End,
                    LocalTee(7),
                    RefIsNull,
                    If(EMPTY),
                    LocalGet(1),
                    call!(TABLE, &format!("getSelection{k}"), GET_COLOR),
                    LocalSet(7),
                    End,
                    Else,
                ]);
                field(
                    class,
                    read_slot(l, class, m, owner, &format!("unselected{k}"), COLOR)?,
                    0,
                    &mut c,
                );
                c.extend([
                    LocalTee(7),
                    RefIsNull,
                    If(EMPTY),
                    LocalGet(1),
                    call!(AWT, &format!("get{k}"), GET_COLOR),
                    LocalSet(7),
                    End,
                ]);
                if k == "Background" {
                    c.extend([LocalGet(7), RefIsNull, LocalGet(7)]);
                    resource!();
                    c.extend([I32Or, LocalGet(5), I32Const(1), I32And, I32And, If(EMPTY)]);
                    color!("Table.alternateRowColor");
                    c.extend([
                        LocalTee(8),
                        RefIsNull,
                        I32Eqz,
                        If(EMPTY),
                        LocalGet(8),
                        LocalSet(7),
                        End,
                        End,
                    ]);
                }
                c.extend([
                    End,
                    LocalGet(0),
                    LocalGet(7),
                    base!(LABEL, &format!("set{k}"), SET_COLOR),
                ]);
            }
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(AWT, "getFont", "()Ljava/awt/Font;"),
                call!(AWT, "setFont", "(Ljava/awt/Font;)V"),
                LocalGet(4),
                If(EMPTY),
                LocalGet(3),
                If(BlockType::Result(PAYLOAD)),
            ]);
            border!("Table.focusSelectedCellHighlightBorder");
            c.extend([
                Else,
                RefNull(NULL_REF),
                End,
                LocalTee(7),
                RefIsNull,
                If(EMPTY),
            ]);
            border!("Table.focusCellHighlightBorder");
            c.extend([
                LocalSet(7),
                End,
                LocalGet(0),
                LocalGet(7),
                call!(COMPONENT, "setBorder", "(Ljavax/swing/border/Border;)V"),
                Block(EMPTY),
                LocalGet(3),
                BrIf(0),
                LocalGet(1),
                LocalGet(5),
                LocalGet(6),
                call!(TABLE, "isCellEditable", "(II)Z"),
                I32Eqz,
                BrIf(0),
            ]);
            for k in ["Foreground", "Background"] {
                color!((format!("Table.focusCell{k}")));
                c.extend([
                    LocalTee(7),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(0),
                    LocalGet(7),
                    base!(LABEL, &format!("set{k}"), SET_COLOR),
                    End,
                ]);
            }
            c.extend([
                End,
                Else,
                LocalGet(0),
                LocalGet(0),
                base!(DEFAULT_RENDERER, "getNoFocusBorder", GET_BORDER),
                call!(COMPONENT, "setBorder", "(Ljavax/swing/border/Border;)V"),
                End,
                LocalGet(0),
                LocalGet(2),
                call!(DEFAULT_RENDERER, "setValue", "(Ljava/lang/Object;)V"),
                LocalGet(0),
            ]);
        }
        "updateUI" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            let colors = [(1, "Foreground"), (2, "Background")];
            for (i, k) in colors {
                field(
                    class,
                    read_slot(l, class, m, owner, &format!("unselected{k}"), COLOR)?,
                    0,
                    &mut c,
                );
                c.push(LocalSet(i));
            }
            c.extend([LocalGet(0), base!(LABEL, key, d)]);
            for (i, k) in colors {
                c.extend([LocalGet(0), LocalGet(i)]);
                resource!();
                c.extend([
                    If(BlockType::Result(PAYLOAD)),
                    RefNull(NULL_REF),
                    Else,
                    LocalGet(i),
                    End,
                    call!(DEFAULT_RENDERER, &format!("set{k}"), SET_COLOR),
                ]);
            }
        }
        "isOpaque" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([
                Block(EMPTY),
                LocalGet(0),
                call!(AWT, "getBackground", GET_COLOR),
                LocalTee(1),
                RefIsNull,
                BrIf(0),
                LocalGet(0),
            ]);
            for _ in 0..2 {
                c.extend([
                    call!(AWT, "getParent", "()Ljava/awt/Container;"),
                    LocalTee(2),
                    RefIsNull,
                    BrIf(0),
                    LocalGet(2),
                ]);
            }
            c.extend([
                call!(AWT, "isOpaque", "()Z"),
                I32Eqz,
                BrIf(0),
                LocalGet(1),
                LocalGet(2),
                call!(AWT, "getBackground", GET_COLOR),
                call!("java/lang/Object", "equals", "(Ljava/lang/Object;)Z"),
                If(EMPTY),
                I32Const(0),
                Return,
                End,
                End,
                LocalGet(0),
                base!(LABEL, key, d),
            ]);
        }
        "setIcon" => c.extend([LocalGet(0), LocalGet(1), base!(LABEL, key, d)]),
        "firePropertyChange" if d.ends_with("Object;)V") => {
            c.push(Block(EMPTY));
            for name in ["text", "labelFor", "displayedMnemonic"] {
                c.extend([LocalGet(1), lit!(name), RefEq, BrIf(0)]);
            }
            c.push(Block(EMPTY));
            for name in ["graphicsConfiguration", "font", "foreground"] {
                c.extend([LocalGet(1), lit!(name), RefEq, BrIf(0)]);
            }
            c.extend([
                Return,
                End,
                LocalGet(2),
                LocalGet(3),
                RefEq,
                If(EMPTY),
                Return,
                End,
                LocalGet(0),
                lit!("html"),
                call!(
                    COMPONENT,
                    "getClientProperty",
                    "(Ljava/lang/Object;)Ljava/lang/Object;"
                ),
                RefIsNull,
                If(EMPTY),
                Return,
                End,
                End,
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                base!(LABEL, key, d),
            ]);
        }
        // Renderer components deliberately suppress validation, repaint and boolean property events.
        "repaint" | "invalidate" | "validate" | "revalidate" | "firePropertyChange" => {}
        _ => bail!("unknown renderer method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
