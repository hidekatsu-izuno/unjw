//! The mutable destination overloads must consult application geometry overrides.
use super::*;
use crate::java::classfile::swing::component::COMPONENT;
const AWT: &str = "java/awt/Component";
const EMPTY: BlockType = BlockType::Empty;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let name = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! invoke {
        ($owner:expr,$key:expr,$desc:expr) => {
            Call(
                l.virtual_call(class, &method($owner, $key, $desc), false)?
                    .0,
            )
        };
    }
    macro_rules! parent {
        ($key:expr,$desc:expr) => {
            Call(l.special_call(class, &method(AWT, $key, $desc), false)?.0)
        };
    }
    match name {
        "getWidth" | "getHeight" | "getX" | "getY" => c.extend([LocalGet(0), parent!(name, "()I")]),
        "setPreferredSize" | "setMaximumSize" | "setMinimumSize" => {
            c.extend([LocalGet(0), LocalGet(1), parent!(name, &m.descriptor)])
        }
        "isLightweightComponent" => c.extend([LocalGet(0), invoke!(AWT, "isLightweight", "()Z")]),
        "getTopLevelAncestor" => {
            c.push(Loop(EMPTY));
            for ty in ["java/awt/Window", "java/applet/Applet"] {
                c.extend([
                    LocalGet(0),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(ty)?)),
                    If(EMPTY),
                    LocalGet(0),
                    Return,
                    End,
                ]);
            }
            c.extend([
                LocalGet(0),
                invoke!(AWT, "getParent", "()Ljava/awt/Container;"),
                LocalTee(0),
                RefIsNull,
                I32Eqz,
                BrIf(0),
                End,
                RefNull(NULL_REF),
            ]);
        }
        "getBounds" | "getLocation" | "getSize" => {
            let (ty, setter, coordinates): (&str, &str, &[&str]) = match name {
                "getLocation" => ("java/awt/Point", "setLocation", &["getX", "getY"]),
                "getSize" => ("java/awt/Dimension", "setSize", &["getWidth", "getHeight"]),
                _ => (
                    "java/awt/Rectangle",
                    "setBounds",
                    &["getX", "getY", "getWidth", "getHeight"],
                ),
            };
            let desc = if coordinates.len() == 2 {
                "(II)V"
            } else {
                "(IIII)V"
            };
            let id = l.allocate(class, ty)?;
            let init = l
                .construct(class, &method(ty, "<init>", desc), id, id)?
                .context("bounds constructor")?;
            c.extend([
                LocalGet(1),
                RefIsNull,
                If(EMPTY),
                l.new_object(id),
                LocalTee(1),
            ]);
            for &key in coordinates {
                c.extend([LocalGet(0), invoke!(COMPONENT, key, "()I")]);
            }
            c.extend([Call(init), Else, LocalGet(1)]);
            for &key in coordinates {
                c.extend([LocalGet(0), invoke!(COMPONENT, key, "()I")]);
            }
            c.extend([invoke!(ty, setter, desc), End, LocalGet(1)]);
        }
        _ => {
            let axis = &name[name.len() - 1..];
            let prop = format!("alignment{axis}");
            let index = slot(l, class, m, COMPONENT, &prop, "F")?;
            let set = slot(
                l,
                class,
                m,
                COMPONENT,
                &format!("isAlignment{axis}Set"),
                "Z",
            )?;
            if name.starts_with("get") {
                field(class, set, 0, &mut c);
                c.push(If(BlockType::Result(ValType::F32)));
                field(class, index, 0, &mut c);
                c.extend([Else, LocalGet(0), parent!(name, "()F"), End]);
            } else {
                locals.push(ValType::F32);
                c.extend([
                    LocalGet(0),
                    invoke!(COMPONENT, &format!("getAlignment{axis}"), "()F"),
                    LocalSet(2),
                    LocalGet(0),
                    cast(class),
                    LocalGet(1),
                    Call(l.import(Import::SwingAlignment)),
                    LocalTee(1),
                    store(class, index),
                    LocalGet(0),
                    cast(class),
                    I32Const(1),
                    store(class, set),
                    LocalGet(0),
                    Call(l.string_literal(&prop.encode_utf16().collect::<Vec<_>>()).1),
                    LocalGet(2),
                    LocalGet(1),
                    invoke!(AWT, "firePropertyChange", "(Ljava/lang/String;FF)V"),
                ]);
            }
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
