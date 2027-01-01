//! Weakly track installed bars. Search newest first, and only match
//! components under the same non-null JRootPane.
use super::*;
use unjw_swing::api::{resources::RESOURCE, root::FIND_ROOT};
const LIST: &str = "java/util/ArrayList";
const WEAK: &str = "java/lang/ref/WeakReference";
const POINT_AT: &str = "(Ljava/awt/Component;IILjava/awt/Component;)Ljava/awt/Point;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let k = m.name.as_str();
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! stat {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($t, $k, $d), false)?)
        };
    }
    macro_rules! find {
        ($t:expr) => {{
            let mirror = l.classes.load($t)?;
            c.extend([
                LocalGet(0),
                Call(l.class_mirror(mirror).1),
                stat!(METAL, "findRegisteredComponentOfType", tb::SCAN),
            ]);
        }};
    }
    macro_rules! read {
        ($i:expr,$key:expr) => {
            field(
                l.classes.load(POINT)?,
                read_slot(l, class, m, POINT, $key, "I")?,
                $i,
                &mut c,
            )
        };
    }
    match k {
        "register" => {
            let idx = global(l, class, m, "components", "Ljava/util/ArrayList;")?;
            let ty = l.allocate(class, LIST)?;
            let init = l
                .construct(class, &method(LIST, "<init>", "()V"), ty, ty)?
                .context("Metal bars")?;
            let weak = l.allocate(class, WEAK)?;
            let wrap = l
                .construct(
                    class,
                    &method(WEAK, "<init>", "(Ljava/lang/Object;)V"),
                    weak,
                    weak,
                )?
                .context("Metal bar ref")?;
            locals.push(PAYLOAD);
            c.extend([LocalGet(0), RefIsNull, If(E)]);
            exceptions::throw_new_with_message(
                l.exception(Builtin::NullPointerException),
                Call(
                    l.string_literal(
                        &"JComponent must be non-null"
                            .encode_utf16()
                            .collect::<Vec<_>>(),
                    )
                    .1,
                ),
                &mut c,
            );
            c.extend([
                End,
                GlobalGet(idx),
                RefIsNull,
                If(E),
                l.new_object(ty),
                LocalTee(1),
                Call(init),
                LocalGet(1),
                GlobalSet(idx),
                End,
                l.new_object(weak),
                LocalTee(1),
                LocalGet(0),
                Call(wrap),
                GlobalGet(idx),
                LocalGet(1),
                call!(LIST, "add", "(Ljava/lang/Object;)Z"),
                Drop,
            ]);
        }
        "unregister" | "findRegisteredComponentOfType" => {
            let idx = global(l, class, m, "components", "Ljava/util/ArrayList;")?;
            let search = k != "unregister";
            if !search {
                locals.push(PAYLOAD);
            }
            locals.extend([PAYLOAD, I, PAYLOAD]);
            c.extend([Block(E), GlobalGet(idx), RefIsNull, BrIf(0)]);
            if search {
                c.extend([
                    LocalGet(0),
                    stat!(UTILITIES, "getRootPane", FIND_ROOT),
                    LocalTee(2),
                    RefIsNull,
                    BrIf(0),
                ]);
            }
            c.extend([
                GlobalGet(idx),
                call!(LIST, "size", "()I"),
                LocalSet(3),
                Loop(E),
                LocalGet(3),
                I32Eqz,
                BrIf(1),
                GlobalGet(idx),
                LocalGet(3),
                I32Const(1),
                I32Sub,
                LocalTee(3),
                call!(LIST, "get", "(I)Ljava/lang/Object;"),
                call!("java/lang/ref/Reference", "get", "()Ljava/lang/Object;"),
                LocalTee(4),
                RefIsNull,
            ]);
            if !search {
                c.extend([LocalGet(4), LocalGet(0), RefEq, I32Or]);
            }
            c.extend([
                If(E),
                GlobalGet(idx),
                LocalGet(3),
                call!(LIST, "remove", "(I)Ljava/lang/Object;"),
                Drop,
            ]);
            if search {
                c.extend([
                    Else,
                    LocalGet(1),
                    LocalGet(4),
                    call!("java/lang/Class", "isInstance", "(Ljava/lang/Object;)Z"),
                    If(E),
                    LocalGet(4),
                    stat!(UTILITIES, "getRootPane", FIND_ROOT),
                    LocalGet(2),
                    RefEq,
                    If(E),
                    LocalGet(4),
                    Return,
                    End,
                    End,
                ]);
            }
            c.extend([End, Br(0), End, End]);
            if search {
                c.push(RefNull(NULL_REF));
            }
        }
        "doesMenuBarBorderToolBar" => {
            c.push(LocalGet(0));
            find!(BAR);
            c.push(stat!(METAL, "borders", tb::PAIR));
        }
        "borders" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
            c.extend([
                Block(E),
                LocalGet(0),
                RefIsNull,
                BrIf(0),
                LocalGet(1),
                RefIsNull,
                BrIf(0),
                LocalGet(1),
                call!(BAR, "getOrientation", "()I"),
                BrIf(0),
                LocalGet(0),
                call!(AWT, "getWidth", "()I"),
                LocalGet(1),
                call!(AWT, "getWidth", "()I"),
                I32Ne,
                BrIf(0),
                LocalGet(0),
                stat!(UTILITIES, "getRootPane", FIND_ROOT),
                LocalTee(2),
                RefIsNull,
                BrIf(0),
            ]);
            for i in 0..=1 {
                c.extend([
                    LocalGet(i),
                    I32Const(0),
                    I32Const(0),
                    LocalGet(2),
                    stat!(UTILITIES, "convertPoint", POINT_AT),
                    LocalSet(3 + i),
                ]);
            }
            read!(3, "x");
            read!(4, "x");
            c.extend([I32Ne, BrIf(0)]);
            read!(3, "y");
            c.extend([LocalGet(0), call!(AWT, "getHeight", "()I"), I32Add]);
            read!(4, "y");
            c.extend([I32Eq, Return, End, I32Const(0)]);
        }
        "gradientPartner" => {
            locals.push(PAYLOAD);
            c.extend([
                Block(E),
                LocalGet(0),
                RefTestNonNull(HeapType::Concrete(l.classes.load(BAR)?)),
                If(E),
            ]);
            find!(MENUBAR);
            c.extend([
                LocalSet(1),
                LocalGet(1),
                LocalGet(0),
                stat!(METAL, "borders", tb::PAIR),
                I32Eqz,
                BrIf(1),
                Else,
                LocalGet(0),
            ]);
            find!(BAR);
            c.extend([
                LocalTee(1),
                stat!(METAL, "borders", tb::PAIR),
                I32Eqz,
                BrIf(1),
                End,
                LocalGet(1),
                call!(JC, "isOpaque", "()Z"),
                I32Eqz,
                BrIf(0),
                LocalGet(1),
                call!(AWT, "getBackground", "()Ljava/awt/Color;"),
            ]);
            let resource = l.classes.load(RESOURCE)?;
            l.type_test(resource, &mut c);
            c.extend([If(E), LocalGet(1), Return, End, End, RefNull(NULL_REF)]);
        }
        "setLastMenuBar" => {
            locals.push(PAYLOAD);
            field(
                class,
                read_slot(l, class, m, METAL, "lastMenuBar", tb::MENU)?,
                0,
                &mut c,
            );
            c.extend([LocalTee(2), LocalGet(1), RefEq, If(E), Return, End]);
            for i in [2, 1] {
                c.extend([
                    LocalGet(i),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(i),
                    call!(JC, "repaint", "()V"),
                    End,
                ]);
            }
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet(1),
                store(class, slot(l, class, m, METAL, "lastMenuBar", tb::MENU)?),
            ]);
        }
        _ => bail!("unknown Metal toolbar registry method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
