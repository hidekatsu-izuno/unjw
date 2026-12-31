//! Delegate typed setter calls back to the application. Ownership and the
//! supported property set come from the Rust look-and-feel implementation.
use super::*;
use crate::java::classfile::swing::component::COMPONENT;
use unjw_swing::defaults::properties::{Kind, PROPERTIES, setter_bits};

const EMPTY: BlockType = BlockType::Empty;
const FLAGS: &str = "explicitUIProperties";
const KEYS: &str = "(ILjava/util/Set;)V";

pub(super) fn mark<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let bits = setter_bits(&m.class, &m.name, &m.descriptor);
    if bits == 0 {
        return Ok(());
    }
    let index = slot(l, class, m, COMPONENT, FLAGS, "I")?;
    c.extend([LocalGet(0), cast(class)]);
    field(class, index, 0, c);
    if m.name == "setFocusTraversalKeys" {
        for (i, p) in PROPERTIES.iter().enumerate() {
            if let Kind::Focus(mode) = p.kind {
                c.extend([
                    LocalGet(1),
                    I32Const(mode),
                    I32Eq,
                    I32Const(i as i32),
                    I32Shl,
                    I32Or,
                ]);
            }
        }
    } else {
        c.extend([I32Const(bits), I32Or]);
    }
    c.push(store(class, index));
    Ok(())
}

pub(super) fn release<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    c: &mut Vec<W<'static>>,
    owner: &str,
    key: &str,
    desc: &str,
) -> Result<()> {
    let bits = setter_bits(owner, key, desc);
    let index = slot(l, class, m, COMPONENT, FLAGS, "I")?;
    c.extend([LocalGet(0), cast(class)]);
    field(class, index, 0, c);
    c.extend([I32Const(!bits), I32And, store(class, index)]);
    Ok(())
}

pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    nonnull(0, l, &mut c);
    if m.name == "setFocusTraversalKeys" {
        mark(l, class, m, &mut c)?;
        c.extend([
            LocalGet(0),
            LocalGet(1),
            LocalGet(2),
            Call(
                l.special_call(
                    class,
                    &method("java/awt/Container", "setFocusTraversalKeys", KEYS),
                    false,
                )?
                .0,
            ),
            End,
        ]);
        return Ok(Body::new(vec![], c));
    }
    nonnull(1, l, &mut c);
    let component = l.classes.load(COMPONENT)?;
    let flags = slot(l, class, m, COMPONENT, FLAGS, "I")?;
    c.extend([
        LocalGet(1),
        Call(
            l.virtual_call(
                class,
                &method("java/lang/String", "toCharArray", "()[C"),
                false,
            )?
            .0,
        ),
        cast(l.classes.load("[C")?),
    ]);
    field(component, flags, 0, &mut c);
    c.push(I32Const(0));
    for (i, property) in PROPERTIES.iter().enumerate() {
        c.extend([
            LocalGet(0),
            RefTestNonNull(HeapType::Concrete(l.classes.load(property.owner)?)),
            I32Const(i as i32),
            I32Shl,
            I32Or,
        ]);
    }
    c.extend([
        Call(l.import(Import::SwingInstallProperty)),
        LocalTee(3),
        I32Const(-1),
        I32Eq,
        If(EMPTY),
    ]);
    let concat = Call(
        l.virtual_call(
            class,
            &method(
                "java/lang/String",
                "concat",
                "(Ljava/lang/String;)Ljava/lang/String;",
            ),
            false,
        )?
        .0,
    );
    let prefix = Call(
        l.string_literal(&"property \"".encode_utf16().collect::<Vec<_>>())
            .1,
    );
    let suffix = Call(
        l.string_literal(
            &"\" cannot be set using this method"
                .encode_utf16()
                .collect::<Vec<_>>(),
        )
        .1,
    );
    c.extend([
        prefix,
        LocalGet(1),
        concat.clone(),
        suffix,
        concat,
        LocalSet(4),
    ]);
    exceptions::throw_new_with_message(
        l.exception(Builtin::IllegalArgumentException),
        LocalGet(4),
        &mut c,
    );
    c.push(End);
    for (i, property) in PROPERTIES.iter().enumerate() {
        c.extend([LocalGet(3), I32Const(1 << i), I32Eq, If(EMPTY), LocalGet(0)]);
        if let Kind::Focus(mode) = property.kind {
            c.extend([I32Const(mode), LocalGet(2)]);
            let set = l.classes.load("java/util/Set")?;
            l.checked_cast(set, 4, &mut c);
        } else {
            let (ty, k, d) = match property.kind {
                Kind::Boolean => ("java/lang/Boolean", "booleanValue", "()Z"),
                Kind::Character => ("java/lang/Character", "charValue", "()C"),
                Kind::Number => ("java/lang/Number", "intValue", "()I"),
                Kind::Focus(_) => unreachable!(),
            };
            c.push(LocalGet(2));
            let ty_id = l.classes.load(ty)?;
            l.checked_cast(ty_id, 4, &mut c);
            c.push(Call(l.virtual_call(class, &method(ty, k, d), false)?.0));
        }
        c.extend([
            Call(
                l.virtual_call(
                    class,
                    &method(property.owner, &property.setter(), property.descriptor()),
                    false,
                )?
                .0,
            ),
            LocalGet(0),
            cast(component),
        ]);
        field(component, flags, 0, &mut c);
        c.extend([
            I32Const(!(1 << i)),
            I32And,
            store(component, flags),
            Return,
            End,
        ]);
    }
    c.push(End);
    Ok(Body::new(vec![ValType::I32, PAYLOAD], c))
}
