//! Marshal map snapshots and virtual parent lookups. The shared Rust ArrayTable
//! keeps keys and actions rooted in the application's heap.
use super::*;
use crate::java::classfile::swing::{action::ARRAY, maps::*};
const EMPTY: BlockType = BlockType::Empty;
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    owner: &str,
) -> Result<Body> {
    let mut c = vec![];
    nonnull(0, l, &mut c);
    let name = m.name.as_str();
    let input = owner != ACTION_MAP;
    let base = if input { INPUT } else { ACTION_MAP };
    let parent_type = format!("L{base};");
    let next = l.signature(&m.descriptor)?.params.len() as u32 + 1;
    let mut locals = vec![];
    macro_rules! invoke {
        ($ty:expr,$name:expr,$desc:expr) => {
            Call(l.virtual_call(class, &method($ty, $name, $desc), false)?.0)
        };
    }
    let get_parent = || format!("(){parent_type}");

    match name {
        "<init>" if owner != m.class => {
            let sup = l.classes.load(owner)?;
            if let Some(init) =
                l.construct(class, &method(owner, name, &m.descriptor), sup, class)?
            {
                c.extend((0..next).map(LocalGet));
                c.push(Call(init));
            }
        }
        "<init>" | "getComponent" if owner == COMPONENT_MAP => {
            let component = slot(l, class, m, owner, "component", COMPONENT_TYPE)?;
            if name == "getComponent" {
                field(class, component, 0, &mut c)
            } else {
                c.extend([LocalGet(1), RefIsNull, If(EMPTY)]);
                throw(Builtin::IllegalArgumentException, l, &mut c);
                c.extend([
                    End,
                    LocalGet(0),
                    cast(class),
                    LocalGet(1),
                    store(class, component),
                ]);
            }
        }
        "<init>" => {}
        "getParent" => field(
            class,
            slot(l, class, m, base, "parent", &parent_type)?,
            0,
            &mut c,
        ),
        "setParent" => {
            if owner == COMPONENT_MAP {
                let ty = l.classes.load(COMPONENT_MAP)?;
                let component =
                    invoke!(COMPONENT_MAP, "getComponent", "()Ljavax/swing/JComponent;");
                c.extend([
                    LocalGet(0),
                    invoke!(INPUT, "getParent", &get_parent()),
                    LocalGet(1),
                    RefEq,
                    If(EMPTY),
                    Return,
                    End,
                    LocalGet(1),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(1),
                    RefTestNonNull(HeapType::Concrete(ty)),
                    I32Eqz,
                    If(EMPTY),
                ]);
                throw(Builtin::IllegalArgumentException, l, &mut c);
                c.extend([
                    End,
                    LocalGet(1),
                    component.clone(),
                    LocalGet(0),
                    component,
                    RefEq,
                    I32Eqz,
                    If(EMPTY),
                ]);
                throw(Builtin::IllegalArgumentException, l, &mut c);
                c.extend([
                    End,
                    End,
                    LocalGet(0),
                    LocalGet(1),
                    Call(
                        l.special_call(class, &method(INPUT, name, &m.descriptor), false)?
                            .0,
                    ),
                    End,
                ]);
                return Ok(Body::new(locals, c));
            }
            let parent = slot(l, class, m, base, "parent", &parent_type)?;
            let ui = slot(l, class, m, base, "uiParent", "Z")?;
            c.extend([
                LocalGet(0),
                cast(class),
                I32Const(0),
                store(class, ui),
                LocalGet(0),
                cast(class),
                LocalGet(1),
                store(class, parent),
            ]);
        }
        "put" | "remove" | "clear" if owner == COMPONENT_MAP => {
            c.extend((0..next).map(LocalGet));
            c.push(Call(
                l.special_call(class, &method(INPUT, name, &m.descriptor), false)?
                    .0,
            ));
        }
        "size" => {
            let entries = slot(l, class, m, base, "entries", ARRAY)?;
            field(class, entries, 0, &mut c);
            c.extend([
                RefIsNull,
                If(BlockType::Result(ValType::I32)),
                I32Const(0),
                Else,
            ]);
            field(class, entries, 0, &mut c);
            c.extend([
                cast(l.classes.load(ARRAY)?),
                ArrayLen,
                I32Const(1),
                I32ShrU,
                End,
            ]);
        }
        "clear" => {
            let entries = slot(l, class, m, base, "entries", ARRAY)?;
            if input {
                field(class, entries, 0, &mut c);
                c.extend([RefIsNull, If(EMPTY), Return, End]);
            }
            c.extend([LocalGet(0), cast(class)]);
            if input {
                let array = l.classes.load(ARRAY)?;
                c.extend([I32Const(0), l.new_array(array)]);
            } else {
                c.push(RefNull(NULL_REF))
            }
            c.push(store(class, entries));
        }
        "put" | "remove" | "get" | "keys" | "allKeys" => {
            let entries = slot(l, class, m, base, "entries", ARRAY)?;
            let op = match name {
                "put" | "remove" => 1,
                "keys" => 2,
                "allKeys" => 3,
                _ => 0,
            };
            let array = l.classes.load(ARRAY)?;
            let ty = if input && op >= 2 {
                l.classes.load("[Ljavax/swing/KeyStroke;")?
            } else {
                array
            };
            if op == 1 {
                c.extend([LocalGet(1), RefIsNull, If(EMPTY), Return, End]);
                if name == "put" {
                    let desc = if input {
                        "(Ljavax/swing/KeyStroke;)V"
                    } else {
                        "(Ljava/lang/Object;)V"
                    };
                    c.extend([
                        LocalGet(2),
                        RefIsNull,
                        If(EMPTY),
                        LocalGet(0),
                        LocalGet(1),
                        invoke!(base, "remove", desc),
                        Return,
                        End,
                    ]);
                } else {
                    field(class, entries, 0, &mut c);
                    c.extend([RefIsNull, If(EMPTY), Return, End]);
                }
                c.extend([LocalGet(0), cast(class)]);
            }
            if op == 3 {
                locals.extend([PAYLOAD, PAYLOAD]);
                let keys = invoke!(base, "keys", &m.descriptor);
                let inherited = invoke!(base, "allKeys", &m.descriptor);
                c.extend([
                    LocalGet(0),
                    invoke!(base, "size", "()I"),
                    LocalGet(0),
                    invoke!(base, "getParent", &get_parent()),
                    LocalTee(next),
                    RefIsNull,
                    If(EMPTY),
                    LocalGet(0),
                    keys.clone(),
                    Return,
                    End,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(next),
                    inherited.clone(),
                    Return,
                    End,
                    LocalGet(0),
                    keys,
                    LocalSet(next + 1),
                    LocalGet(next),
                    inherited,
                    LocalSet(next),
                    I32Const(op),
                    LocalGet(next + 1),
                ]);
            } else {
                c.push(I32Const(if name == "remove" && !input { 4 } else { op }));
                field(class, entries, 0, &mut c);
            }
            c.extend([
                // keys() reads alternating Object pairs. Only allKeys() receives a key array.
                RefCastNullable(HeapType::Concrete(if op == 3 { ty } else { array })),
                I32Const(0),
                l.new_array(ty),
                match op {
                    3 => LocalGet(next),
                    2 => RefNull(NULL_REF),
                    _ => LocalGet(1),
                },
                if name == "put" {
                    LocalGet(2)
                } else {
                    RefNull(NULL_REF)
                },
                RefFunc(
                    l.virtual_call(
                        class,
                        &method("java/lang/Object", "equals", "(Ljava/lang/Object;)Z"),
                        false,
                    )?
                    .0,
                ),
                Call(l.import(Import::SwingActionProperties)),
            ]);
            match op {
                0 => {
                    locals.push(PAYLOAD);
                    c.extend([
                        LocalSet(next),
                        Drop,
                        LocalGet(next),
                        RefIsNull,
                        If(EMPTY),
                        LocalGet(0),
                        invoke!(base, "getParent", &get_parent()),
                        LocalTee(next),
                        RefIsNull,
                        I32Eqz,
                        If(EMPTY),
                        LocalGet(next),
                        LocalGet(1),
                        invoke!(base, name, &m.descriptor),
                        Return,
                        End,
                        End,
                        LocalGet(next),
                    ]);
                }
                1 => c.extend([Drop, store(class, entries)]),
                _ => c.push(Drop),
            }
        }
        _ => bail!("unexpected binding map method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}

pub(super) fn component<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    use crate::java::classfile::swing::component::COMPONENT;
    let name = m.name.as_str();
    let mut fields = vec![];
    for (key, ty, _) in MAP_FIELDS {
        fields.push(slot(l, class, m, COMPONENT, key, ty)?);
    }
    let access = matches!(
        name,
        "getInputMap" | "setInputMap" | "getActionMap" | "setActionMap"
    );
    if !access {
        let op = match name {
            "getRegisteredKeyStrokes" => 0,
            "getConditionForKeyStroke" => 1,
            "getActionForKeyStroke" => 2,
            "resetKeyboardActions" => 3,
            "unregisterKeyboardAction" => 4,
            _ => bail!("unexpected key binding method {name}"),
        };
        c.extend([
            I32Const(op),
            if matches!(op, 1 | 2 | 4) {
                LocalGet(1)
            } else {
                RefNull(NULL_REF)
            },
        ]);
        for index in fields {
            field(class, index, 0, &mut c);
        }
        let ty = l.classes.load("[Ljavax/swing/KeyStroke;")?;
        c.extend([I32Const(0), l.new_array(ty)]);
        for (owner, key, desc) in [
            (INPUT, "get", "(Ljavax/swing/KeyStroke;)Ljava/lang/Object;"),
            (INPUT, "allKeys", "()[Ljavax/swing/KeyStroke;"),
            (INPUT, "clear", "()V"),
            (INPUT, "remove", "(Ljavax/swing/KeyStroke;)V"),
            (
                ACTION_MAP,
                "get",
                "(Ljava/lang/Object;)Ljavax/swing/Action;",
            ),
            (ACTION_MAP, "clear", "()V"),
            (ACTION_MAP, "remove", "(Ljava/lang/Object;)V"),
        ] {
            c.push(RefFunc(
                l.virtual_call(class, &method(owner, key, desc), false)?.0,
            ));
        }
        c.push(Call(l.import(Import::SwingKeyBindings)));
        let mut locals = vec![];
        match op {
            1 => c.push(Drop),
            0 | 2 => {
                let next = if op == 0 { 1 } else { 2 };
                locals.push(PAYLOAD);
                c.extend([LocalSet(next), Drop, LocalGet(next)]);
                if op == 2 {
                    use crate::java::classfile::swing::keyboard::{LISTENER_TYPE, STANDIN};
                    let id = l.classes.load(STANDIN)?;
                    let listener = slot(l, class, m, STANDIN, "actionListener", LISTENER_TYPE)?;
                    c.extend([RefTestNonNull(HeapType::Concrete(id)), If(EMPTY)]);
                    field(id, listener, next, &mut c);
                    c.extend([Return, End, LocalGet(next)]);
                }
            }
            _ => c.extend([Drop, Drop]),
        }
        c.push(End);
        return Ok(Body::new(locals, c));
    }
    let action = name.ends_with("ActionMap");
    let conditional = !action && m.descriptor.starts_with("(I");
    let write = name.starts_with("set");
    for (i, (key, _, owner)) in MAP_FIELDS.into_iter().enumerate() {
        if action != (owner == ACTION_MAP) || (!conditional && !action && i != 0) {
            continue;
        }
        if conditional {
            c.extend([LocalGet(1), I32Const(i as i32), I32Eq, If(EMPTY)]);
        }
        let created = slot(l, class, m, COMPONENT, &format!("{key}Created"), "Z")?;
        let index = fields[i];
        if write {
            if owner == COMPONENT_MAP {
                c.extend([
                    LocalGet(2),
                    RefTestNullable(HeapType::Concrete(l.classes.load(owner)?)),
                    I32Eqz,
                    If(EMPTY),
                ]);
                throw(Builtin::IllegalArgumentException, l, &mut c);
                c.push(End);
            }
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet(if action { 1 } else { 2 }),
                store(class, index),
            ]);
        } else {
            field(class, created, 0, &mut c);
            c.push(I32Eqz);
            if matches!(m.descriptor.as_str(), GET_INPUT | GET_ACTION) {
                c.extend([LocalGet(if action { 1 } else { 2 }), I32And]);
            }
            c.push(If(EMPTY));
            let id = l.allocate(class, owner)?;
            let desc = if owner == COMPONENT_MAP {
                MAP_INIT
            } else {
                "()V"
            };
            let ctor = l
                .construct(class, &method(owner, "<init>", desc), id, id)?
                .context("map constructor")?;
            c.extend([
                LocalGet(0),
                cast(class),
                l.new_object(id),
                store(class, index),
            ]);
            field(class, index, 0, &mut c);
            if owner == COMPONENT_MAP {
                c.push(LocalGet(0));
            }
            c.push(Call(ctor));
        }
        c.extend([LocalGet(0), cast(class), I32Const(1), store(class, created)]);
        if !write {
            c.push(End);
            field(class, index, 0, &mut c);
        }
        c.push(Return);
        if conditional {
            c.push(End);
        }
    }
    if conditional {
        throw(Builtin::IllegalArgumentException, l, &mut c);
    }
    c.push(End);
    Ok(Body::new(vec![], c))
}

