//! Guest identities and virtual calls for SpringLayout.
use super::*;
use crate::java::classfile::swing::{component::COMPONENT, spring::*};
const AWT: &str = "java/awt/Component";
const STR: &str = "java/lang/String";
const STRING: &str = "Ljava/lang/String;";
const MAP: &str = "java/util/HashMap";
const EMPTY: BlockType = BlockType::Empty;
const GET: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let key = m.name.as_str();
    let desc = m.descriptor.as_str();
    macro_rules! vf {
        ($ty:expr,$name:expr,$desc:expr) => {
            l.virtual_call(class, &method($ty, $name, $desc), false)?.0
        };
    }
    macro_rules! call {
        ($ty:expr,$name:expr,$desc:expr) => {
            Call(vf!($ty, $name, $desc))
        };
    }
    macro_rules! sf {
        ($ty:expr,$name:expr,$desc:expr) => {
            l.call(class, &method($ty, $name, $desc), false)?
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! is {
        ($ty:expr) => {
            RefTestNonNull(HeapType::Concrete(l.classes.load($ty)?))
        };
    }
    macro_rules! read {
        ($ty:expr,$name:expr,$desc:expr) => {
            field(
                l.classes.load($ty)?,
                slot(l, class, m, $ty, $name, $desc)?,
                0,
                &mut c,
            )
        };
    }
    macro_rules! proxy {
        () => {{
            read!(PROXY, "layout", LAYOUT_TYPE);
            read!(PROXY, "component", CHILD_TYPE);
            c.push(call!(LAYOUT, "getConstraints", GET_RULES));
            read!(PROXY, "edge", STRING);
            c.push(call!(CONSTRAINTS, "getConstraint", NAMED_GET));
        }};
    }
    if key == "delegates" {
        for (i, ty) in [WIDTH, HEIGHT].into_iter().enumerate() {
            c.extend([
                LocalGet(2),
                I32Const(i as i32),
                I32Eq,
                LocalGet(0),
                is!(ty),
                I32And,
                If(EMPTY),
            ]);
            read!(ty, "first", "Ljava/lang/Object;");
            c.extend([LocalGet(1), RefEq, Return, End]);
        }
        c.push(I32Const(0));
    } else if key == "dependency" {
        c.extend([
            LocalGet(1),
            I32Eqz,
            If(EMPTY),
            LocalGet(0),
            is!(PROXY),
            If(EMPTY),
        ]);
        proxy!();
        c.extend([Return, End, LocalGet(0), is!(BASELINE_MAP), If(EMPTY)]);
        read!(BASELINE_MAP, "spring", SPRING_TYPE);
        c.extend([Return, End]);
        for ty in [NEGATIVE, SCALE, SUM, MAXIMUM] {
            c.extend([LocalGet(0), is!(ty), If(EMPTY)]);
            read!(ty, "first", "Ljava/lang/Object;");
            c.extend([Return, End]);
        }
        c.push(Else);
        for ty in [SUM, MAXIMUM] {
            c.extend([LocalGet(0), is!(ty), If(EMPTY)]);
            read!(ty, "second", "Ljava/lang/Object;");
            c.extend([Return, End]);
        }
        c.extend([End, RefNull(NULL_REF)]);
    } else if m.class == PROXY {
        nonnull(0, l, &mut c);
        if key == "toString" {
            let concat = vf!(STR, "concat", "(Ljava/lang/String;)Ljava/lang/String;");
            c.push(lit!("SpringProxy for "));
            read!(PROXY, "edge", STRING);
            c.extend([Call(concat), lit!(" edge of "), Call(concat)]);
            read!(PROXY, "component", CHILD_TYPE);
            c.extend([
                call!(AWT, "getName", "()Ljava/lang/String;"),
                Call(sf!(
                    STR,
                    "valueOf",
                    "(Ljava/lang/Object;)Ljava/lang/String;"
                )),
                Call(concat),
                lit!("."),
                Call(concat),
            ]);
        } else {
            proxy!();
            if key == "setValue" {
                c.push(LocalGet(1))
            }
            c.push(call!(SPRING, key, desc));
        }
    } else {
        nonnull(0, l, &mut c);
        let map = slot(l, class, m, LAYOUT, "components", "Ljava/util/HashMap;")?;
        let fallback = slot(l, class, m, LAYOUT, "cyclicReference", SPRING_TYPE)?;
        let rules = l.classes.load(CONSTRAINTS)?;
        match key {
            "<init>" => {
                let id = l.allocate(class, MAP)?;
                let init = l
                    .construct(class, &method(MAP, "<init>", "()V"), id, id)?
                    .context("constraint map")?;
                locals.push(PAYLOAD);
                c.extend([
                    l.new_object(id),
                    LocalTee(1),
                    Call(init),
                    LocalGet(0),
                    cast(class),
                    LocalGet(1),
                    store(class, map),
                    LocalGet(0),
                    cast(class),
                    I32Const(unjw_swing::spring::UNSET),
                    Call(sf!(SPRING, "constant", "(I)Ljavax/swing/Spring;")),
                    store(class, fallback),
                ]);
            }
            "invalidateLayout" => (),
            "getLayoutAlignmentX" | "getLayoutAlignmentY" => c.push(F32Const(0.5.into())),
            "removeLayoutComponent" => {
                field(class, map, 0, &mut c);
                c.extend([LocalGet(1), call!(MAP, "remove", GET), Drop]);
            }
            "addLayoutComponent" if desc.starts_with("(Ljava/lang/String;") => (),
            "addLayoutComponent" | "getConstraints" => {
                let getter = key == "getConstraints";
                if getter {
                    locals.push(PAYLOAD);
                    field(class, map, 0, &mut c);
                    c.extend([
                        LocalGet(1),
                        call!(MAP, "get", GET),
                        LocalTee(2),
                        RefIsNull,
                        I32Eqz,
                        If(EMPTY),
                        LocalGet(2),
                        Return,
                        End,
                    ]);
                    c.extend([
                        LocalGet(1),
                        is!(COMPONENT),
                        If(EMPTY),
                        LocalGet(1),
                        Call(l.class_mirror(class).1),
                        call!(COMPONENT, "getClientProperty", GET),
                        LocalTee(2),
                        is!(CONSTRAINTS),
                        If(EMPTY),
                        LocalGet(2),
                        LocalGet(1),
                        call!(CONSTRAINTS, "applyDefaults", DEFAULTS),
                        LocalGet(2),
                        Return,
                        End,
                        End,
                    ]);
                    let id = l.allocate(class, CONSTRAINTS)?;
                    let init = l
                        .construct(class, &method(CONSTRAINTS, "<init>", "()V"), id, id)?
                        .context("layout constraints")?;
                    c.extend([l.new_object(id), LocalTee(2), Call(init)]);
                } else {
                    c.extend([
                        LocalGet(2),
                        RefTestNonNull(HeapType::Concrete(rules)),
                        I32Eqz,
                        If(EMPTY),
                        Return,
                        End,
                    ]);
                }
                c.extend([
                    LocalGet(2),
                    LocalGet(1),
                    call!(CONSTRAINTS, "applyDefaults", DEFAULTS),
                ]);
                field(class, map, 0, &mut c);
                c.extend([
                    LocalGet(1),
                    LocalGet(2),
                    call!(
                        MAP,
                        "put",
                        "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;"
                    ),
                    Drop,
                ]);
                if getter {
                    c.push(LocalGet(2));
                }
            }
            "getConstraint" => {
                nonnull(1, l, &mut c);
                let id = l.allocate(class, PROXY)?;
                locals.push(PAYLOAD);
                c.extend([l.new_object(id), LocalSet(3)]);
                for (i, (k, d)) in [
                    ("layout", LAYOUT_TYPE),
                    ("edge", STRING),
                    ("component", CHILD_TYPE),
                ]
                .into_iter()
                .enumerate()
                {
                    c.extend([
                        LocalGet(3),
                        cast(id),
                        LocalGet(i as u32),
                        store(id, slot(l, class, m, PROXY, k, d)?),
                    ]);
                }
                c.push(LocalGet(3));
            }
            "putConstraint" if desc != PUT_SPRING => {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    LocalGet(3),
                    Call(sf!(SPRING, "constant", "(I)Ljavax/swing/Spring;")),
                    LocalGet(4),
                    LocalGet(5),
                    call!(LAYOUT, key, PUT_SPRING),
                ]);
            }
            "putConstraint" => {
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(3),
                    LocalGet(0),
                    LocalGet(4),
                    LocalGet(5),
                    call!(LAYOUT, "getConstraint", GET_PROXY),
                    Call(sf!(
                        SPRING,
                        "sum",
                        "(Ljavax/swing/Spring;Ljavax/swing/Spring;)Ljavax/swing/Spring;"
                    )),
                    LocalSet(6),
                    LocalGet(0),
                    LocalGet(2),
                    call!(LAYOUT, "getConstraints", GET_RULES),
                    LocalGet(1),
                    LocalGet(6),
                    call!(CONSTRAINTS, "setConstraint", NAMED_SET),
                ]);
            }
            _ => {
                let op = match key {
                    "minimumLayoutSize" => 0,
                    "preferredLayoutSize" => 1,
                    "maximumLayoutSize" => 2,
                    "layoutContainer" => 3,
                    _ => unreachable!(),
                };
                let container = "java/awt/Container";
                let inset = "java/awt/Insets";
                let ints = l.classes.load("[I")?;
                let names = l.classes.load("[Ljava/lang/String;")?;
                locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
                c.extend([
                    LocalGet(1),
                    call!(container, "getInsets", "()Ljava/awt/Insets;"),
                    LocalSet(2),
                    I32Const(6),
                    l.new_array(ints),
                    LocalSet(3),
                    I32Const(6),
                    l.new_array(names),
                    LocalSet(4),
                ]);
                for (i, k) in ["left", "top", "right", "bottom"].into_iter().enumerate() {
                    c.extend([LocalGet(3), cast(ints), I32Const(i as i32)]);
                    field(
                        l.classes.load(inset)?,
                        slot(l, class, m, inset, k, "I")?,
                        2,
                        &mut c,
                    );
                    c.push(ArraySet(ints));
                }
                if op == 3 {
                    for (i, k) in ["getWidth", "getHeight"].into_iter().enumerate() {
                        c.extend([
                            LocalGet(3),
                            cast(ints),
                            I32Const(i as i32 + 4),
                            LocalGet(1),
                            call!(AWT, k, "()I"),
                            ArraySet(ints),
                        ]);
                    }
                }
                for e in unjw_swing::spring::layout::RESET_ORDER.into_iter().take(4) {
                    c.extend([
                        LocalGet(4),
                        cast(names),
                        I32Const(e as i32),
                        lit!(e.name()),
                        ArraySet(names),
                    ]);
                }
                c.extend([LocalGet(0), LocalGet(1)]);
                field(class, fallback, 0, &mut c);
                if op == 3 {
                    c.extend([
                        LocalGet(1),
                        call!(container, "getComponents", "()[Ljava/awt/Component;"),
                    ]);
                } else {
                    c.push(RefNull(NULL_REF));
                }
                c.extend([
                    LocalGet(3),
                    cast(ints),
                    LocalGet(4),
                    cast(names),
                    I32Const(slot(l, class, m, CONSTRAINTS, "edges", SPRINGS)? as i32),
                    RefFunc(vf!(LAYOUT, "getConstraints", GET_RULES)),
                    RefFunc(vf!(CONSTRAINTS, "getConstraint", NAMED_GET)),
                    RefFunc(vf!(CONSTRAINTS, "setConstraint", NAMED_SET)),
                    RefFunc(sf!(SPRING, "constant", "(III)Ljavax/swing/Spring;")),
                    RefFunc(sf!(LAYOUT, "delegates", DELEGATE)),
                    RefFunc(sf!(LAYOUT, "dependency", DEPENDENCY)),
                    RefFunc(vf!(SPRING, QUERIES[op], "()I")),
                    RefFunc(vf!(SPRING, "setValue", "(I)V")),
                    RefFunc(vf!(AWT, "setBounds", "(IIII)V")),
                    Call(l.import(Import::SwingSpringLayout)),
                ]);
                if op == 3 {
                    c.extend([Drop, Drop]);
                } else {
                    locals.extend([ValType::I32, ValType::I32]);
                    let dim = "java/awt/Dimension";
                    let id = l.allocate(class, dim)?;
                    let init = l
                        .construct(class, &method(dim, "<init>", "(II)V"), id, id)?
                        .context("layout dimension")?;
                    c.extend([
                        LocalSet(6),
                        LocalSet(5),
                        l.new_object(id),
                        LocalTee(2),
                        LocalGet(5),
                        LocalGet(6),
                        Call(init),
                        LocalGet(2),
                    ]);
                }
            }
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
