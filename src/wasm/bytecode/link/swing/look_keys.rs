use super::*;
use crate::java::classfile::swing::{
    action::STROKE,
    laf::{GET_TEXT, LAF, METAL},
    look_keys::{ARRAY, BINDING, CTOR, LOAD},
    maps::{INPUT, MAP_INIT},
};
const EMPTY: BlockType = BlockType::Empty;
const STR: &str = "java/lang/String";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut locals = vec![];
    let mut c = vec![];
    let key = m.name.as_str();
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! init{($t:expr,$d:expr,$n:expr $(,$v:expr)*)=>{{
 let ty=l.allocate(class,$t)?;
 let ctor=l.construct(class,&method($t,"<init>",$d),ty,ty)?.context("look and feel dependency")?;
 c.extend([l.new_object(ty),LocalTee($n),$($v,)*Call(ctor)]);
 }};}
    match key {
        "<init>" => {
            nonnull(0, l, &mut c);
            for (i, k, d) in [
                (1, "key", "Ljavax/swing/KeyStroke;"),
                (2, "actionName", "Ljava/lang/String;"),
            ] {
                c.extend([
                    LocalGet(0),
                    cast(class),
                    LocalGet(i),
                    store(class, slot(l, class, m, BINDING, k, d)?),
                ]);
            }
        }
        "getSupportsWindowDecorations" => {
            nonnull(0, l, &mut c);
            c.push(I32Const(i32::from(m.class == METAL)));
        }
        "toString" => {
            nonnull(0, l, &mut c);
            let cat = call!(STR, "concat", "(Ljava/lang/String;)Ljava/lang/String;");
            c.extend([
                lit!("["),
                LocalGet(0),
                call!(LAF, "getDescription", GET_TEXT),
                cat.clone(),
                lit!(" - "),
                cat.clone(),
                LocalGet(0),
                call!("java/lang/Object", "getClass", "()Ljava/lang/Class;"),
                call!("java/lang/Class", "getName", GET_TEXT),
                cat.clone(),
                lit!("]"),
                cat,
            ]);
        }
        "provideErrorFeedback" => {
            nonnull(0, l, &mut c);
            c.extend([
                LocalGet(1),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                Call(l.call(
                    class,
                    &method(
                        "java/awt/Toolkit",
                        "getDefaultToolkit",
                        "()Ljava/awt/Toolkit;",
                    ),
                    false,
                )?),
                Else,
                LocalGet(1),
                call!("java/awt/Component", "getToolkit", "()Ljava/awt/Toolkit;"),
                End,
                call!("java/awt/Toolkit", "beep", "()V"),
            ]);
        }
        "getDesktopPropertyValue" => {
            let toolkit = "java/awt/Toolkit";
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([
                Call(l.call(
                    class,
                    &method(toolkit, "getDefaultToolkit", "()Ljava/awt/Toolkit;"),
                    false,
                )?),
                LocalGet(0),
                call!(
                    toolkit,
                    "getDesktopProperty",
                    "(Ljava/lang/String;)Ljava/lang/Object;"
                ),
                LocalTee(2),
                RefIsNull,
                If(EMPTY),
                LocalGet(1),
                Return,
                End,
            ]);
            for (ty, resource) in [
                ("java/awt/Color", "javax/swing/plaf/ColorUIResource"),
                ("java/awt/Font", "javax/swing/plaf/FontUIResource"),
            ] {
                c.extend([
                    LocalGet(2),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(ty)?)),
                    If(EMPTY),
                ]);
                init!(resource, &format!("(L{ty};)V"), 3, LocalGet(2));
                c.extend([LocalGet(3), Return, End]);
            }
            c.push(LocalGet(2));
        }
        "makeInputMap" | "makeComponentInputMap" => {
            let component = key == "makeComponentInputMap";
            let map = if component { 2 } else { 1 };
            locals.push(PAYLOAD);
            if component {
                init!(
                    "javax/swing/plaf/ComponentInputMapUIResource",
                    MAP_INIT,
                    map,
                    LocalGet(0)
                );
            } else {
                init!("javax/swing/plaf/InputMapUIResource", "()V", map);
            }
            c.extend([
                LocalGet(map),
                LocalGet(map - 1),
                Call(l.call(class, &method(LAF, "loadKeyBindings", LOAD), false)?),
                LocalGet(map),
            ]);
        }
        "makeKeyBindings" | "loadKeyBindings" => {
            let make = key == "makeKeyBindings";
            let items = if make { 0 } else { 1 };
            let array = l.classes.load(ARRAY)?;
            if make {
                locals.push(PAYLOAD);
                nonnull(0, l, &mut c);
            } else {
                c.extend([LocalGet(1), RefIsNull, If(EMPTY), Return, End]);
            }
            locals.extend([ValType::I32, ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD]);
            let reflect = "java/lang/reflect/Array";
            let get = l.call(
                class,
                &method(reflect, "get", "(Ljava/lang/Object;I)Ljava/lang/Object;"),
                false,
            )?;
            c.extend([
                LocalGet(items),
                Call(l.call(
                    class,
                    &method(reflect, "getLength", "(Ljava/lang/Object;)I"),
                    false,
                )?),
                LocalSet(2),
            ]);
            if make {
                c.extend([
                    LocalGet(2),
                    I32Const(1),
                    I32ShrU,
                    LocalTee(2),
                    l.new_array(array),
                    LocalSet(1),
                    LocalGet(2),
                    I32Const(1),
                    I32Shl,
                    LocalSet(2),
                ]);
            }
            c.extend([
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(3),
                LocalGet(2),
                I32GeS,
                BrIf(1),
                LocalGet(items),
                LocalGet(3),
                Call(get),
                LocalTee(4),
                RefTestNonNull(HeapType::Concrete(l.classes.load(STROKE)?)),
                I32Eqz,
                If(EMPTY),
                LocalGet(4),
            ]);
            let string = l.classes.load(STR)?;
            l.checked_cast(string, 4, &mut c);
            c.extend([
                Call(l.call(
                    class,
                    &method(
                        STROKE,
                        "getKeyStroke",
                        "(Ljava/lang/String;)Ljavax/swing/KeyStroke;",
                    ),
                    false,
                )?),
                LocalSet(4),
                End,
                LocalGet(items),
                LocalGet(3),
                I32Const(1),
                I32Add,
                Call(get),
            ]);
            if make {
                l.checked_cast(string, 5, &mut c);
            }
            c.push(LocalSet(5));
            if make {
                init!(BINDING, CTOR, 6, LocalGet(4), LocalGet(5));
                c.extend([
                    LocalGet(1),
                    cast(array),
                    LocalGet(3),
                    I32Const(1),
                    I32ShrU,
                    LocalGet(6),
                    ArraySet(array),
                ]);
            } else {
                c.extend([
                    LocalGet(0),
                    LocalGet(4),
                    LocalGet(5),
                    call!(INPUT, "put", "(Ljavax/swing/KeyStroke;Ljava/lang/Object;)V"),
                ]);
            }
            c.extend([
                LocalGet(3),
                I32Const(2),
                I32Add,
                LocalSet(3),
                Br(0),
                End,
                End,
            ]);
            if make {
                c.push(LocalGet(1));
            }
        }
        _ => unreachable!(),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
