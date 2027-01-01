//! Rebuild generated tick labels when the range changes, while preserving
//! application-supplied labels, including overrides on generated positions.
use super::*;
use unjw_swing::api::{
    component::{COMPONENT, LABEL},
    range_controls::{BAR, SLIDER},
    slider_labels as labels,
    slider_labels::{
        DICT, DICT_REF, GET as GET_DICT, MARK, RESOURCE, SET as SET_DICT, SLIDER_REF, SMART,
        TABLE as HASH,
    },
};
const E: BlockType = BlockType::Empty;
const STR: &str = "java/lang/String";
const INT: &str = "java/lang/Integer";
const OBJ: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
const PUT: &str = "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;";
const ENUMERATION: &str = "java/util/Enumeration";
const KEYS: &str = "()Ljava/util/Enumeration;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($t, $k, $d), $t == ENUMERATION)?
                    .0,
            )
        };
    }
    macro_rules! stat {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($t, $k, $d), false)?)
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
    macro_rules! ctor {
        ($t:expr,$d:expr,$id:expr) => {{
            let ty = l.classes.load($t)?;
            Call(
                l.construct(class, &method($t, "<init>", $d), ty, $id)?
                    .context("slider label constructor")?,
            )
        }};
    }
    macro_rules! entry {
        ($id:expr) => {
            c.extend([
                Block(E),
                Loop(E),
                LocalGet($id),
                call!(ENUMERATION, "hasMoreElements", "()Z"),
                I32Eqz,
                BrIf(1),
                LocalGet($id),
                call!(ENUMERATION, "nextElement", "()Ljava/lang/Object;"),
            ])
        };
    }
    match (n, k) {
        (BAR, "paintBorder") => c.extend([
            LocalGet(0),
            call!(BAR, "isBorderPainted", "()Z"),
            If(E),
            LocalGet(0),
            LocalGet(1),
            direct!(COMPONENT, k, d),
            End,
        ]),
        (MARK, "<init>") => {
            c.extend([
                LocalGet(0),
                LocalGet(2),
                stat!(STR, "valueOf", "(I)Ljava/lang/String;"),
                I32Const(0),
                ctor!(LABEL, "(Ljava/lang/String;I)V", class),
            ]);
            put!("slider", SLIDER_REF, LocalGet(1));
            c.extend([
                LocalGet(0),
                lit!("Slider.label"),
                call!(MARK, "setName", "(Ljava/lang/String;)V"),
            ]);
        }
        (MARK, "getFont" | "getForeground") => {
            locals.push(PAYLOAD);
            let resource = l.classes.load(RESOURCE)?;
            c.extend([
                LocalGet(0),
                direct!(LABEL, k, d),
                LocalTee(1),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(1),
            ]);
            l.type_test(resource, &mut c);
            c.extend([I32Eqz, If(E), LocalGet(1), Return, End, End]);
            get!("slider", SLIDER_REF);
            c.extend([RefIsNull, If(E), LocalGet(1), Return, End]);
            get!("slider", SLIDER_REF);
            c.push(call!(SLIDER, k, d));
            if k == "getForeground" {
                locals.push(PAYLOAD);
                c.push(LocalTee(2));
                l.type_test(resource, &mut c);
                c.extend([
                    If(BlockType::Result(PAYLOAD)),
                    LocalGet(1),
                    Else,
                    LocalGet(2),
                    End,
                ]);
            }
        }
        (SMART, "<init>") => {
            c.extend([LocalGet(0), ctor!(HASH, "()V", class)]);
            put!("slider", SLIDER_REF, LocalGet(1));
            put!("increment", "I", LocalGet(2));
            put!("start", "I", LocalGet(3));
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet(3),
                LocalGet(1),
                call!(SLIDER, "getMinimum", "()I"),
                I32Eq,
                store(class, slot(l, class, m, n, "startAtMin", "Z")?),
                LocalGet(0),
                call!(SMART, "createLabels", "()V"),
            ]);
        }
        (SMART, "createLabels") => {
            locals.extend([ValType::I32, PAYLOAD]);
            let mark = l.allocate(class, MARK)?;
            get!("start", "I");
            c.extend([LocalSet(1), Block(E), Loop(E), LocalGet(1)]);
            get!("slider", SLIDER_REF);
            c.extend([
                call!(SLIDER, "getMaximum", "()I"),
                I32GtS,
                BrIf(1),
                l.new_object(mark),
                LocalTee(2),
            ]);
            get!("slider", SLIDER_REF);
            c.extend([
                LocalGet(1),
                ctor!(MARK, labels::INIT_MARK, mark),
                LocalGet(0),
                LocalGet(1),
                stat!(INT, "valueOf", "(I)Ljava/lang/Integer;"),
                LocalGet(2),
                call!(HASH, "put", PUT),
                Drop,
                LocalGet(1),
                I32Const(i32::MAX),
            ]);
            get!("increment", "I");
            c.extend([I32Sub, I32GtS, BrIf(1), LocalGet(1)]);
            get!("increment", "I");
            c.extend([I32Add, LocalSet(1), Br(0), End, End]);
        }
        (SMART, "propertyChange") => {
            locals.extend([PAYLOAD; 6]);
            let hash = l.allocate(class, HASH)?;
            let eq = call!(STR, "equals", "(Ljava/lang/Object;)Z");
            c.extend([
                LocalGet(1),
                call!(
                    "java/beans/PropertyChangeEvent",
                    "getPropertyName",
                    "()Ljava/lang/String;"
                ),
                LocalSet(2),
                lit!("minimum"),
                LocalGet(2),
                eq.clone(),
                If(E),
            ]);
            get!("startAtMin", "Z");
            c.extend([If(E), LocalGet(0), cast(class)]);
            get!("slider", SLIDER_REF);
            c.extend([
                call!(SLIDER, "getMinimum", "()I"),
                store(class, slot(l, class, m, n, "start", "I")?),
                End,
                Else,
                lit!("maximum"),
                LocalGet(2),
                eq,
                I32Eqz,
                If(E),
                Return,
                End,
                End,
            ]);
            get!("slider", SLIDER_REF);
            c.extend([
                call!(SLIDER, "getLabelTable", GET_DICT),
                LocalTee(3),
                RefIsNull,
                If(E),
                Return,
                End,
                l.new_object(hash),
                LocalTee(4),
                ctor!(HASH, "()V", hash),
                LocalGet(3),
                call!(DICT, "keys", KEYS),
                LocalSet(5),
            ]);
            entry!(5);
            c.extend([
                LocalSet(6),
                LocalGet(3),
                LocalGet(6),
                call!(DICT, "get", OBJ),
                LocalTee(7),
                RefTestNonNull(HeapType::Concrete(l.classes.load(MARK)?)),
                I32Eqz,
                If(E),
                LocalGet(4),
                LocalGet(6),
                LocalGet(7),
                call!(HASH, "put", PUT),
                Drop,
                End,
                Br(0),
                End,
                End,
                LocalGet(0),
                call!(HASH, "clear", "()V"),
                LocalGet(0),
                call!(SMART, "createLabels", "()V"),
                LocalGet(4),
                call!(HASH, "keys", KEYS),
                LocalSet(5),
            ]);
            entry!(5);
            c.extend([
                LocalSet(6),
                LocalGet(0),
                LocalGet(6),
                LocalGet(4),
                LocalGet(6),
                call!(HASH, "get", OBJ),
                call!(HASH, "put", PUT),
                Drop,
                Br(0),
                End,
                End,
            ]);
            get!("slider", SLIDER_REF);
            c.extend([LocalGet(0), call!(SLIDER, "setLabelTable", SET_DICT)]);
        }
        (SLIDER, "createStandardLabels") if d != labels::CREATE => c.extend([
            LocalGet(0),
            LocalGet(1),
            LocalGet(0),
            call!(SLIDER, "getMinimum", "()I"),
            call!(SLIDER, k, labels::CREATE),
        ]),
        (SLIDER, "createStandardLabels") => {
            locals.extend([PAYLOAD; 2]);
            let id = l.allocate(class, SMART)?;
            for message in [
                "Slider label start point out of range.",
                "Label increment must be > 0",
            ] {
                if message.starts_with("Slider") {
                    c.extend([
                        LocalGet(2),
                        LocalGet(0),
                        call!(SLIDER, "getMaximum", "()I"),
                        I32GtS,
                        LocalGet(2),
                        LocalGet(0),
                        call!(SLIDER, "getMinimum", "()I"),
                        I32LtS,
                        I32Or,
                    ]);
                } else {
                    c.extend([LocalGet(1), I32Const(0), I32LeS]);
                }
                c.push(If(E));
                let detail = lit!(message);
                exceptions::throw_new_with_detail(
                    l.exception(Builtin::IllegalArgumentException),
                    [detail],
                    &mut c,
                );
                c.push(End);
            }
            c.extend([
                l.new_object(id),
                LocalTee(3),
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                ctor!(SMART, labels::INIT, id),
                LocalGet(0),
                call!(SLIDER, "getLabelTable", GET_DICT),
                LocalTee(4),
            ]);
            let listener = l.classes.load(labels::PCL)?;
            l.type_test(listener, &mut c);
            c.extend([
                If(E),
                LocalGet(0),
                LocalGet(4),
                call!(SLIDER, "removePropertyChangeListener", labels::OBSERVE),
                End,
                LocalGet(0),
                LocalGet(3),
                call!(SLIDER, "addPropertyChangeListener", labels::OBSERVE),
                LocalGet(3),
            ]);
        }
        (SLIDER, "getLabelTable") => get!("labelTable", DICT_REF),
        (SLIDER, "setLabelTable") => {
            locals.push(PAYLOAD);
            get!("labelTable", DICT_REF);
            c.push(LocalSet(2));
            put!("labelTable", DICT_REF, LocalGet(1));
            c.extend([
                LocalGet(0),
                call!(SLIDER, "updateLabelUIs", "()V"),
                LocalGet(0),
                lit!("labelTable"),
                LocalGet(2),
            ]);
            get!("labelTable", DICT_REF);
            c.extend([
                call!(
                    SLIDER,
                    "firePropertyChange",
                    "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V"
                ),
                LocalGet(1),
                LocalGet(2),
                RefEq,
                I32Eqz,
                If(E),
                LocalGet(0),
                call!(SLIDER, "revalidate", "()V"),
                LocalGet(0),
                call!(SLIDER, "repaint", "()V"),
                End,
            ]);
        }
        (SLIDER, "setFont") => c.extend([
            LocalGet(0),
            LocalGet(1),
            direct!(COMPONENT, k, d),
            LocalGet(0),
            direct!(SLIDER, "updateLabelSizes", "()V"),
        ]),
        (SLIDER, "updateLabelUIs" | "updateLabelSizes") => {
            locals.extend([PAYLOAD; 3]);
            let ui = k == "updateLabelUIs";
            c.extend([
                LocalGet(0),
                call!(SLIDER, "getLabelTable", GET_DICT),
                LocalTee(1),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(1),
                call!(DICT, if ui { "keys" } else { "elements" }, KEYS),
                LocalSet(2),
            ]);
            entry!(2);
            c.push(LocalSet(3));
            if ui {
                c.extend([
                    LocalGet(1),
                    LocalGet(3),
                    call!(DICT, "get", OBJ),
                    LocalTee(3),
                    call!(COMPONENT, "updateUI", "()V"),
                ]);
            }
            c.extend([
                LocalGet(3),
                LocalGet(3),
                call!(COMPONENT, "getPreferredSize", "()Ljava/awt/Dimension;"),
                call!(COMPONENT, "setSize", "(Ljava/awt/Dimension;)V"),
                Br(0),
                End,
                End,
            ]);
        }
        (SLIDER, "getSnapToValue") => {
            get!("snapToValueDisabled", "Z");
            c.push(I32Eqz);
        }
        (SLIDER, "setSnapToValue") => {
            c.extend([
                LocalGet(0),
                lit!("snapToValue"),
                LocalGet(0),
                call!(SLIDER, "getSnapToValue", "()Z"),
                LocalGet(1),
                LocalGet(0),
                cast(class),
                LocalGet(1),
                I32Eqz,
                store(class, slot(l, class, m, n, "snapToValueDisabled", "Z")?),
                call!(SLIDER, "firePropertyChange", "(Ljava/lang/String;ZZ)V"),
            ]);
        }
        (SLIDER, "setMajorTickSpacing" | "setPaintLabels") => {
            let major = k == "setMajorTickSpacing";
            let (prop, ty, sig) = if major {
                ("majorTickSpacing", "I", "(Ljava/lang/String;II)V")
            } else {
                ("paintLabels", "Z", "(Ljava/lang/String;ZZ)V")
            };
            locals.push(ValType::I32);
            get!(prop, ty);
            c.push(LocalSet(2));
            put!(prop, ty, LocalGet(1));
            get!("labelTable", DICT_REF);
            c.extend([
                RefIsNull,
                If(E),
                LocalGet(0),
                call!(SLIDER, "getMajorTickSpacing", "()I"),
                I32Const(0),
                I32GtS,
            ]);
            if major {
                c.extend([LocalGet(0), call!(SLIDER, "getPaintLabels", "()Z"), I32And]);
            }
            c.extend([
                If(E),
                LocalGet(0),
                LocalGet(0),
                LocalGet(0),
                call!(SLIDER, "getMajorTickSpacing", "()I"),
                call!(SLIDER, "createStandardLabels", "(I)Ljava/util/Hashtable;"),
                call!(SLIDER, "setLabelTable", SET_DICT),
                End,
                End,
                LocalGet(0),
                lit!(prop),
                LocalGet(2),
                LocalGet(1),
                call!(SLIDER, "firePropertyChange", sig),
                LocalGet(1),
                LocalGet(2),
                I32Ne,
                If(E),
            ]);
            if major {
                c.extend([
                    LocalGet(0),
                    call!(SLIDER, "getPaintTicks", "()Z"),
                    I32Eqz,
                    If(E),
                    Return,
                    End,
                ]);
            } else {
                c.extend([LocalGet(0), call!(SLIDER, "revalidate", "()V")]);
            }
            c.extend([LocalGet(0), call!(SLIDER, "repaint", "()V"), End]);
        }
        (SLIDER, "imageUpdate") => {
            use unjw_swing::api::icon::IMAGE_ICON;
            locals.extend([PAYLOAD; 3]);
            c.extend([LocalGet(0), call!(SLIDER, "isShowing", "()Z"), If(E)]);
            get!("labelTable", DICT_REF);
            c.extend([call!(DICT, "elements", KEYS), LocalSet(7)]);
            entry!(7);
            c.extend([
                LocalTee(8),
                RefTestNonNull(HeapType::Concrete(l.classes.load(LABEL)?)),
                If(E),
            ]);
            for getter in ["getIcon", "getDisabledIcon"] {
                c.extend([
                    LocalGet(8),
                    call!(LABEL, getter, "()Ljavax/swing/Icon;"),
                    LocalTee(9),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(IMAGE_ICON)?)),
                    If(E),
                    LocalGet(9),
                    call!(IMAGE_ICON, "getImage", "()Ljava/awt/Image;"),
                    LocalGet(1),
                    RefEq,
                    If(E),
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    LocalGet(3),
                    LocalGet(4),
                    LocalGet(5),
                    LocalGet(6),
                    direct!(COMPONENT, k, d),
                    Return,
                    End,
                    End,
                ]);
            }
            c.extend([End, Br(0), End, End, End, I32Const(0)]);
        }
        _ => bail!("unknown slider label operation {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
