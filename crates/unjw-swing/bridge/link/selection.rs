//! A clone owns its interval state and a fresh listener registry.
//! Callbacks always see the committed state.
use super::*;
const EMPTY: BlockType = BlockType::Empty;
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let key = m.name.as_str();
    let next = l.signature(&m.descriptor)?.params.len() as u32 + 1;
    let mut locals = vec![];
    if m.class == SELECTION_EVENT {
        if key == "<init>" {
            let parent = l.classes.load("java/util/EventObject")?;
            let init = l
                .construct(
                    class,
                    &method("java/util/EventObject", "<init>", "(Ljava/lang/Object;)V"),
                    parent,
                    class,
                )?
                .context("event source")?;
            c.extend([LocalGet(0), LocalGet(1), Call(init)]);
        }
        for (i, (name, getter, ty)) in [
            ("firstIndex", "getFirstIndex", "I"),
            ("lastIndex", "getLastIndex", "I"),
            ("isAdjusting", "getValueIsAdjusting", "Z"),
        ]
        .into_iter()
        .enumerate()
        {
            let index = slot(l, class, m, SELECTION_EVENT, name, ty)?;
            if key == "<init>" {
                c.extend([
                    LocalGet(0),
                    cast(class),
                    LocalGet(i as u32 + 2),
                    store(class, index),
                ]);
            } else if key == getter {
                field(class, index, 0, &mut c);
            }
        }
    } else if key == "fireValueChanged" {
        if next == 2 {
            let state = slot(l, class, m, SELECTION, "selection", "[I")?;
            let array = l.classes.load("[I")?;
            locals.extend([PAYLOAD, ValType::I32, ValType::I32]);
            field(class, state, 0, &mut c);
            c.push(LocalSet(2));
            for (offset, dst) in [(5, 3), (6, 4)] {
                c.extend([
                    LocalGet(2),
                    cast(array),
                    I32Const(offset),
                    ArrayGet(array),
                    LocalSet(dst),
                    LocalGet(2),
                    cast(array),
                    I32Const(offset),
                    I32Const(-1),
                    ArraySet(array),
                ]);
            }
            let fire = l
                .virtual_call(class, &method(SELECTION, key, "(IIZ)V"), false)?
                .0;
            c.extend([
                LocalGet(4),
                I32Const(0),
                I32GeS,
                If(EMPTY),
                LocalGet(0),
                LocalGet(3),
                LocalGet(4),
                LocalGet(1),
                Call(fire),
                End,
            ]);
        } else if next == 3 {
            let adjusting = l
                .virtual_call(
                    class,
                    &method(SELECTION, "getValueIsAdjusting", "()Z"),
                    false,
                )?
                .0;
            let fire = l
                .virtual_call(class, &method(SELECTION, key, "(IIZ)V"), false)?
                .0;
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(0),
                Call(adjusting),
                Call(fire),
            ]);
        } else {
            let list = l
                .virtual_call(
                    class,
                    &method(
                        SELECTION,
                        "getListSelectionListeners",
                        "()[Ljavax/swing/event/ListSelectionListener;",
                    ),
                    false,
                )?
                .0;
            let array = model_events::snapshot_storage(l, SELECTION_ARRAY)?;
            let event = l.allocate(class, SELECTION_EVENT)?;
            let init = l
                .construct(
                    class,
                    &method(SELECTION_EVENT, "<init>", "(Ljava/lang/Object;IIZ)V"),
                    event,
                    event,
                )?
                .context("selection event")?;
            let notify = l
                .virtual_call(
                    class,
                    &method(SELECTION_LISTENER, "valueChanged", CHANGED_DESC),
                    true,
                )?
                .0;
            locals.extend([PAYLOAD, PAYLOAD, ValType::I32]);
            c.extend([
                LocalGet(0),
                Call(list),
                LocalTee(4),
                cast(array),
                ArrayLen,
                I32Eqz,
                If(EMPTY),
                Return,
                End,
                l.new_object(event),
                LocalTee(5),
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                Call(init),
                Loop(EMPTY),
                LocalGet(4),
                cast(array),
                LocalGet(6),
                ArrayGet(array),
                LocalGet(5),
                Call(notify),
                LocalGet(6),
                I32Const(1),
                I32Add,
                LocalTee(6),
                LocalGet(4),
                cast(array),
                ArrayLen,
                I32LtU,
                BrIf(0),
                End,
            ]);
        }
    } else {
        let state = slot(l, class, m, SELECTION, "selection", "[I")?;
        let array = l.classes.load("[I")?;
        let notify = slot(l, class, m, SELECTION, "leadAnchorNotificationEnabled", "Z")?;
        if key == "clone" {
            locals.extend([PAYLOAD; 3]);
            c.extend([
                LocalGet(0),
                Call(
                    l.special_call(
                        class,
                        &method("java/lang/Object", "clone", "()Ljava/lang/Object;"),
                        false,
                    )?
                    .0,
                ),
                LocalSet(1),
            ]);
            model_events::initialize(l, class, m, 1, &mut c)?;
            field(class, state, 0, &mut c);
            c.extend([
                LocalTee(2),
                cast(array),
                ArrayLen,
                l.new_array(array),
                LocalTee(3),
                cast(array),
                I32Const(0),
                LocalGet(2),
                cast(array),
                I32Const(0),
                LocalGet(2),
                cast(array),
                ArrayLen,
                W::ArrayCopy {
                    array_type_index_dst: array,
                    array_type_index_src: array,
                },
                LocalGet(1),
                cast(class),
                LocalGet(3),
                store(class, state),
                LocalGet(1),
                cast(class),
            ]);
            field(class, notify, 0, &mut c);
            c.extend([store(class, notify), LocalGet(1)]);
        } else if key == "setValueIsAdjusting" {
            field(class, state, 0, &mut c);
            let fire = l
                .virtual_call(class, &method(SELECTION, "fireValueChanged", "(Z)V"), false)?
                .0;
            c.extend([
                cast(array),
                I32Const(3),
                ArrayGet(array),
                LocalGet(1),
                I32Ne,
                If(EMPTY),
            ]);
            field(class, state, 0, &mut c);
            c.extend([
                cast(array),
                I32Const(3),
                LocalGet(1),
                ArraySet(array),
                LocalGet(0),
                LocalGet(1),
                Call(fire),
                End,
            ]);
        } else {
            if matches!(key, "<init>" | "setLeadAnchorNotificationEnabled") {
                c.extend([
                    LocalGet(0),
                    cast(class),
                    if key == "<init>" {
                        I32Const(1)
                    } else {
                        LocalGet(1)
                    },
                    store(class, notify),
                ]);
            }
            if key != "<init>" {
                field(class, state, 0, &mut c);
                c.extend([cast(array), I32Const(4)]);
                field(class, notify, 0, &mut c);
                c.push(ArraySet(array));
            }
            let op = unjw_swing::SELECTION_METHODS
                .iter()
                .position(|&(name, _)| key == name)
                .context("list selection method")?;
            if key == "<init>" {
                c.extend([I32Const(0), l.new_array(array)]);
            } else {
                field(class, state, 0, &mut c);
                c.push(cast(array));
            }
            c.push(I32Const(op as i32));
            for arg in 1..=3 {
                c.push(if arg < next {
                    LocalGet(arg)
                } else {
                    I32Const(0)
                });
            }
            c.push(Call(l.import(Import::SwingSelection)));
            locals.extend([
                PAYLOAD,
                ValType::I32,
                ValType::I32,
                ValType::I32,
                ValType::I32,
            ]);
            for i in (next..next + 5).rev() {
                c.push(LocalSet(i));
            }
            if key == "getSelectedIndices" {
                c.push(LocalGet(next));
            } else if !m.descriptor.ends_with('V') {
                c.push(LocalGet(next + 1));
            } else {
                for (status, error) in [
                    (-2, Builtin::IllegalArgumentException),
                    (-3, Builtin::IndexOutOfBoundsException),
                ] {
                    c.extend([LocalGet(next + 2), I32Const(status), I32Eq, If(EMPTY)]);
                    throw(error, l, &mut c);
                    c.push(End);
                }
                c.extend([
                    LocalGet(0),
                    cast(class),
                    LocalGet(next),
                    store(class, state),
                ]);
                if key != "<init>" {
                    let fire = l
                        .virtual_call(
                            class,
                            &method(SELECTION, "fireValueChanged", "(II)V"),
                            false,
                        )?
                        .0;
                    c.extend([
                        LocalGet(next + 2),
                        I32Const(0),
                        I32GeS,
                        If(EMPTY),
                        LocalGet(0),
                        LocalGet(next + 2),
                        LocalGet(next + 3),
                        Call(fire),
                        End,
                    ]);
                }
            }
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
