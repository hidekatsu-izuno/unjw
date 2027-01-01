//! A document lock can run arbitrary Java callbacks. Look up the current
//! significant edit a second time while holding it and retry on a new lock.
use super::*;
use unjw_swing::api::text_print::support::LOCK;
pub(super) fn apply<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    redo: bool,
    c: &mut Vec<Op>,
) -> Result<()> {
    let support = l.classes.load(LOCK)?;
    let to = Call(
        l.virtual_call(
            class,
            &method(HISTORY, if redo { "redoTo" } else { "undoTo" }, POST_EDIT),
            false,
        )?
        .0,
    );
    let current = Call(
        l.virtual_call(
            class,
            &method(
                HISTORY,
                if redo {
                    "editToBeRedone"
                } else {
                    "editToBeUndone"
                },
                GET_EDIT,
            ),
            false,
        )?
        .0,
    );
    let lock = Call(
        l.virtual_call(class, &method(LOCK, "lockEdit", "()V"), true)?
            .0,
    );
    let unlock = Call(
        l.virtual_call(class, &method(LOCK, "unlockEdit", "()V"), true)?
            .0,
    );
    c.extend([Loop(EMPTY), LocalGet(1)]);
    l.type_test(support, c);
    c.extend([
        I32Eqz,
        If(EMPTY),
        LocalGet(0),
        LocalGet(1),
        to.clone(),
        Return,
        End,
        LocalGet(1),
        LocalTee(2),
        lock,
        Block(EMPTY),
    ]);
    exceptions::open_catch(c);
    c.extend([LocalGet(0), current, LocalTee(1), RefIsNull, If(EMPTY)]);
    fail(l, class, redo, 3, c)?;
    c.extend([End, LocalGet(1), LocalGet(2), RefEq, LocalGet(1)]);
    l.type_test(support, c);
    c.extend([
        I32Eqz,
        I32Or,
        If(EMPTY),
        LocalGet(0),
        LocalGet(1),
        to,
        RefNull(NULL_REF),
        LocalSet(1),
        End,
        Br(2),
    ]);
    exceptions::close_catch(c);
    c.extend([
        LocalGet(2),
        unlock.clone(),
        Throw(exceptions::TAG),
        End,
        LocalGet(2),
        unlock,
        LocalGet(1),
        RefIsNull,
        I32Eqz,
        BrIf(0),
        End,
    ]);
    Ok(())
}
