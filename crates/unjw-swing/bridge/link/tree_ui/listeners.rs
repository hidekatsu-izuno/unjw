//! Focus changes refresh the lead path. For large models, postpone size
//! invalidation during a scroll until the active scrollbar is released.
use super::*;
use unjw_swing::api::{
    range_controls::SCROLL,
    scroll::{GET_BAR, PANE},
    timer::{TIMER, TIMER_TYPE},
    tree_selection::GET_PATH,
    tree_ui::{listeners::*, mouse as spec},
};
const B: &str = ui::BASIC;
const E: BlockType = BlockType::Empty;
const PARENT: &str = "()Ljava/awt/Container;";
const BASE: &str = "java/awt/event/ComponentAdapter";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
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
    macro_rules! tree {
        ($id:expr) => {{
            get!("this$0", spec::OWNER);
            c.push(LocalSet($id));
            field(
                l.classes.load(B)?,
                read_slot(l, class, m, B, "tree", TREE_TYPE)?,
                $id,
                &mut c,
            );
        }};
    }
    macro_rules! alloc {($ty:expr,$d:expr,$id:expr $(,$arg:expr)*)=>{{
    let ty=l.allocate(class,$ty)?;
    let init=l.construct(class,&method($ty,"<init>",$d),ty,ty)?.context("tree handler")?;
    c.extend([l.new_object(ty),LocalTee($id),$($arg,)*Call(init)]);
 }};}
    match k {
        "<init>" => {
            if n == MOVE {
                let base = l.classes.load(BASE)?;
                let init = l
                    .construct(class, &method(BASE, k, "()V"), base, class)?
                    .context("component adapter")?;
                c.extend([LocalGet(0), Call(init)]);
            }
            put!("this$0", spec::OWNER, LocalGet(1));
        }
        "createFocusListener" | "createComponentListener" => {
            locals.push(PAYLOAD);
            let ty = if k == "createFocusListener" {
                FOCUS
            } else {
                MOVE
            };
            alloc!(ty, spec::CTOR, 1, LocalGet(0));
            c.push(LocalGet(1));
        }
        "updateSize" => {
            put!("validCachedPreferredSize", "Z", I32Const(0));
            get!("tree", TREE_TYPE);
            c.push(call!(TREE, "treeDidChange", "()V"));
        }
        "installTreeHandlers" | "uninstallTreeHandlers" => {
            let add = k == "installTreeHandlers";
            c.extend([
                LocalGet(0),
                Call(
                    l.special_call(
                        class,
                        &method(
                            B,
                            if add {
                                "installObservers"
                            } else {
                                "uninstallObservers"
                            },
                            "()V",
                        ),
                        false,
                    )?
                    .0,
                ),
            ]);
            locals.push(PAYLOAD);
            for (field_name, suffix, d, create) in [
                ("focusListener", "FocusListener", FOCUS_TYPE, CREATE_FOCUS),
                (
                    "componentListener",
                    "ComponentListener",
                    MOVE_TYPE,
                    CREATE_MOVE,
                ),
            ] {
                if add {
                    if d == MOVE_TYPE {
                        c.extend([LocalGet(0), call!(B, "isLargeModel", "()Z"), If(E)]);
                    }
                    c.extend([
                        LocalGet(0),
                        call!(B, &format!("create{suffix}"), create),
                        LocalSet(1),
                    ]);
                    put!(field_name, d, LocalGet(1));
                } else {
                    get!(field_name, d);
                    c.push(LocalSet(1));
                    put!(field_name, d, RefNull(NULL_REF));
                }
                c.extend([LocalGet(1), RefIsNull, I32Eqz, If(E)]);
                get!("tree", TREE_TYPE);
                let prefix = if add { "add" } else { "remove" };
                c.extend([
                    LocalGet(1),
                    call!(AWT, &format!("{prefix}{suffix}"), &format!("({d})V")),
                    End,
                ]);
                if add && d == MOVE_TYPE {
                    c.push(End);
                }
            }
        }
        "focusLost" => c.extend([
            LocalGet(0),
            LocalGet(1),
            call!(FOCUS, "focusGained", FOCUS_EVENT),
        ]),
        "focusGained" => {
            locals.extend([PAYLOAD; 3]);
            tree!(2);
            c.extend([LocalTee(3), RefIsNull, If(E), Return, End]);
            let rect = l.classes.load(RECT)?;
            for _ in 0..2 {
                c.extend([
                    LocalGet(2),
                    LocalGet(3),
                    LocalGet(3),
                    call!(TREE, "getLeadSelectionPath", GET_PATH),
                    call!(
                        B,
                        "getPathBounds",
                        "(Ljavax/swing/JTree;Ljavax/swing/tree/TreePath;)Ljava/awt/Rectangle;"
                    ),
                    LocalTee(4),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    Call(
                        l.string_literal(
                            &"Tree.repaintWholeRow".encode_utf16().collect::<Vec<_>>(),
                        )
                        .1,
                    ),
                    Call(l.call(
                        class,
                        &method(look::MANAGER, "getBoolean", "(Ljava/lang/Object;)Z"),
                        false,
                    )?),
                    If(E),
                    LocalGet(4),
                    cast(rect),
                    I32Const(0),
                    store(rect, slot(l, class, m, RECT, "x", "I")?),
                    LocalGet(4),
                    cast(rect),
                    LocalGet(3),
                    call!(AWT, "getWidth", "()I"),
                    store(rect, slot(l, class, m, RECT, "width", "I")?),
                    End,
                    LocalGet(3),
                    LocalGet(4),
                    call!(COMPONENT, "repaint", "(Ljava/awt/Rectangle;)V"),
                    End,
                ]);
            }
        }
        "getScrollPane" => {
            locals.push(PAYLOAD);
            tree!(1);
            c.extend([
                LocalSet(1),
                Block(E),
                Loop(E),
                LocalGet(1),
                call!(AWT, "getParent", PARENT),
                LocalTee(1),
                RefIsNull,
                BrIf(1),
                LocalGet(1),
            ]);
            let pane = l.classes.load(PANE)?;
            l.type_test(pane, &mut c);
            c.extend([I32Eqz, BrIf(0), End, End, LocalGet(1)]);
        }
        "componentMoved" => {
            locals.extend([PAYLOAD; 2]);
            get!("timer", TIMER_TYPE);
            c.extend([
                RefIsNull,
                I32Eqz,
                If(E),
                Return,
                End,
                LocalGet(0),
                call!(MOVE, "getScrollPane", GET_PANE),
                LocalTee(2),
                RefIsNull,
                I32Eqz,
                If(E),
            ]);
            for getter in ["getVerticalScrollBar", "getHorizontalScrollBar"] {
                c.extend([LocalGet(2), call!(PANE, getter, GET_BAR), LocalSet(3)]);
                put!("scrollBar", BAR_TYPE, LocalGet(3));
                c.extend([
                    LocalGet(3),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(3),
                    call!(SCROLL, "getValueIsAdjusting", "()Z"),
                    If(E),
                    LocalGet(0),
                    call!(MOVE, "startTimer", "()V"),
                    Return,
                    End,
                    End,
                ]);
            }
            c.push(End);
            get!("this$0", spec::OWNER);
            c.push(call!(B, "updateSize", "()V"));
        }
        "startTimer" => {
            locals.push(PAYLOAD);
            get!("timer", TIMER_TYPE);
            c.extend([LocalTee(1), RefIsNull, If(E)]);
            alloc!(
                TIMER,
                "(ILjava/awt/event/ActionListener;)V",
                1,
                I32Const(200),
                LocalGet(0)
            );
            put!("timer", TIMER_TYPE, LocalGet(1));
            c.extend([
                LocalGet(1),
                I32Const(1),
                call!(TIMER, "setRepeats", "(Z)V"),
                End,
                LocalGet(1),
                call!(TIMER, "start", "()V"),
            ]);
        }
        "stopTimer" => {
            locals.push(PAYLOAD);
            get!("timer", TIMER_TYPE);
            c.extend([
                LocalTee(1),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(1),
                call!(TIMER, "stop", "()V"),
            ]);
            put!("timer", TIMER_TYPE, RefNull(NULL_REF));
            c.push(End);
            put!("scrollBar", BAR_TYPE, RefNull(NULL_REF));
        }
        "actionPerformed" => {
            locals.push(PAYLOAD);
            get!("scrollBar", BAR_TYPE);
            c.extend([
                LocalTee(2),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(2),
                call!(SCROLL, "getValueIsAdjusting", "()Z"),
                If(E),
                Return,
                End,
                End,
                LocalGet(0),
                Call(
                    l.special_call(class, &method(MOVE, "stopTimer", "()V"), false)?
                        .0,
                ),
            ]);
            get!("this$0", spec::OWNER);
            c.push(call!(B, "updateSize", "()V"));
        }
        _ => bail!("unsupported tree handler {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
