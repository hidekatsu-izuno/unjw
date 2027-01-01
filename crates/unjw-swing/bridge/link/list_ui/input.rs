use super::*;
use unjw_swing::{
    api::{
        UTILITIES,
        action::{ACTION, STROKE},
        jlist::{
            BASIC, LTYPE, READ_SEL, SEL,
            input::{INIT, *},
        },
        laf,
        maps::{ACTION_MAP, INPUT, UI_METHODS},
        selection::SELECTION,
        transfer,
    },
    choice::input::{self as policy, Op},
};
pub(in super::super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let k = m.name.as_str();
    if k != "applyInput" {
        nonnull(0, l, &mut c);
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($t, $k, $d), matches!($t, MODEL_API | SEL))?
                    .0,
            )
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
    macro_rules! list {
        () => {
            field(
                class,
                read_slot(l, class, m, BASIC, "list", LTYPE)?,
                0,
                &mut c,
            )
        };
    }
    macro_rules! init{($t:expr,$d:expr,$id:expr $(,$arg:expr)*)=>{{
let ty=l.allocate(class,$t)?;let ctor=l.construct(class,&method($t,"<init>",$d),ty,ty)?.context("list input")?;
c.extend([l.new_object(ty),LocalTee($id),$($arg,)*Call(ctor)]);
}}}
    macro_rules! utility {
        ($i:expr) => {
            stat!(UTILITIES, UI_METHODS[$i].0, UI_METHODS[$i].1)
        };
    }
    macro_rules! op {
        ($a:ident) => {
            c.extend([LocalGet(2), I32Const(Op::$a as i32), I32Eq, If(EMPTY)])
        };
    }
    macro_rules! dispatch {
        () => {
            c.extend([
                RefFunc(l.call(class, &method(BASIC, "applyInput", APPLY), false)?),
                Call(l.import(Import::SwingListInput)),
            ])
        };
    }
    macro_rules! stroke {
        ($s:expr,$name:expr) => {
            c.extend([
                LocalGet(2),
                lit!($s),
                stat!(
                    STROKE,
                    "getKeyStroke",
                    "(Ljava/lang/String;)Ljavax/swing/KeyStroke;"
                ),
                lit!($name),
                call!(INPUT, "put", "(Ljavax/swing/KeyStroke;Ljava/lang/Object;)V"),
            ])
        };
    }
    match k {
        "getInputMap" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(1),
                If(EMPTY),
                RefNull(NULL_REF),
                Return,
                End,
                lit!("List.focusInputMap"),
                stat!(
                    laf::MANAGER,
                    "get",
                    "(Ljava/lang/Object;)Ljava/lang/Object;"
                ),
                LocalTee(2),
                RefIsNull,
                If(EMPTY),
            ]);
            init!("javax/swing/plaf/InputMapUIResource", "()V", 2);
            for binding in policy::bindings(false) {
                for s in binding.keys {
                    stroke!(s, binding.name);
                }
            }
            for (name, keys) in [
                ("copy", ["ctrl C", "COPY", "ctrl INSERT"]),
                ("paste", ["ctrl V", "PASTE", "shift INSERT"]),
                ("cut", ["ctrl X", "CUT", "shift DELETE"]),
            ] {
                for s in keys {
                    stroke!(s, name);
                }
            }
            c.push(End);
            list!();
            c.extend([
                call!(
                    AWT,
                    "getComponentOrientation",
                    "()Ljava/awt/ComponentOrientation;"
                ),
                call!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
                I32Eqz,
                If(EMPTY),
                LocalGet(2),
                LocalSet(3),
                lit!("List.focusInputMap.RightToLeft"),
                stat!(
                    laf::MANAGER,
                    "get",
                    "(Ljava/lang/Object;)Ljava/lang/Object;"
                ),
                LocalTee(2),
                RefIsNull,
                If(EMPTY),
            ]);
            init!("javax/swing/plaf/InputMapUIResource", "()V", 2);
            for b in policy::bindings(true) {
                if matches!(
                    b.command,
                    policy::Command::Move(policy::Target::Column(_), _)
                ) {
                    for s in b.keys {
                        stroke!(s, b.name);
                    }
                }
            }
            c.extend([
                End,
                LocalGet(2),
                LocalGet(3),
                call!(INPUT, "setParent", "(Ljavax/swing/InputMap;)V"),
                End,
                LocalGet(2),
            ]);
        }
        "installKeyboardActions" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            init!("javax/swing/plaf/ActionMapUIResource", "()V", 1);
            for (i, b) in policy::bindings(false).into_iter().enumerate() {
                init!(ACTIONS, INIT, 2, lit!(b.name), I32Const(i as i32));
                c.extend([
                    LocalGet(1),
                    lit!(b.name),
                    LocalGet(2),
                    call!(
                        ACTION_MAP,
                        "put",
                        "(Ljava/lang/Object;Ljavax/swing/Action;)V"
                    ),
                ]);
            }
            for (getter, name, _) in transfer::COMMANDS {
                c.extend([
                    LocalGet(1),
                    lit!(name),
                    stat!(transfer::HANDLER, getter, transfer::GET_ACTION),
                    call!(
                        ACTION_MAP,
                        "put",
                        "(Ljava/lang/Object;Ljavax/swing/Action;)V"
                    ),
                ]);
            }
            list!();
            c.extend([
                I32Const(0),
                LocalGet(0),
                I32Const(0),
                call!(BASIC, "getInputMap", INPUT_MAP),
                utility!(2),
            ]);
            list!();
            c.extend([LocalGet(1), utility!(3)]);
        }
        "uninstallKeyboardActions" => {
            list!();
            c.extend([RefNull(NULL_REF), utility!(3)]);
            list!();
            c.extend([I32Const(0), RefNull(NULL_REF), utility!(2)]);
        }
        "<init>" => {
            let ty = l.classes.load(ACTION)?;
            let ctor = l
                .construct(
                    class,
                    &method(ACTION, "<init>", "(Ljava/lang/String;)V"),
                    ty,
                    class,
                )?
                .context("list action")?;
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(ctor),
                LocalGet(0),
                cast(class),
                LocalGet(2),
                store(class, slot(l, class, m, ACTIONS, "command", "I")?),
            ]);
        }
        "accept" => {
            field(
                class,
                read_slot(l, class, m, ACTIONS, "command", "I")?,
                0,
                &mut c,
            );
            c.extend([
                I32Const(3),
                I32RemS,
                I32Const(2),
                I32Ne,
                If(EMPTY),
                I32Const(1),
                Return,
                End,
            ]);
            field(
                class,
                read_slot(l, class, m, ACTIONS, "command", "I")?,
                0,
                &mut c,
            );
            c.extend([
                I32Const(24),
                I32GeS,
                If(EMPTY),
                I32Const(1),
                Return,
                End,
                LocalGet(1),
                RefIsNull,
                If(EMPTY),
                I32Const(0),
                Return,
                End,
                LocalGet(1),
                call!(WIDGET, "getSelectionModel", READ_SEL),
                RefTestNonNull(HeapType::Concrete(l.classes.load(SELECTION)?)),
            ]);
        }
        "actionPerformed" => {
            c.extend([
                LocalGet(1),
                call!(
                    "java/awt/event/ActionEvent",
                    "getSource",
                    "()Ljava/lang/Object;"
                ),
                LocalGet(1),
            ]);
            field(
                class,
                read_slot(l, class, m, ACTIONS, "command", "I")?,
                0,
                &mut c,
            );
            dispatch!();
        }
        "selectNextIndex" | "selectPreviousIndex" => {
            list!();
            c.extend([
                RefNull(NULL_REF),
                I32Const(if k == "selectNextIndex" {
                    policy::SELECT_NEXT
                } else {
                    policy::SELECT_PREV
                }),
            ]);
            dispatch!();
        }
        "applyInput" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(2),
                I32Const(Op::MouseOK as i32),
                I32GeS,
                LocalGet(2),
                I32Const(Op::Search as i32),
                I32LeS,
                I32And,
                If(EMPTY),
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                LocalGet(4),
                stat!(BASIC, "eventState", EVENT_STATE),
                Return,
                End,
            ]);
            op!(Columns);
            let ui = l.classes.load(BASIC)?;
            c.extend([
                LocalGet(0),
                call!(WIDGET, "getUI", jl::READ_UI),
                LocalTee(7),
                RefTestNonNull(HeapType::Concrete(ui)),
                If(EMPTY),
            ]);
            field(
                ui,
                read_slot(l, class, m, BASIC, "columnCount", "I")?,
                7,
                &mut c,
            );
            c.extend([Return, End, I32Const(0), Return, End]);
            op!(Size);
            c.extend([
                LocalGet(0),
                call!(WIDGET, "getModel", READ_MODEL),
                call!(MODEL_API, "getSize", "()I"),
                Return,
                End,
            ]);
            for (op, key) in [
                (Op::Lead, "getLeadSelectionIndex"),
                (Op::Anchor, "getAnchorSelectionIndex"),
                (Op::Mode, "getSelectionMode"),
                (Op::Layout, "getLayoutOrientation"),
                (Op::Minimum, "getMinSelectionIndex"),
                (Op::VisibleRows, "getVisibleRowCount"),
            ] {
                c.extend([
                    LocalGet(2),
                    I32Const(op as i32),
                    I32Eq,
                    If(EMPTY),
                    LocalGet(0),
                    call!(WIDGET, key, "()I"),
                    Return,
                    End,
                ]);
            }
            op!(Selected);
            c.extend([
                LocalGet(0),
                LocalGet(3),
                call!(WIDGET, "isSelectedIndex", "(I)Z"),
                Return,
                End,
            ]);
            op!(Set);
            c.extend([
                LocalGet(0),
                LocalGet(3),
                call!(WIDGET, "setSelectedIndex", "(I)V"),
                End,
            ]);
            op!(Clear);
            c.extend([LocalGet(0), call!(WIDGET, "clearSelection", "()V"), End]);
            op!(Adjust);
            c.extend([
                LocalGet(0),
                LocalGet(3),
                call!(WIDGET, "setValueIsAdjusting", "(Z)V"),
                End,
            ]);
            op!(ScrollRect);
            init!(
                RECT,
                "(IIII)V",
                7,
                LocalGet(3),
                LocalGet(4),
                LocalGet(5),
                LocalGet(6)
            );
            c.extend([
                LocalGet(0),
                LocalGet(7),
                call!(COMPONENT, "scrollRectToVisible", "(Ljava/awt/Rectangle;)V"),
                End,
            ]);
            op!(Scroll);
            c.extend([
                LocalGet(0),
                LocalGet(3),
                call!(WIDGET, "ensureIndexIsVisible", "(I)V"),
                End,
            ]);
            for (op, key) in [
                (Op::Interval, "setSelectionInterval"),
                (Op::Add, "addSelectionInterval"),
                (Op::Remove, "removeSelectionInterval"),
            ] {
                c.extend([
                    LocalGet(2),
                    I32Const(op as i32),
                    I32Eq,
                    If(EMPTY),
                    LocalGet(0),
                    LocalGet(3),
                    LocalGet(4),
                    call!(WIDGET, key, "(II)V"),
                    End,
                ]);
            }
            for (op, key, ty) in [
                (Op::SetAnchor, "setAnchorSelectionIndex", SEL),
                (Op::SetLead, "setLeadSelectionIndex", SEL),
                (Op::MoveLead, "moveLeadSelectionIndex", SELECTION),
            ] {
                c.extend([
                    LocalGet(2),
                    I32Const(op as i32),
                    I32Eq,
                    If(EMPTY),
                    LocalGet(0),
                    call!(WIDGET, "getSelectionModel", READ_SEL),
                    LocalGet(3),
                    call!(ty, key, "(I)V"),
                    End,
                ]);
            }
            for (op, key, visible) in [
                (Op::CellX, "x", false),
                (Op::CellY, "y", false),
                (Op::CellWidth, "width", false),
                (Op::CellHeight, "height", false),
                (Op::VisibleX, "x", true),
                (Op::VisibleY, "y", true),
                (Op::VisibleWidth, "width", true),
                (Op::VisibleHeight, "height", true),
            ] {
                c.extend([
                    LocalGet(2),
                    I32Const(op as i32),
                    I32Eq,
                    If(EMPTY),
                    LocalGet(0),
                ]);
                if visible {
                    c.push(call!(COMPONENT, "getVisibleRect", "()Ljava/awt/Rectangle;"));
                } else {
                    c.extend([
                        LocalGet(3),
                        LocalGet(3),
                        call!(WIDGET, "getCellBounds", "(II)Ljava/awt/Rectangle;"),
                    ]);
                }
                c.extend([LocalTee(7), RefIsNull, If(EMPTY), I32Const(0), Return, End]);
                field(
                    l.classes.load(RECT)?,
                    read_slot(l, class, m, RECT, key, "I")?,
                    7,
                    &mut c,
                );
                c.extend([Return, End]);
            }
            op!(Location);
            init!(POINT, "(II)V", 7, LocalGet(3), LocalGet(4));
            c.extend([
                LocalGet(0),
                LocalGet(7),
                call!(WIDGET, "locationToIndex", "(Ljava/awt/Point;)I"),
                Return,
                End,
            ]);
            op!(RightToLeft);
            c.extend([
                LocalGet(0),
                call!(
                    AWT,
                    "getComponentOrientation",
                    "()Ljava/awt/ComponentOrientation;"
                ),
                call!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
                I32Eqz,
                Return,
                End,
            ]);
            c.push(I32Const(0));
        }
        _ => bail!("unknown list input method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
