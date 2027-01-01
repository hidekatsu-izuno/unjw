//! Save the initial mark/dot, biases and visibility once for the entire drag.
//! INSERT changes visibility alone. A successful drop retains its new caret.
use super::*;
use ca::{API as CARET, DEFAULT as DC};
use unjw_swing::api::table_component::DROP_MODE;
const INT: &str = "java/lang/Integer";
pub(super) fn apply<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let (loc, state, success, caret, old, saved, standard, selection) = (1, 2, 3, 4, 5, 6, 7, 8);
    let locals = vec![PAYLOAD, PAYLOAD, PAYLOAD, I, I];
    let arr = l.classes.load("[Ljava/lang/Object;")?;
    let drop_ty = l.classes.load(DROP_MODE)?;
    let use_selection = super::super::sorter::enum_field(l, class, m, DROP_MODE, "USE_SELECTION")?;
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), $o == CARET)?.0)
        };
    }
    macro_rules! stat {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($o, $k, $d), false)?)
        };
    }
    macro_rules! read {
        ($i:expr) => {
            c.extend([LocalGet(state), cast(arr), I32Const($i), ArrayGet(arr)])
        };
    }
    macro_rules! write {
        ($i:expr) => {
            c.extend([LocalGet(saved), cast(arr), I32Const($i)])
        };
    }
    macro_rules! visible {
        () => {
            c.extend([
                LocalGet(standard),
                If(BlockType::Result(I)),
                LocalGet(caret),
                call!(DC, "isActive", "()Z"),
                Else,
                LocalGet(caret),
                call!(CARET, "isVisible", "()Z"),
                End,
                stat!(BOOL, "valueOf", BOX),
            ])
        };
    }
    c.extend([
        LocalGet(loc),
        RefIsNull,
        I32Eqz,
        LocalGet(loc),
        RefTestNonNull(HeapType::Concrete(l.classes.load(keys::LOCATION)?)),
        I32Eqz,
        I32And,
        If(E),
    ]);
    throw(Builtin::ClassCastException, l, &mut c);
    c.extend([
        End,
        Call(l.initialize(drop_ty)),
        LocalGet(0),
        call!(TEXT, "getDropMode", "()Ljavax/swing/DropMode;"),
        GlobalGet(use_selection),
        RefEq,
        LocalSet(selection),
        LocalGet(0),
        call!(TEXT, "getCaret", ca::GET),
        LocalTee(caret),
        RefTestNonNull(HeapType::Concrete(l.classes.load(DC)?)),
        LocalSet(standard),
    ]);
    field(
        class,
        read_slot(l, class, m, TEXT, "dropLocation", keys::LOCATION_REF)?,
        0,
        &mut c,
    );
    c.extend([
        LocalSet(old),
        LocalGet(loc),
        RefIsNull,
        If(E),
        LocalGet(state),
        RefIsNull,
        I32Eqz,
        If(E),
        LocalGet(selection),
        If(E),
        LocalGet(success),
        I32Eqz,
        If(E),
    ]);
    for (i, k) in [(0, "setDot"), (1, "moveDot")] {
        c.extend([LocalGet(standard), If(E)]);
        for dc in [true, false] {
            if !dc {
                c.push(Else);
            }
            c.push(LocalGet(caret));
            read!(i);
            c.push(call!(INT, "intValue", "()I"));
            if dc {
                read!(i + 3);
                c.push(call!(DC, k, ca::STEP));
            } else {
                c.push(call!(CARET, k, "(I)V"));
            }
        }
        c.push(End);
    }
    c.push(End);
    read!(2);
    c.extend([
        LocalSet(state),
        End,
        LocalGet(caret),
        LocalGet(state),
        call!(BOOL, "booleanValue", "()Z"),
        call!(CARET, "setVisible", "(Z)V"),
        End,
        Else,
        LocalGet(old),
        RefIsNull,
        If(E),
        LocalGet(selection),
        If(E),
        I32Const(5),
        I32Const(3),
        LocalGet(standard),
        Select,
        l.new_array(arr),
        LocalSet(saved),
    ]);
    for (i, k) in [(0, "getMark"), (1, "getDot")] {
        write!(i);
        c.extend([
            LocalGet(caret),
            call!(CARET, k, "()I"),
            stat!(INT, "valueOf", "(I)Ljava/lang/Integer;"),
            ArraySet(arr),
        ]);
    }
    write!(2);
    visible!();
    c.extend([ArraySet(arr), LocalGet(standard), If(E)]);
    for (i, k) in [(3, "getMarkBias"), (4, "getDotBias")] {
        write!(i);
        c.extend([
            LocalGet(caret),
            call!(DC, k, "()Ljavax/swing/text/Position$Bias;"),
            ArraySet(arr),
        ]);
    }
    c.extend([End, Else]);
    visible!();
    c.extend([
        LocalSet(saved),
        End,
        LocalGet(caret),
        LocalGet(selection),
        call!(CARET, "setVisible", "(Z)V"),
        Else,
        LocalGet(state),
        LocalSet(saved),
        End,
        LocalGet(selection),
        If(E),
        LocalGet(standard),
        If(E),
        LocalGet(caret),
        LocalGet(loc),
        call!(keys::LOCATION, "getIndex", "()I"),
        LocalGet(loc),
        call!(
            keys::LOCATION,
            "getBias",
            "()Ljavax/swing/text/Position$Bias;"
        ),
        call!(DC, "setDot", ca::STEP),
        Else,
        LocalGet(caret),
        LocalGet(loc),
        call!(keys::LOCATION, "getIndex", "()I"),
        call!(CARET, "setDot", "(I)V"),
        End,
        End,
        End,
        LocalGet(0),
        cast(class),
        LocalGet(loc),
        store(
            class,
            slot(l, class, m, TEXT, "dropLocation", keys::LOCATION_REF)?,
        ),
        LocalGet(0),
        Call(
            l.string_literal(&"dropLocation".encode_utf16().collect::<Vec<_>>())
                .1,
        ),
        LocalGet(old),
        LocalGet(loc),
        call!(TEXT, "firePropertyChange", unjw_swing::api::action::FIRE),
        LocalGet(saved),
        End,
    ]);
    Ok(Body::new(locals, c))
}
