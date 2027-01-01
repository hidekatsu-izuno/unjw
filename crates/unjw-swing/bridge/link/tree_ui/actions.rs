//! Compatibility actions dispatch to the installed tree independently of
//! the event source. Applications may update the protected direction field.
use super::*;
use unjw_swing::api::{
    action::ACTION,
    tree_ui::{
        actions::{CANCEL, EDGE, OWNER, PAGE, RUN, STEP, TOGGLE, TRAVERSE},
        keys::ACTIONS,
    },
};
use unjw_swing::tree_view::ui::keys::{BINDINGS, Key, Motion, Style};

pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    let directed = !matches!(n, TOGGLE | CANCEL);
    if m.name == "<init>" {
        let ty = l.classes.load(ACTION)?;
        let ctor = l
            .construct(class, &method(ACTION, "<init>", "()V"), ty, class)?
            .context("tree action parent")?;
        c.extend([
            LocalGet(0),
            cast(class),
            LocalGet(1),
            store(class, slot(l, class, m, n, "this$0", OWNER)?),
            LocalGet(0),
            Call(ctor),
        ]);
        if directed {
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet(2),
                store(class, slot(l, class, m, n, "direction", "I")?),
            ]);
        }
    } else {
        let enabled = m.name == "isEnabled";
        let owner = if enabled { 1 } else { 2 };
        let tree = owner + 1;
        locals.extend([PAYLOAD, PAYLOAD]);
        field(
            class,
            read_slot(l, class, m, n, "this$0", OWNER)?,
            0,
            &mut c,
        );
        c.push(LocalSet(owner));
        nonnull(owner, l, &mut c);
        let basic = l.classes.load(ui::BASIC)?;
        field(
            basic,
            read_slot(l, class, m, ui::BASIC, "tree", TREE_TYPE)?,
            owner,
            &mut c,
        );
        c.extend([LocalTee(tree), RefIsNull, If(EMPTY)]);
        if enabled {
            c.push(I32Const(0));
        }
        c.extend([Return, End]);
        if enabled {
            c.extend([
                LocalGet(tree),
                Call(
                    l.virtual_call(class, &method(TREE, "isEnabled", "()Z"), false)?
                        .0,
                ),
            ]);
            if n == CANCEL {
                c.extend([
                    I32Eqz,
                    If(EMPTY),
                    I32Const(0),
                    Return,
                    End,
                    LocalGet(owner),
                    LocalGet(tree),
                    Call(
                        l.virtual_call(
                            class,
                            &method(ui::BASIC, "isEditing", "(Ljavax/swing/JTree;)Z"),
                            false,
                        )?
                        .0,
                    ),
                ]);
            }
        } else if n == STEP {
            // Direction is a delta, not just a sign. A subclass may supply any int.
            locals.extend([INT, INT, INT]);
            field(
                class,
                read_slot(l, class, m, n, "direction", "I")?,
                0,
                &mut c,
            );
            c.extend([
                LocalSet(4),
                LocalGet(tree),
                Call(
                    l.virtual_call(class, &method(TREE, "getRowCount", "()I"), false)?
                        .0,
                ),
                LocalTee(5),
                I32Const(0),
                I32LeS,
                If(EMPTY),
                Return,
                End,
                LocalGet(tree),
                Call(
                    l.virtual_call(class, &method(TREE, "getLeadSelectionRow", "()I"), false)?
                        .0,
                ),
                LocalTee(6),
                I32Const(-1),
                I32Eq,
                If(BlockType::Result(INT)),
                I32Const(0),
                LocalGet(5),
                I32Const(1),
                I32Sub,
                LocalGet(4),
                I32Const(1),
                I32Eq,
                Select,
                Else,
                LocalGet(5),
                I32Const(1),
                I32Sub,
                I32Const(0),
                LocalGet(6),
                LocalGet(4),
                I32Add,
                Call(l.call(class, &method("java/lang/Math", "max", "(II)I"), false)?),
                Call(l.call(class, &method("java/lang/Math", "min", "(II)I"), false)?),
                End,
                LocalSet(6),
                LocalGet(tree),
                LocalGet(6),
                LocalGet(6),
                Call(
                    l.virtual_call(class, &method(TREE, "setSelectionInterval", "(II)V"), false)?
                        .0,
                ),
                LocalGet(tree),
                LocalGet(6),
                Call(
                    l.virtual_call(class, &method(TREE, "scrollRowToVisible", "(I)V"), false)?
                        .0,
                ),
            ]);
        } else {
            let command = |d: i32| -> Result<i32> {
                let key = match n {
                    CANCEL => Key::Cancel,
                    TOGGLE => Key::Toggle,
                    _ => Key::Move(
                        match n {
                            TRAVERSE => Motion::Traverse(d),
                            PAGE => Motion::Page(d),
                            EDGE => Motion::Edge(d),
                            _ => bail!("unsupported tree action {n}"),
                        },
                        Style::Select,
                    ),
                };
                Ok(BINDINGS
                    .iter()
                    .position(|&(_, k, _)| k == key)
                    .context("tree movement binding")? as i32)
            };
            c.push(LocalGet(tree));
            if directed {
                let test = if n == TRAVERSE { 1 } else { -1 };
                field(
                    class,
                    read_slot(l, class, m, n, "direction", "I")?,
                    0,
                    &mut c,
                );
                c.extend([
                    I32Const(test),
                    I32Eq,
                    If(BlockType::Result(INT)),
                    I32Const(command(test)?),
                    Else,
                    I32Const(command(-test)?),
                    End,
                ]);
            } else {
                c.push(I32Const(command(0)?));
            }
            c.push(Call(l.call(
                class,
                &method(ACTIONS, "perform", RUN),
                false,
            )?));
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