pub(super) fn ui<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    use crate::java::classfile::swing::{UTILITIES, component::COMPONENT, resources::RESOURCE};
    let name = m.name.as_str();
    let action = name.contains("Action");
    let owner = if action { ACTION_MAP } else { INPUT };
    let id = l.classes.load(owner)?;
    let flag = slot(l, class, m, owner, "uiParent", "Z")?;
    let mut c = vec![];
    if name.starts_with("isUI") {
        field(id, flag, 0, &mut c);
        let resource = l.classes.load(RESOURCE)?;
        c.push(LocalGet(1));
        l.type_test(resource, &mut c);
        c.extend([I32Or, End]);
        return Ok(Body::new(vec![], c));
    }
    let setter = name.starts_with("replace");
    let arg = if action { 1 } else { 2 };
    let next = arg + u32::from(setter);
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    c.push(LocalGet(0));
    if !action {
        c.push(LocalGet(1));
    }
    if setter {
        c.extend([LocalGet(arg), RefIsNull, I32Eqz]);
    } else {
        c.push(I32Const(0));
    }
    let (key, desc) = if action {
        ("getActionMap", GET_ACTION)
    } else {
        ("getInputMap", GET_INPUT)
    };
    let (test, signature) = UI_TESTS[usize::from(action)];
    c.extend([
        Call(
            l.virtual_call(class, &method(COMPONENT, key, desc), false)?
                .0,
        ),
        RefFunc(
            l.virtual_call(
                class,
                &method(owner, "getParent", &format!("()L{owner};")),
                false,
            )?
            .0,
        ),
        RefFunc(l.call(class, &method(UTILITIES, test, signature), false)?),
        Call(l.import(Import::SwingUIParent)),
    ]);
    if setter {
        locals.push(PAYLOAD);
        c.extend([
            Drop,
            LocalTee(next),
            RefIsNull,
            If(EMPTY),
            Return,
            End,
            LocalGet(next),
            LocalGet(arg),
            Call(
                l.virtual_call(
                    class,
                    &method(owner, "setParent", &format!("(L{owner};)V")),
                    false,
                )?
                .0,
            ),
            LocalGet(next),
            cast(id),
            LocalGet(arg),
            RefIsNull,
            I32Eqz,
            store(id, flag),
        ]);
    } else {
        locals.push(PAYLOAD);
        c.extend([LocalSet(next), Drop, LocalGet(next)]);
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
