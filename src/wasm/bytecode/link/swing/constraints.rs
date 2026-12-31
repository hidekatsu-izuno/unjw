use super::*;
use crate::java::classfile::swing::spring::*;
use unjw_swing::spring::Edge;
const AWT: &str = "java/awt/Component";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let key = m.name.as_str();
    let desc = m.descriptor.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    macro_rules! virtual_fn {
        ($ty:expr,$name:expr,$desc:expr) => {
            l.virtual_call(class, &method($ty, $name, $desc), false)?.0
        };
    }
    macro_rules! static_fn {
        ($ty:expr,$name:expr,$desc:expr) => {
            l.call(class, &method($ty, $name, $desc), false)?
        };
    }
    if key == "mapBaseline" {
        let id = l.allocate(class, BASELINE_MAP)?;
        locals.push(PAYLOAD);
        c.extend([l.new_object(id), LocalSet(3)]);
        for (i, (k, d)) in [
            ("spring", SPRING_TYPE),
            ("component", CHILD_TYPE),
            ("inverse", "Z"),
        ]
        .into_iter()
        .enumerate()
        {
            c.extend([
                LocalGet(3),
                cast(id),
                LocalGet(i as u32),
                store(id, slot(l, class, m, BASELINE_MAP, k, d)?),
            ]);
        }
        c.extend([LocalGet(3), End]);
        return Ok(Body::new(locals, c));
    }
    nonnull(0, l, &mut c);
    if m.class == BASELINE_MAP {
        for (k, d) in [
            ("component", CHILD_TYPE),
            ("spring", SPRING_TYPE),
            ("inverse", "Z"),
        ] {
            field(class, slot(l, class, m, BASELINE_MAP, k, d)?, 0, &mut c);
        }
        let q = QUERIES.iter().position(|s| *s == key).unwrap_or(4);
        c.extend([
            I32Const(q as i32),
            if q == 4 { LocalGet(1) } else { I32Const(0) },
        ]);
        for k in ["width", "height"] {
            c.push(I32Const(
                slot(l, class, m, "java/awt/Dimension", k, "I")? as i32
            ));
        }
        for (ty, k, d) in [
            (SPRING, QUERIES[q.min(3)], "()I"),
            (SPRING, "setValue", "(I)V"),
            (AWT, "getPreferredSize", "()Ljava/awt/Dimension;"),
            (AWT, "getBaseline", "(II)I"),
            (
                AWT,
                "getBaselineResizeBehavior",
                "()Ljava/awt/Component$BaselineResizeBehavior;",
            ),
            ("java/lang/Enum", "ordinal", "()I"),
        ] {
            c.push(RefFunc(virtual_fn!(ty, k, d)));
        }
        c.push(Call(l.import(Import::SwingBaselineMap)));
        if q == 4 {
            c.push(Drop);
        }
        c.push(End);
        return Ok(Body::new(locals, c));
    }
    let edges = slot(l, class, m, CONSTRAINTS, "edges", SPRINGS)?;
    let order = slot(l, class, m, CONSTRAINTS, "history", "[I")?;
    let component = slot(l, class, m, CONSTRAINTS, "component", CHILD_TYPE)?;
    let array = l.classes.load(SPRINGS)?;
    let ints = l.classes.load("[I")?;
    if key == "<init>" {
        for (idx, ty, n) in [(edges, array, 9), (order, ints, 4)] {
            c.extend([
                LocalGet(0),
                cast(class),
                I32Const(n),
                l.new_array(ty),
                store(class, idx),
            ]);
        }
        let with_component = desc == DEFAULTS;
        if with_component {
            nonnull(1, l, &mut c);
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet(1),
                store(class, component),
            ]);
        }
        let count = if with_component {
            4
        } else {
            l.signature(desc)?.params.len()
        };
        for (i, (setter, getter)) in [
            ("setX", "getX"),
            ("setY", "getY"),
            ("setWidth", "width"),
            ("setHeight", "height"),
        ]
        .into_iter()
        .take(count)
        .enumerate()
        {
            c.push(LocalGet(0));
            if with_component {
                c.push(LocalGet(1));
                if i < 2 {
                    c.extend([
                        Call(virtual_fn!(AWT, getter, "()I")),
                        Call(static_fn!(SPRING, "constant", "(I)Ljavax/swing/Spring;")),
                    ]);
                } else {
                    c.push(Call(static_fn!(
                        SPRING,
                        getter,
                        "(Ljava/awt/Component;)Ljavax/swing/Spring;"
                    )));
                }
            } else {
                c.push(LocalGet(i as u32 + 1));
            }
            c.push(Call(virtual_fn!(
                CONSTRAINTS,
                setter,
                "(Ljavax/swing/Spring;)V"
            )));
        }
    } else {
        let op = if key == "applyDefaults" {
            2
        } else {
            i32::from(key.starts_with("set"))
        };
        if op == 2 {
            field(class, component, 0, &mut c);
            c.extend([
                RefIsNull,
                If(BlockType::Empty),
                LocalGet(0),
                cast(class),
                LocalGet(1),
                store(class, component),
                End,
            ]);
        }
        field(class, edges, 0, &mut c);
        c.push(cast(array));
        field(class, order, 0, &mut c);
        c.push(cast(ints));
        field(class, component, 0, &mut c);
        let edge = match key {
            "setX" | "getX" => Edge::West,
            "setY" | "getY" => Edge::North,
            "setWidth" | "getWidth" => Edge::Width,
            _ => Edge::Height,
        };
        c.extend([I32Const(op), I32Const(edge as i32)]);
        let named = key.ends_with("Constraint");
        if named {
            nonnull(1, l, &mut c);
            c.extend([
                LocalGet(1),
                Call(virtual_fn!("java/lang/String", "toCharArray", "()[C")),
            ]);
        } else {
            c.push(RefNull(NULL_REF));
        }
        c.push(if op == 1 {
            LocalGet(if named { 2 } else { 1 })
        } else {
            RefNull(NULL_REF)
        });
        for (k, d) in [
            ("constant", "(I)Ljavax/swing/Spring;"),
            ("width", "(Ljava/awt/Component;)Ljavax/swing/Spring;"),
            ("height", "(Ljava/awt/Component;)Ljavax/swing/Spring;"),
            (
                "sum",
                "(Ljavax/swing/Spring;Ljavax/swing/Spring;)Ljavax/swing/Spring;",
            ),
            ("minus", "(Ljavax/swing/Spring;)Ljavax/swing/Spring;"),
            ("scale", "(Ljavax/swing/Spring;F)Ljavax/swing/Spring;"),
        ] {
            c.push(RefFunc(static_fn!(SPRING, k, d)));
        }
        c.extend([
            RefFunc(static_fn!(CONSTRAINTS, "mapBaseline", MAP_FACTORY)),
            Call(l.import(Import::SwingConstraints)),
        ]);
        if op != 0 {
            c.push(Drop);
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
