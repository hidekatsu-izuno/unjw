use super::*;
use unjw_swing::api::{
    action::{ACTION, STROKE},
    maps::{ACTION_MAP, INPUT, UI_METHODS},
};
const NAMES: [&str; 6] = [
    "negativeUnitIncrement",
    "positiveUnitIncrement",
    "negativeBlockIncrement",
    "positiveBlockIncrement",
    "minScroll",
    "maxScroll",
];
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    ops!(l, class, m, c, 0);
    let mut locals = vec![];
    match m.name.as_str() {
        "<init>" => {
            let parent = l.classes.load(ACTION)?;
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(
                    l.construct(
                        class,
                        &method(ACTION, "<init>", "(Ljava/lang/String;)V"),
                        parent,
                        class,
                    )?
                    .context("scroll action")?,
                ),
                LocalGet(0),
                cast(class),
                LocalGet(2),
                store(class, slot(l, class, m, u::ACTIONS, "operation", "I")?),
            ]);
        }
        "actionPerformed" => {
            locals.extend([PAYLOAD, I]);
            c.extend([
                LocalGet(1),
                call!("java/util/EventObject", "getSource", "()Ljava/lang/Object;"),
                LocalSet(2),
            ]);
            field(
                class,
                read_slot(l, class, m, u::ACTIONS, "operation", "I")?,
                0,
                &mut c,
            );
            c.extend([
                LocalSet(3),
                LocalGet(2),
                LocalGet(3),
                I32Const(4),
                I32GeS,
                If(INT),
                LocalGet(3),
                I32Const(4),
                I32Eq,
                If(INT),
                LocalGet(2),
                call!(BAR, "getMinimum", "()I"),
                Else,
                LocalGet(2),
                call!(BAR, "getMaximum", "()I"),
                End,
                Else,
                LocalGet(2),
                call!(BAR, "getValue", "()I"),
                LocalGet(3),
                I32Const(2),
                I32GeS,
                If(INT),
            ]);
            for op in ["getBlockIncrement", "getUnitIncrement"] {
                if op == "getUnitIncrement" {
                    c.push(Else);
                }
                c.extend([
                    LocalGet(2),
                    I32Const(1),
                    I32Const(-1),
                    LocalGet(3),
                    I32Const(1),
                    I32And,
                    Select,
                    call!(BAR, op, "(I)I"),
                ]);
            }
            c.extend([
                End,
                I32Const(1),
                I32Const(-1),
                LocalGet(3),
                I32Const(1),
                I32And,
                Select,
                I32Mul,
                I32Add,
                End,
                call!(BAR, "setValue", "(I)V"),
            ]);
        }
        "installKeyboardActions" => {
            locals.extend([PAYLOAD, PAYLOAD, I]);
            bar!();
            c.extend([
                call!(
                    AWT,
                    "getComponentOrientation",
                    "()Ljava/awt/ComponentOrientation;"
                ),
                call!(ORIENT, "isLeftToRight", "()Z"),
                LocalSet(3),
            ]);
            for (i, key) in ["ScrollBar.focusInputMap", "ScrollBar.ancestorInputMap"]
                .iter()
                .enumerate()
            {
                c.extend([
                    lit!(key),
                    stat!(MANAGER, "get", "(Ljava/lang/Object;)Ljava/lang/Object;"),
                    LocalTee(1),
                    RefIsNull,
                    If(E),
                ]);
                if i == 0 {
                    let t = "javax/swing/plaf/InputMapUIResource";
                    let id = l.allocate(class, t)?;
                    c.extend([l.new_object(id), LocalTee(1), ctor!(t, "()V", id)]);
                    for (stroke, op) in [
                        ("UP", 0),
                        ("KP_UP", 0),
                        ("DOWN", 1),
                        ("KP_DOWN", 1),
                        ("LEFT", 0),
                        ("KP_LEFT", 0),
                        ("RIGHT", 1),
                        ("KP_RIGHT", 1),
                        ("PAGE_UP", 2),
                        ("PAGE_DOWN", 3),
                        ("HOME", 4),
                        ("END", 5),
                    ] {
                        c.extend([
                            LocalGet(1),
                            lit!(stroke),
                            stat!(
                                STROKE,
                                "getKeyStroke",
                                "(Ljava/lang/String;)Ljavax/swing/KeyStroke;"
                            ),
                            lit!(NAMES[op]),
                        ]);
                        if stroke.ends_with("LEFT") || stroke.ends_with("RIGHT") {
                            c.extend([lit!(NAMES[1 - op]), LocalGet(3), TypedSelect(PAYLOAD)]);
                        }
                        c.push(call!(
                            INPUT,
                            "put",
                            "(Ljavax/swing/KeyStroke;Ljava/lang/Object;)V"
                        ));
                    }
                }
                c.push(End);
                bar!();
                c.extend([
                    I32Const(i as i32),
                    LocalGet(1),
                    stat!(UTILITIES, UI_METHODS[2].0, UI_METHODS[2].1),
                ]);
            }
            let t = "javax/swing/plaf/ActionMapUIResource";
            let id = l.allocate(class, t)?;
            c.extend([l.new_object(id), LocalTee(1), ctor!(t, "()V", id)]);
            let id = l.allocate(class, u::ACTIONS)?;
            for (i, key) in NAMES.iter().enumerate() {
                c.extend([
                    l.new_object(id),
                    LocalTee(2),
                    lit!(key),
                    I32Const(i as i32),
                    ctor!(u::ACTIONS, "(Ljava/lang/String;I)V", id),
                    LocalGet(1),
                    lit!(key),
                    LocalGet(2),
                    call!(
                        ACTION_MAP,
                        "put",
                        "(Ljava/lang/Object;Ljavax/swing/Action;)V"
                    ),
                ]);
            }
            bar!();
            c.extend([
                LocalGet(1),
                stat!(UTILITIES, UI_METHODS[3].0, UI_METHODS[3].1),
            ]);
        }
        _ => {
            for i in [0, 1] {
                bar!();
                c.extend([
                    I32Const(i),
                    RefNull(NULL_REF),
                    stat!(UTILITIES, UI_METHODS[2].0, UI_METHODS[2].1),
                ]);
            }
            bar!();
            c.extend([
                RefNull(NULL_REF),
                stat!(UTILITIES, UI_METHODS[3].0, UI_METHODS[3].1),
            ]);
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
