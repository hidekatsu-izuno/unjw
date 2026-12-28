use super::*;
pub(super) const CHANGE: &str = "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V";
const EVT: &str = "(Ljava/beans/PropertyChangeEvent;)V";
pub(super) fn emit<R: Read + Seek>(
    m: Method,
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let Method(k, n, d, _) = m;
    if k == VetoableChangeSupport {
        return veto(class, n, d, l, c);
    }
    let pcs = contract("java/beans/PropertyChangeSupport");
    match n {
        "<init>" => {
            set(class, 0, W::LocalGet(0), c);
            if d != "()V" {
                c.extend([
                    W::LocalGet(1),
                    W::RefIsNull,
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                ]);
                set(class, 0, W::LocalGet(1), c);
                c.push(W::End)
            }
            let tmp = if d == "()V" { 1 } else { 2 };
            for (slot, kind) in [(1, pcs), (2, bean(VetoableChangeSupport))] {
                let (t, init) = collections::constructor(class, kind, "(Ljava/lang/Object;)V", l)?;
                c.extend([W::StructNewDefault(t), W::LocalTee(tmp)]);
                field(class, 0, 0, c);
                c.push(W::Call(init));
                set(class, slot, W::LocalGet(tmp), c);
            }
            return Ok(vec![PAYLOAD]);
        }
        "getBeanContextChildPeer" => field(class, PEER, 0, c),
        "getBeanContext" => field(class, CONTEXT, 0, c),
        "isDelegated" => {
            field(class, PEER, 0, c);
            c.extend([W::LocalGet(0), W::RefEq, W::I32Eqz])
        }
        "validatePendingSetBeanContext" => c.push(W::I32Const(1)),
        "setBeanContext" => {
            field(class, CONTEXT, 0, c);
            c.extend([
                W::LocalTee(2),
                W::LocalGet(1),
                W::RefEq,
                W::If(BlockType::Empty),
                W::Return,
                W::End,
            ]);
            field(class, 4, 0, c);
            c.extend([W::I32Eqz, W::If(BlockType::Empty)]);
            set(class, 4, W::I32Const(1), c);
            c.extend([
                W::LocalGet(0),
                W::LocalGet(1),
                call(
                    bean(k),
                    "validatePendingSetBeanContext",
                    "(Ljava/beans/beancontext/BeanContext;)Z",
                    l,
                )?,
                W::I32Eqz,
                W::If(BlockType::Empty),
            ]);
            let err = contract("java/beans/PropertyVetoException");
            let (t, new) = collections::constructor(
                class,
                err,
                "(Ljava/lang/String;Ljava/beans/PropertyChangeEvent;)V",
                l,
            )?;
            c.extend([
                W::StructNewDefault(t),
                W::LocalTee(3),
                literal("setBeanContext rejected", l),
                NIL,
                W::Call(new),
                W::LocalGet(3),
                W::Throw(exceptions::TAG),
                W::End,
            ]);
            c.extend([
                W::LocalGet(0),
                literal("beanContext", l),
                W::LocalGet(2),
                W::LocalGet(1),
                call(bean(k), "fireVetoableChange", CHANGE, l)?,
                W::End,
            ]);
            c.extend([
                W::LocalGet(2),
                W::RefIsNull,
                W::I32Eqz,
                W::If(BlockType::Empty),
                W::LocalGet(0),
                call(bean(k), "releaseBeanContextResources", "()V", l)?,
                W::End,
            ]);
            set(class, CONTEXT, W::LocalGet(1), c);
            set(class, 4, W::I32Const(0), c);
            // A beanContext listener can immediately request inherited services.
            // Make the new context usable before publishing the change.
            c.extend([
                W::LocalGet(1),
                W::RefIsNull,
                W::I32Eqz,
                W::If(BlockType::Empty),
                W::LocalGet(0),
                call(bean(k), "initializeBeanContextResources", "()V", l)?,
                W::End,
                W::LocalGet(0),
                literal("beanContext", l),
                W::LocalGet(2),
                W::LocalGet(1),
                call(bean(k), "firePropertyChange", CHANGE, l)?,
            ]);
            return Ok(vec![PAYLOAD, PAYLOAD]);
        }
        "serviceAvailable"
        | "serviceRevoked"
        | "releaseBeanContextResources"
        | "initializeBeanContextResources" => {}
        _ => {
            let veto = n.contains("Vetoable");
            field(class, if veto { 2 } else { 1 }, 0, c);
            c.extend([W::LocalGet(1), W::LocalGet(2)]);
            if n.starts_with("fire") {
                c.push(W::LocalGet(3))
            }
            c.push(call(
                if veto {
                    bean(VetoableChangeSupport)
                } else {
                    pcs
                },
                n,
                d,
                l,
            )?)
        }
    }
    Ok(vec![])
}
fn veto<R: Read + Seek>(
    class: u32,
    n: &str,
    d: &str,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    if n == "<init>" {
        nonnull(1, l, c);
        set(class, 0, W::LocalGet(1), c);
        init_slot(class, 1, Builtin::Collections(Coll::HashMap), 2, l, c)?;
        return Ok(vec![PAYLOAD]);
    }
    let event = contract("java/beans/PropertyChangeEvent");
    let named = d.starts_with("(Ljava/lang/String;");
    let (key, tmp) = if n == "fireVetoableChange" {
        if d != EVT {
            let (t, init) = collections::constructor(
                class,
                event,
                "(Ljava/lang/Object;Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V",
                l,
            )?;
            c.extend([W::StructNewDefault(t), W::LocalTee(4)]);
            field(class, 0, 0, c);
            c.push(W::LocalGet(1));
            for i in [2, 3] {
                c.push(W::LocalGet(i));
                if let Some(p) = super::super::boxing::Primitive::of(d.as_bytes()[19]) {
                    c.push(W::Call(static_call(
                        class,
                        Builtin::Wrapper(p),
                        "valueOf",
                        &p.factory_descriptor(),
                        l,
                    )?))
                }
            }
            c.extend([
                W::Call(init),
                W::LocalGet(0),
                W::LocalGet(4),
                call(bean(VetoableChangeSupport), n, EVT, l)?,
            ]);
            return Ok(vec![PAYLOAD]);
        }
        for named in [false, true] {
            field(class, 1, 0, c);
            if named {
                c.extend([
                    W::LocalGet(1),
                    call(event, "getPropertyName", "()Ljava/lang/String;", l)?,
                    W::LocalTee(4),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                    W::Return,
                    W::End,
                    W::LocalGet(4),
                ])
            } else {
                c.push(NIL)
            }
            c.extend([
                call(MAP, "get", GET, l)?,
                W::LocalTee(2),
                W::RefIsNull,
                W::I32Eqz,
                W::If(BlockType::Empty),
            ]);
            for_listener(
                2,
                3,
                bean(VetoableChangeListener),
                "vetoableChange",
                EVT,
                1,
                l,
                c,
            )?;
            c.push(W::End);
        }
        return Ok(vec![PAYLOAD; 3]);
    } else {
        (
            if named { W::LocalGet(1) } else { NIL },
            1 + named as u32 + (n.starts_with("add") || n.starts_with("remove")) as u32,
        )
    };
    field(class, 1, 0, c);
    c.extend([
        key.clone(),
        call(MAP, "get", GET, l)?,
        W::LocalTee(tmp),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    let (t, init) = collections::constructor(class, LIST, "()V", l)?;
    c.extend([W::StructNewDefault(t), W::LocalTee(tmp), W::Call(init)]);
    field(class, 1, 0, c);
    c.extend([
        key,
        W::LocalGet(tmp),
        call(MAP, "put", PUT, l)?,
        W::Drop,
        W::End,
        W::LocalGet(tmp),
    ]);
    if n.starts_with("get") {
        let a = l.classes.load("[Ljava/beans/VetoableChangeListener;")?;
        c.extend([
            W::I32Const(0),
            l.new_array(a),
            call(
                LIST,
                "toArray",
                "([Ljava/lang/Object;)[Ljava/lang/Object;",
                l,
            )?,
        ])
    } else if n == "hasListeners" {
        c.extend([call(LIST, "isEmpty", "()Z", l)?, W::I32Eqz])
    } else {
        c.extend([
            W::LocalGet(tmp - 1),
            call(
                LIST,
                if n.starts_with("add") {
                    "add"
                } else {
                    "remove"
                },
                HAS,
                l,
            )?,
            W::Drop,
        ])
    }
    Ok(vec![PAYLOAD])
}
