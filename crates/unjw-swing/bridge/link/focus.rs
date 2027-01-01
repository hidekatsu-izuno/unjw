//! Bind AWT components through their public traversal methods, including
//! overridden application comparators, accept tests and policy providers.
use super::*;
use unjw_swing::api::{combo, component::COMPONENT as JC, focus::*, maps};
mod manager;
mod order;
const E: BlockType = BlockType::Empty;
const I: ValType = ValType::I32;
const COMP: &str = "java/awt/Component";
const CONT: &str = "java/awt/Container";
const PARENT: &str = "()Ljava/awt/Container;";
const CMP: &str = "java/util/Comparator";
const ORIENTATION: &str = "java/awt/ComponentOrientation";
const GET_ORIENTATION: &str = "()Ljava/awt/ComponentOrientation;";
fn constructor<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    target: &str,
    d: &str,
    own: bool,
) -> Result<W<'static>> {
    let id = l.classes.load(target)?;
    Ok(Call(
        l.construct(
            class,
            &method(target, "<init>", d),
            id,
            if own { id } else { class },
        )?
        .context("focus constructor")?,
    ))
}
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    if n != MANAGER || k == "<init>" {
        nonnull(0, l, &mut c);
    }
    macro_rules! vf {
        ($o:expr,$k:expr,$d:expr) => {
            l.virtual_call(
                class,
                &method($o, $k, $d),
                matches!($o, CMP | BUTTON_API | "java/util/Enumeration"),
            )?
            .0
        };
    }
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(vf!($o, $k, $d))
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
    macro_rules! require {
        ($msg:expr) => {{
            c.push(If(E));
            let id = l.string_literal(&$msg.encode_utf16().collect::<Vec<_>>()).1;
            exceptions::throw_new_with_message(
                l.exception(Builtin::IllegalArgumentException),
                Call(id),
                &mut c,
            );
            c.push(End);
        }};
    }
    macro_rules! instance {
        ($i:expr,$ty:expr) => {
            c.extend([
                LocalGet($i),
                RefTestNonNull(HeapType::Concrete(l.classes.load($ty)?)),
            ])
        };
    }
    match (n, k) {
        (MANAGER | DEFAULT_MANAGER | DELEGATE | GLUE | TAB, _) => {
            return manager::bind(l, class, m, c);
        }
        (COMPARATOR, _) => return order::bind(l, class, m, c),
        (INTERNAL | FITNESS | DEFAULT_FITNESS, "<init>") => {
            // The corresponding no-argument AWT constructors have empty bodies.
        }
        (INTERNAL, "getInitialComponent") => c.extend([
            LocalGet(0),
            LocalGet(1),
            call!(POLICY, "getDefaultComponent", EDGE),
        ]),
        (FITNESS | DEFAULT_FITNESS, "accept") => c.extend([
            LocalGet(0),
            LocalGet(1),
            Call(
                l.special_call(
                    class,
                    &method(if n == FITNESS { ORDER } else { STANDARD }, k, d),
                    false,
                )?
                .0,
            ),
        ]),
        (SORTING, "<init>") => {
            c.extend([LocalGet(0), constructor(l, class, INTERNAL, "()V", false)?]);
            put!("implicit", "Z", I32Const(1));
            if d == SET_CMP {
                put!("comparator", CMP_TYPE, LocalGet(1));
            }
        }
        (LAYOUT, "<init>") => {
            if d == "()V" {
                locals.push(PAYLOAD);
                let cmp = l.allocate(class, COMPARATOR)?;
                c.extend([
                    l.new_object(cmp),
                    LocalTee(1),
                    constructor(l, class, COMPARATOR, "()V", true)?,
                ]);
            }
            c.extend([
                LocalGet(0),
                LocalGet(1),
                constructor(l, class, SORTING, SET_CMP, false)?,
            ]);
        }
        (SORTING, "getImplicitDownCycleTraversal") => get!("implicit", "Z"),
        (SORTING, "setImplicitDownCycleTraversal") => put!("implicit", "Z", LocalGet(1)),
        (SORTING, "getComparator") => get!("comparator", CMP_TYPE),
        (SORTING, "setComparator") => put!("comparator", CMP_TYPE, LocalGet(1)),
        (SORTING, "getDefaultComponent") => c.extend([
            LocalGet(0),
            LocalGet(1),
            call!(SORTING, "getFirstComponent", EDGE),
        ]),
        (SORTING | LAYOUT, "accept") => {
            locals.push(PAYLOAD);
            if n == LAYOUT {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    Call(l.special_call(class, &method(SORTING, k, d), false)?.0),
                    I32Eqz,
                    If(E),
                    I32Const(0),
                    Return,
                    End,
                ]);
                instance!(1, "javax/swing/JTable");
                c.extend([If(E), I32Const(1), Return, End]);
                let combo_box = "javax/swing/JComboBox";
                instance!(1, combo_box);
                c.extend([
                    If(E),
                    LocalGet(1),
                    call!(combo_box, "getUI", combo::UI_GET),
                    LocalGet(1),
                    call!(
                        combo::UI,
                        "isFocusTraversable",
                        "(Ljavax/swing/JComboBox;)Z"
                    ),
                    Return,
                    End,
                ]);
                // Only the first eligible toggle in a group is a tab stop.
                locals.extend([PAYLOAD, I]);
                const TOGGLE_BUTTON: &str = "javax/swing/JToggleButton";
                const ENUM: &str = "java/util/Enumeration";
                c.push(Block(E));
                instance!(1, TOGGLE_BUTTON);
                c.extend([
                    I32Eqz,
                    BrIf(0),
                    LocalGet(1),
                    call!(
                        ABSTRACT_BUTTON,
                        "getModel",
                        unjw_swing::api::component::GET_MODEL
                    ),
                    LocalTee(2),
                    RefIsNull,
                    BrIf(0),
                    LocalGet(2),
                    call!(BUTTON_API, "getGroup", "()Ljavax/swing/ButtonGroup;"),
                    LocalTee(2),
                    RefIsNull,
                    BrIf(0),
                    LocalGet(2),
                    call!(GROUP, "getElements", "()Ljava/util/Enumeration;"),
                    LocalSet(2),
                    Loop(E),
                    LocalGet(2),
                    call!(ENUM, "hasMoreElements", "()Z"),
                    I32Eqz,
                    BrIf(1),
                    LocalGet(2),
                    call!(ENUM, "nextElement", "()Ljava/lang/Object;"),
                    LocalSet(3),
                ]);
                instance!(3, TOGGLE_BUTTON);
                c.extend([I32Eqz, BrIf(0)]);
                for key in ["isVisible", "isDisplayable", "isEnabled", "isFocusable"] {
                    c.extend([LocalGet(3), call!(COMP, key, "()Z"), I32Eqz, BrIf(0)]);
                }
                c.extend([
                    LocalGet(3),
                    LocalGet(1),
                    RefEq,
                    If(E),
                    LocalGet(4),
                    I32Eqz,
                    Return,
                    End,
                    I32Const(1),
                    LocalSet(4),
                    Br(0),
                    End,
                    End,
                ]);
                instance!(1, JC);
                c.extend([
                    If(E),
                    LocalGet(1),
                    I32Const(0),
                    I32Const(0),
                    call!(JC, "getInputMap", maps::GET_INPUT),
                    LocalSet(2),
                    Block(E),
                    Loop(E),
                    LocalGet(2),
                    RefIsNull,
                    BrIf(1),
                    LocalGet(2),
                    call!(maps::INPUT, "size", "()I"),
                    If(E),
                    I32Const(1),
                    Return,
                    End,
                    LocalGet(2),
                    call!(maps::INPUT, "getParent", "()Ljavax/swing/InputMap;"),
                    LocalSet(2),
                    Br(0),
                    End,
                    End,
                    End,
                ]);
            }
            let ty = if n == SORTING {
                FITNESS
            } else {
                DEFAULT_FITNESS
            };
            let id = l.allocate(class, ty)?;
            c.extend([
                l.new_object(id),
                LocalTee(2),
                constructor(l, class, ty, "()V", true)?,
                LocalGet(2),
                LocalGet(1),
                call!(ty, k, d),
            ]);
        }
        (SORTING, "focusState") => {
            c.extend([
                LocalGet(2),
                I32Const(cycle::ACCEPT),
                I32Eq,
                If(E),
                LocalGet(0),
                LocalGet(1),
                call!(SORTING, "accept", ACCEPT),
                Return,
                End,
                LocalGet(2),
                I32Const(cycle::SHOWING),
                I32Eq,
                If(E),
                LocalGet(1),
                call!(COMP, "isShowing", "()Z"),
                Return,
                End,
            ]);
            instance!(1, CONT);
            c.extend([
                I32Eqz,
                If(E),
                I32Const(cycle::BOUNDARY),
                Return,
                End,
                LocalGet(2),
                I32Const(cycle::COUNT),
                I32Eq,
                If(E),
            ]);
            for key in ["isVisible", "isDisplayable"] {
                c.extend([
                    LocalGet(1),
                    call!(COMP, key, "()Z"),
                    I32Eqz,
                    If(E),
                    I32Const(-1),
                    Return,
                    End,
                ]);
            }
            c.extend([
                LocalGet(1),
                call!(CONT, "getComponentCount", "()I"),
                Return,
                End,
            ]);
            for (key, value) in [
                ("isFocusCycleRoot", cycle::ROOT),
                ("isFocusTraversalPolicyProvider", cycle::PROVIDER),
            ] {
                c.extend([
                    LocalGet(1),
                    call!(CONT, key, "()Z"),
                    If(E),
                    I32Const(value),
                    Return,
                    End,
                ]);
            }
            instance!(1, JC);
            c.extend([
                If(E),
                LocalGet(1),
                call!(JC, "isManagingFocus", "()Z"),
                If(E),
                I32Const(cycle::BOUNDARY),
                Return,
                End,
                End,
                I32Const(0),
            ]);
        }
        (SORTING, "focusChild") => {
            c.extend([
                LocalGet(2),
                I32Const(cycle::PARENT),
                I32Eq,
                If(E),
                LocalGet(1),
                call!(COMP, "getParent", PARENT),
                Return,
                End,
            ]);
            for (idx, key) in [
                (cycle::DEFAULT_ITEM, "getDefaultComponent"),
                (cycle::LAST, "getLastComponent"),
            ] {
                c.extend([
                    LocalGet(2),
                    I32Const(idx),
                    I32Eq,
                    If(E),
                    LocalGet(1),
                    call!(CONT, "getFocusTraversalPolicy", READ_POLICY),
                    LocalGet(1),
                    call!(POLICY, key, EDGE),
                    Return,
                    End,
                ]);
            }
            c.extend([
                LocalGet(1),
                LocalGet(2),
                call!(CONT, "getComponent", "(I)Ljava/awt/Component;"),
            ]);
        }
        (SORTING, "focusAdvance") => {
            c.extend([LocalGet(2), RefIsNull, If(E)]);
            for (key, reverse) in [("getFirstComponent", 0), ("getLastComponent", 1)] {
                c.extend([
                    LocalGet(3),
                    I32Const(reverse),
                    I32Eq,
                    If(E),
                    LocalGet(0),
                    LocalGet(1),
                    call!(SORTING, key, EDGE),
                    Return,
                    End,
                ]);
            }
            c.push(End);
            c.extend([LocalGet(3), If(BlockType::Result(PAYLOAD))]);
            for key in ["getComponentBefore", "getComponentAfter"] {
                if key == "getComponentAfter" {
                    c.push(Else);
                }
                c.extend([
                    LocalGet(1),
                    call!(CONT, "getFocusTraversalPolicy", READ_POLICY),
                    LocalGet(1),
                    LocalGet(2),
                    call!(POLICY, key, STEP),
                ]);
            }
            c.push(End);
        }
        (SORTING, "focusCompare") => {
            locals.push(PAYLOAD);
            get!("comparator", CMP_TYPE);
            c.extend([
                LocalTee(3),
                RefIsNull,
                If(E),
                I32Const(0),
                Return,
                End,
                LocalGet(3),
                LocalGet(1),
                LocalGet(2),
                call!(CMP, "compare", COMPARE),
            ]);
        }
        (SORTING | LAYOUT, _) => {
            let step = d == STEP;
            c.extend([LocalGet(1), RefIsNull]);
            if step {
                c.extend([LocalGet(2), RefIsNull, I32Or]);
                require!("aContainer and aComponent cannot be null");
            } else {
                require!("aContainer cannot be null");
            }
            if n == LAYOUT {
                locals.push(PAYLOAD);
                let tmp = if step { 3 } else { 2 };
                c.extend([
                    LocalGet(0),
                    call!(SORTING, "getComparator", GET_CMP),
                    LocalSet(tmp),
                ]);
                instance!(tmp, COMPARATOR);
                c.extend([
                    If(E),
                    LocalGet(tmp),
                    LocalGet(1),
                    call!(COMP, "getComponentOrientation", GET_ORIENTATION),
                    call!(COMPARATOR, "setComponentOrientation", ORIENT),
                    End,
                    LocalGet(0),
                    LocalGet(1),
                ]);
                if step {
                    c.push(LocalGet(2));
                }
                c.push(Call(
                    l.special_call(class, &method(SORTING, k, d), false)?.0,
                ));
            } else {
                if step {
                    c.extend([
                        LocalGet(1),
                        call!(CONT, "isFocusTraversalPolicyProvider", "()Z"),
                        LocalGet(1),
                        call!(CONT, "isFocusCycleRoot", "()Z"),
                        I32Or,
                        I32Eqz,
                    ]);
                    require!(
                        "aContainer should be focus cycle root or focus traversal policy provider"
                    );
                    c.extend([
                        LocalGet(1),
                        call!(CONT, "isFocusCycleRoot", "()Z"),
                        If(E),
                        LocalGet(2),
                        LocalGet(1),
                        call!(COMP, "isFocusCycleRoot", "(Ljava/awt/Container;)Z"),
                        I32Eqz,
                    ]);
                    require!("aContainer is not a focus cycle root of aComponent");
                    c.push(End);
                }
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    if step { LocalGet(2) } else { RefNull(NULL_REF) },
                    I32Const(i32::from(matches!(
                        k,
                        "getComponentBefore" | "getLastComponent"
                    ))),
                    LocalGet(0),
                    call!(SORTING, "getImplicitDownCycleTraversal", "()Z"),
                    RefFunc(vf!(SORTING, "focusState", STATE)),
                    RefFunc(vf!(SORTING, "focusChild", CHILD)),
                    RefFunc(vf!(SORTING, "focusAdvance", ADVANCE)),
                    RefFunc(vf!(SORTING, "focusCompare", COMPARE_ITEMS)),
                    Call(l.import(Import::SwingFocusCycle)),
                ]);
            }
        }
        _ => bail!("unexpected focus traversal method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
