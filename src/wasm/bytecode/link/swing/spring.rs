//! Keep operands and cached values on the guest object so applications can
//! share springs and supply their own Spring and Component implementations.
use super::*;
use crate::java::classfile::swing::spring::*;
const OBJ: &str = "Ljava/lang/Object;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let owner = m.class.as_str();
    if matches!(owner, LAYOUT | PROXY) {
        return super::spring_layout::bind(l, class, m);
    }
    if matches!(owner, CONSTRAINTS | BASELINE_MAP) {
        return super::constraints::bind(l, class, m);
    }
    let key = m.name.as_str();
    let array = l.classes.load("[I")?;
    if owner == SPRING {
        if key == "<init>" {
            return Ok(Body::new(locals, vec![End]));
        }
        let ty = match key {
            "width" => WIDTH,
            "height" => HEIGHT,
            "constant" => STATIC_SPRING,
            "scale" => SCALE,
            "minus" => NEGATIVE,
            "sum" => SUM,
            "max" => MAXIMUM,
            _ => unreachable!(),
        };
        if matches!(ty, WIDTH | HEIGHT | SCALE) {
            c.extend([LocalGet(0), RefIsNull, If(BlockType::Empty)]);
            let msg = Call(
                l.string_literal(
                    &"Argument must not be null"
                        .encode_utf16()
                        .collect::<Vec<_>>(),
                )
                .1,
            );
            exceptions::throw_new_with_message(
                l.exception(Builtin::NullPointerException),
                msg,
                &mut c,
            );
            c.push(End);
        }
        let next = l.signature(&m.descriptor)?.params.len() as u32;
        let id = l.allocate(class, ty)?;
        locals.extend([PAYLOAD, PAYLOAD]);
        c.extend([
            l.new_object(id),
            LocalSet(next),
            I32Const(7),
            l.new_array(array),
            LocalSet(next + 1),
        ]);
        for i in 0..if ty == STATIC_SPRING { 7 } else { 4 } {
            let value = if i < 4 {
                I32Const(unjw_swing::spring::UNSET)
            } else {
                LocalGet(if next == 1 { 0 } else { i as u32 - 4 })
            };
            c.extend([
                LocalGet(next + 1),
                cast(array),
                I32Const(i),
                value,
                ArraySet(array),
            ]);
        }
        let mut put = |name, desc, local| -> Result<()> {
            c.extend([
                LocalGet(next),
                cast(id),
                LocalGet(local),
                store(id, slot(l, class, m, ty, name, desc)?),
            ]);
            Ok(())
        };
        put("values", "[I", next + 1)?;
        if ty != STATIC_SPRING {
            put("first", OBJ, 0)?;
        }
        if matches!(ty, SUM | MAXIMUM) {
            put("second", OBJ, 1)?;
        }
        if ty == SCALE {
            put("factor", "F", 1)?;
        }
        c.push(LocalGet(next));
    } else {
        nonnull(0, l, &mut c);
        let values = slot(l, class, m, owner, "values", "[I")?;
        if key == "toString" {
            let fixed = owner == STATIC_SPRING;
            let concat = l
                .virtual_call(
                    class,
                    &method(
                        "java/lang/String",
                        "concat",
                        "(Ljava/lang/String;)Ljava/lang/String;",
                    ),
                    false,
                )?
                .0;
            let value = l.call(
                class,
                &method(
                    "java/lang/String",
                    "valueOf",
                    if fixed {
                        "(I)Ljava/lang/String;"
                    } else {
                        "(Ljava/lang/Object;)Ljava/lang/String;"
                    },
                ),
                false,
            )?;
            let mut literal =
                |s: &str| Call(l.string_literal(&s.encode_utf16().collect::<Vec<_>>()).1);
            c.push(literal(if fixed {
                "StaticSpring ["
            } else {
                "CompoundSpring of "
            }));
            let sep = literal(if fixed { ", " } else { " and " });
            let end = literal("]");
            for i in 0..if fixed { 3 } else { 2 } {
                if i > 0 {
                    c.extend([sep.clone(), Call(concat)])
                }
                if fixed {
                    field(class, values, 0, &mut c);
                    c.extend([cast(array), I32Const(i + 4), ArrayGet(array)]);
                } else {
                    field(
                        class,
                        slot(
                            l,
                            class,
                            m,
                            owner,
                            if i == 0 { "first" } else { "second" },
                            OBJ,
                        )?,
                        0,
                        &mut c,
                    );
                }
                c.extend([Call(value), Call(concat)]);
            }
            if fixed {
                c.extend([end, Call(concat)]);
            }
        } else {
            field(class, values, 0, &mut c);
            c.push(cast(array));
            for name in ["first", "second"] {
                field(class, slot(l, class, m, owner, name, OBJ)?, 0, &mut c);
            }
            c.push(I32Const(
                TYPES.iter().position(|ty| *ty == owner).unwrap() as i32
            ));
            field(class, slot(l, class, m, owner, "factor", "F")?, 0, &mut c);
            let axis = slot(
                l,
                class,
                m,
                "java/awt/Dimension",
                if owner == HEIGHT { "height" } else { "width" },
                "I",
            )?;
            let query = QUERIES.iter().position(|q| *q == key).unwrap_or(4);
            c.extend([
                I32Const(axis as i32),
                I32Const(query as i32),
                if query == 4 { LocalGet(1) } else { I32Const(0) },
            ]);
            for q in QUERIES {
                c.push(RefFunc(
                    l.virtual_call(class, &method(SPRING, q, "()I"), false)?.0,
                ));
            }
            c.push(RefFunc(
                l.virtual_call(class, &method(SPRING, "setValue", "(I)V"), false)?
                    .0,
            ));
            for q in ["getMinimumSize", "getPreferredSize", "getMaximumSize"] {
                c.push(RefFunc(
                    l.virtual_call(
                        class,
                        &method("java/awt/Component", q, "()Ljava/awt/Dimension;"),
                        false,
                    )?
                    .0,
                ));
            }
            c.push(Call(l.import(Import::SwingSpring)));
            if query == 4 {
                c.push(Drop);
            }
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
