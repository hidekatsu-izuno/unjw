//! Synth editors, renderer labels and current-value painting.
use super::*;
use unjw_swing::api::{
    component::LABEL,
    renderer,
    resources::{ICON, RESOURCE},
};
const CELL: &str = "javax/swing/ListCellRenderer";
const RECT: &str = "java/awt/Rectangle";
const PANE: &str = "javax/swing/CellRendererPane";
const OBJ: BlockType = BlockType::Result(PAYLOAD);
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), $t == CELL)?.0)
        };
    }
    macro_rules! direct {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.special_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, n, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! new {($t:expr,$d:expr,$i:expr $(,$v:expr)*)=>{{
 let ty=l.allocate(class,$t)?;
 let ctor=l.construct(class,&method($t,"<init>",$d),ty,ty)?.context("combo display dependency")?;
 c.extend([l.new_object(ty),LocalTee($i),$($v,)*Call(ctor)]);
 }};}
    match k {
        "<init>" => {
            let base = if n == spec::RENDER {
                LABEL
            } else {
                BASIC_RESOURCE
            };
            let ty = l.classes.load(base)?;
            let ctor = l
                .construct(class, &method(base, k, "()V"), ty, class)?
                .context("combo display base")?;
            c.extend([LocalGet(0), Call(ctor)]);
            if n == spec::RENDER {
                c.extend([
                    LocalGet(0),
                    cast(class),
                    LocalGet(1),
                    store(class, slot(l, class, m, n, "this$0", spec::OWNER)?),
                    LocalGet(0),
                    lit!(" "),
                    call!(LABEL, "setText", WRITE_TEXT),
                ]);
            }
        }
        "createEditorComponent" => {
            locals.push(PAYLOAD);
            new!(INPUT, "(Ljava/lang/String;I)V", 1, lit!(""), I32Const(9));
            c.extend([
                LocalGet(1),
                lit!("ComboBox.textField"),
                call!(INPUT, "setName", WRITE_TEXT),
                LocalGet(1),
            ]);
        }
        "getName" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                direct!(LABEL, k, d),
                LocalTee(1),
                RefIsNull,
                If(OBJ),
                lit!("ComboBox.renderer"),
                Else,
                LocalGet(1),
                End,
            ]);
        }
        "getListCellRendererComponent" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                lit!("ComboBox.listRenderer"),
                call!(LABEL, "setName", WRITE_TEXT),
            ]);
            for attr in ["Background", "Foreground"] {
                c.extend([
                    LocalGet(0),
                    LocalGet(4),
                    If(OBJ),
                    LocalGet(1),
                    call!(
                        jlist::WIDGET,
                        &format!("getSelection{attr}"),
                        "()Ljava/awt/Color;"
                    ),
                    Else,
                    LocalGet(1),
                    call!(jlist::WIDGET, &format!("get{attr}"), "()Ljava/awt/Color;"),
                    End,
                    call!(LABEL, &format!("set{attr}"), "(Ljava/awt/Color;)V"),
                ]);
            }
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(jlist::WIDGET, "getFont", "()Ljava/awt/Font;"),
                call!(LABEL, "setFont", "(Ljava/awt/Font;)V"),
                LocalGet(2),
            ]);
            let icon = l.classes.load(ICON)?;
            l.type_test(icon, &mut c);
            c.extend([
                If(EMPTY),
                LocalGet(0),
                LocalGet(2),
                call!(LABEL, "setIcon", "(Ljavax/swing/Icon;)V"),
                LocalGet(0),
                lit!(""),
                call!(LABEL, "setText", WRITE_TEXT),
                Else,
                LocalGet(0),
                LocalGet(2),
                RefIsNull,
                If(OBJ),
                lit!(" "),
                Else,
                LocalGet(2),
                call!("java/lang/Object", "toString", READ_TEXT),
                LocalTee(6),
                call!(STR, "length", "()I"),
                If(OBJ),
                LocalGet(6),
                Else,
                lit!(" "),
                End,
                End,
                call!(LABEL, "setText", WRITE_TEXT),
                End,
            ]);
            get!("this$0", spec::OWNER);
            c.extend([
                call!(SYNTH, "getComboBox", spec::GET_BOX),
                LocalTee(6),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                LocalGet(6),
                call!(BOX, "isEnabled", "()Z"),
                call!(LABEL, "setEnabled", "(Z)V"),
                LocalGet(0),
                LocalGet(6),
                call!(
                    BOX,
                    "getComponentOrientation",
                    "()Ljava/awt/ComponentOrientation;"
                ),
                call!(
                    LABEL,
                    "setComponentOrientation",
                    "(Ljava/awt/ComponentOrientation;)V"
                ),
                End,
                LocalGet(0),
            ]);
        }
        "paint" if n == spec::RENDER => c.extend([LocalGet(0), LocalGet(1), direct!(LABEL, k, d)]),
        "paint" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            get!("comboBox", BOX_TYPE);
            c.extend([
                LocalSet(3),
                LocalGet(0),
                cast(class),
                LocalGet(3),
                call!(BOX, "hasFocus", "()Z"),
                store(class, slot(l, class, m, n, "hasFocus", "Z")?),
                LocalGet(3),
                call!(BOX, "isEditable", "()Z"),
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                call!(BASIC, "rectangleForCurrentValue", base::RECT),
                LocalSet(4),
                LocalGet(0),
                LocalGet(2),
                LocalGet(4),
            ]);
            get!("hasFocus", "Z");
            c.extend([call!(SYNTH, "paintCurrentValue", base::PAINT), End]);
            get!("currentValuePane", base::PANE);
            c.push(call!(PANE, "removeAll", "()V"));
        }
        "paintCurrentValue" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, INT, INT, INT, INT, INT]);
            get!("comboBox", BOX_TYPE);
            c.extend([
                LocalTee(4),
                call!(BOX, "getRenderer", spec::CREATE_RENDERER),
            ]);
            get!("listBox", jlist::LTYPE);
            c.extend([
                LocalGet(4),
                call!(BOX, "getSelectedItem", GET),
                I32Const(-1),
                I32Const(0),
                I32Const(0),
                call!(CELL, "getListCellRendererComponent", jlist::RENDER),
                LocalTee(5),
            ]);
            let resource = l.classes.load(RESOURCE)?;
            l.type_test(resource, &mut c);
            c.extend([
                If(EMPTY),
                LocalGet(5),
                lit!("ComboBox.renderer"),
                call!(AWT, "setName", WRITE_TEXT),
                End,
            ]);
            get!("forceOpaque", "Z");
            c.push(LocalGet(5));
            let jc = l.classes.load(COMPONENT)?;
            l.type_test(jc, &mut c);
            c.extend([
                I32And,
                LocalTee(7),
                If(EMPTY),
                LocalGet(5),
                I32Const(0),
                call!(COMPONENT, "setOpaque", "(Z)V"),
                End,
            ]);
            let rect = l.classes.load(RECT)?;
            for (field_name, i) in [("x", 8), ("y", 9), ("width", 10), ("height", 11)] {
                field(
                    rect,
                    read_slot(l, class, m, RECT, field_name, "I")?,
                    2,
                    &mut c,
                );
                c.push(LocalSet(i));
            }
            let ins = l.classes.load(INS)?;
            get!("padding", base::INSETS);
            c.extend([LocalTee(6), RefIsNull, I32Eqz, If(EMPTY)]);
            for (i, side) in [
                (8, "left"),
                (9, "top"),
                (10, "left"),
                (10, "right"),
                (11, "top"),
                (11, "bottom"),
            ] {
                c.push(LocalGet(i));
                field(ins, read_slot(l, class, m, INS, side, "I")?, 6, &mut c);
                c.extend([if i < 10 { I32Add } else { I32Sub }, LocalSet(i)]);
            }
            c.push(End);
            get!("currentValuePane", base::PANE);
            c.extend([
                LocalGet(1),
                LocalGet(5),
                LocalGet(4),
                LocalGet(8),
                LocalGet(9),
                LocalGet(10),
                LocalGet(11),
                LocalGet(5),
            ]);
            let panel = l.classes.load("javax/swing/JPanel")?;
            l.type_test(panel, &mut c);
            c.extend([
                call!(PANE, "paintComponent", renderer::VALIDATE),
                LocalGet(7),
                If(EMPTY),
                LocalGet(5),
                I32Const(1),
                call!(COMPONENT, "setOpaque", "(Z)V"),
                End,
            ]);
        }
        "getDefaultSize" => {
            locals.push(PAYLOAD);
            new!(spec::RENDER, spec::INIT, 1, LocalGet(0));
            c.extend([LocalGet(0), LocalGet(1)]);
            get!("listBox", jlist::LTYPE);
            c.extend([
                lit!(" "),
                I32Const(-1),
                I32Const(0),
                I32Const(0),
                call!(CELL, "getListCellRendererComponent", jlist::RENDER),
                call!(BASIC, "getSizeForComponent", base::FOR_COMP),
            ]);
        }
        "getMinimumSize" => {
            locals.extend([PAYLOAD, PAYLOAD, INT]);
            get!("isMinimumSizeDirty", "Z");
            c.extend([
                LocalSet(4),
                LocalGet(0),
                LocalGet(1),
                direct!(BASIC, k, d),
                LocalSet(2),
                LocalGet(4),
                If(EMPTY),
            ]);
            get!("arrowButton", base::ARROW);
            c.extend([call!(PUSH, "getInsets", "()Ljava/awt/Insets;"), LocalSet(3)]);
            let ins = l.classes.load(INS)?;
            let dim = l.classes.load(DIM)?;
            for (name, a, b) in [("width", "left", "right"), ("height", "top", "bottom")] {
                c.extend([LocalGet(2), cast(dim)]);
                field(dim, read_slot(l, class, m, DIM, name, "I")?, 2, &mut c);
                for side in [a, b] {
                    field(ins, read_slot(l, class, m, INS, side, "I")?, 3, &mut c);
                    c.push(I32Add);
                }
                c.push(store(dim, slot(l, class, m, DIM, name, "I")?));
            }
            get!("cachedMinimumSize", base::DIM);
            for key in ["width", "height"] {
                field(dim, read_slot(l, class, m, DIM, key, "I")?, 2, &mut c);
            }
            c.extend([call!(DIM, "setSize", "(II)V"), End, LocalGet(2)]);
        }
        _ => bail!("unknown combo paint operation {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
