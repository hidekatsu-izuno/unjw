use super::*;
use unjw_swing::api::{ACTION_API, maps::ACTION_MAP, resources::RESOURCE};
const PARENT: &str = "()Ljavax/swing/ActionMap;";
const SET_PARENT: &str = "(Ljavax/swing/ActionMap;)V";
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut locals = vec![];
    let parent = if n == x::COMMIT {
        actions::FIELD_ACTION
    } else {
        actions::TEXT_ACTION
    };
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($o, $k, $d), $o == ACTION_API)?
                    .0,
            )
        };
    }
    macro_rules! direct {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.special_call(class, &method($o, $k, $d), false)?.0)
        };
    }
    match k {
        "getActions" => {
            let idx = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: FORMATTED.into(),
                        name: "defaultActions".into(),
                        descriptor: actions::ARRAY.into(),
                    },
                    true,
                    true,
                )?
                .index;
            let array = l.classes.load(actions::ARRAY)?;
            locals.extend([PAYLOAD; 2]);
            c.extend([
                GlobalGet(idx),
                RefIsNull,
                If(EMPTY),
                I32Const(2),
                l.new_array(array),
                LocalSet(1),
            ]);
            for (i, command) in [x::COMMIT, x::CANCEL].into_iter().enumerate() {
                let id = l.allocate(class, command)?;
                let init = l
                    .construct(class, &method(command, "<init>", "()V"), id, id)?
                    .context("field action")?;
                c.extend([
                    l.new_object(id),
                    LocalTee(2),
                    Call(init),
                    LocalGet(1),
                    cast(array),
                    I32Const(i as i32),
                    LocalGet(2),
                    ArraySet(array),
                ]);
            }
            c.extend([
                LocalGet(1),
                GlobalSet(idx),
                End,
                LocalGet(0),
                direct!(INPUT, k, ACTIONS),
                GlobalGet(idx),
                Call(l.call(
                    class,
                    &method(actions::TEXT_ACTION, "augmentList", actions::AUGMENT),
                    false,
                )?),
            ]);
        }
        "setFormatterActions" => {
            let idx = slot(l, class, m, n, "textFormatterActionMap", x::MAP)?;
            let id = l.allocate(class, ACTION_MAP)?;
            let init = l
                .construct(class, &method(ACTION_MAP, "<init>", "()V"), id, id)?
                .context("formatter action map")?;
            let array = l.classes.load(actions::ARRAY)?;
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, I]);
            field(class, idx, 0, &mut c);
            c.extend([
                LocalSet(2),
                LocalGet(1),
                RefIsNull,
                If(EMPTY),
                LocalGet(2),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(2),
                call!(ACTION_MAP, "clear", "()V"),
                End,
                Return,
                End,
                LocalGet(2),
                RefIsNull,
                If(EMPTY),
                l.new_object(id),
                LocalTee(2),
                Call(init),
                LocalGet(0),
                cast(class),
                LocalGet(2),
                store(class, idx),
                LocalGet(0),
                call!("javax/swing/JComponent", "getActionMap", PARENT),
                LocalSet(3),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(3),
                RefIsNull,
                BrIf(1),
                LocalGet(3),
                call!(ACTION_MAP, "getParent", PARENT),
                LocalTee(4),
                RefIsNull,
                LocalGet(4),
            ]);
            let res = l.classes.load(RESOURCE)?;
            l.type_test(res, &mut c);
            c.extend([
                I32Or,
                If(EMPTY),
                LocalGet(3),
                LocalGet(2),
                call!(ACTION_MAP, "setParent", SET_PARENT),
                LocalGet(2),
                LocalGet(4),
                call!(ACTION_MAP, "setParent", SET_PARENT),
                Br(2),
                End,
                LocalGet(4),
                LocalSet(3),
                Br(0),
                End,
                End,
                End,
                LocalGet(1),
                cast(array),
                ArrayLen,
                LocalSet(5),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(5),
                I32Eqz,
                BrIf(1),
                LocalGet(1),
                cast(array),
                LocalGet(5),
                I32Const(1),
                I32Sub,
                LocalTee(5),
                ArrayGet(array),
                LocalTee(3),
                lit(l, "Name"),
                call!(
                    ACTION_API,
                    "getValue",
                    "(Ljava/lang/String;)Ljava/lang/Object;"
                ),
                LocalTee(4),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(2),
                LocalGet(4),
                LocalGet(3),
                call!(
                    ACTION_MAP,
                    "put",
                    "(Ljava/lang/Object;Ljavax/swing/Action;)V"
                ),
                End,
                Br(0),
                End,
                End,
            ]);
        }
        "<init>" => {
            let id = l.classes.load(parent)?;
            let init = l
                .construct(
                    class,
                    &method(parent, k, if n == x::COMMIT { "()V" } else { WRITE }),
                    id,
                    class,
                )?
                .context("formatter action superclass")?;
            c.push(LocalGet(0));
            if n == x::CANCEL {
                c.push(lit(l, "reset-field-edit"));
            }
            c.push(Call(init));
        }
        "isEnabled" | "actionPerformed" => {
            let perform = k == "actionPerformed";
            let target = if perform { 2 } else { 1 };
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                call!(
                    actions::TEXT_ACTION,
                    "getFocusedComponent",
                    actions::FOCUSED
                ),
                LocalTee(target),
                RefTestNonNull(HeapType::Concrete(l.classes.load(FORMATTED)?)),
                If(EMPTY),
                LocalGet(target),
            ]);
            if !perform {
                c.extend([
                    call!(FORMATTED, "isEdited", "()Z"),
                    Return,
                    End,
                    LocalGet(0),
                    direct!(parent, k, "()Z"),
                ]);
            } else if n == x::COMMIT {
                c.push(W::Drop);
                locals.push(PAYLOAD);
                start(&mut c);
                c.extend([LocalGet(target), call!(FORMATTED, "commitEdit", "()V")]);
                parse_error(l, 3, &mut c)?;
                c.extend([
                    LocalGet(target),
                    call!(FORMATTED, "invalidEdit", "()V"),
                    Return,
                    End,
                    End,
                    LocalGet(0),
                    LocalGet(1),
                    direct!(parent, k, actions::PERFORM),
                ]);
            } else {
                c.extend([
                    LocalGet(target),
                    call!(FORMATTED, "getValue", GET),
                    call!(FORMATTED, "setValue", SET),
                    End,
                ]);
            }
        }
        _ => bail!("unknown formatted input action {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
