//! AbstractAction fields and callbacks. Rust owns the property table operations.
use super::*;
use crate::java::classfile::swing::{
    action::{ACTION, ARRAY, FIRE, PUT},
    column::PROPS,
    menu::SUPPORT_EDT,
    tree_selection::PROP_DESC,
};
const EMPTY: BlockType = BlockType::Empty;
const BOOL: &str = "java/lang/Boolean";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let key = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    let next = l.signature(&m.descriptor)?.params.len() as u32 + 1;
    nonnull(0, l, &mut c);
    let enabled = slot(l, class, m, ACTION, "enabled", "Z")?;
    let support = slot(l, class, m, ACTION, "changeSupport", PROP_DESC)?;
    let entries = slot(l, class, m, ACTION, "entries", ARRAY)?;
    macro_rules! invoke {
        ($owner:expr,$name:expr,$desc:expr) => {
            Call(
                l.virtual_call(class, &method($owner, $name, $desc), false)?
                    .0,
            )
        };
    }
    macro_rules! text {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! boxed {
        () => {
            Call(l.call(
                class,
                &method(BOOL, "valueOf", "(Z)Ljava/lang/Boolean;"),
                false,
            )?)
        };
    }
    match key {
        "<init>" => {
            c.extend([LocalGet(0), cast(class), I32Const(1), store(class, enabled)]);
            for (arg, name) in [
                (1, unjw_swing::action::NAME),
                (2, unjw_swing::action::SMALL_ICON),
            ] {
                if arg < next {
                    c.extend([
                        LocalGet(0),
                        text!(name),
                        LocalGet(arg),
                        invoke!(ACTION, "putValue", PUT),
                    ]);
                }
            }
        }
        "clone" => c.extend([LocalGet(0), Call(l.object_clone())]),
        "isEnabled" => field(class, enabled, 0, &mut c),
        "setEnabled" => {
            locals.push(ValType::I32);
            field(class, enabled, 0, &mut c);
            c.extend([
                LocalTee(2),
                LocalGet(1),
                I32Ne,
                If(EMPTY),
                LocalGet(0),
                cast(class),
                LocalGet(1),
                store(class, enabled),
                LocalGet(0),
                text!("enabled"),
                LocalGet(2),
                boxed!(),
                LocalGet(1),
                boxed!(),
                invoke!(ACTION, "firePropertyChange", FIRE),
                End,
            ]);
        }
        "getKeys" | "getValue" | "putValue" => {
            let write = key == "putValue";
            let keys = key == "getKeys";
            let array = l.classes.load(ARRAY)?;
            if !keys {
                // Java uses reference identity specifically for the interned enabled key.
                c.extend([LocalGet(1), text!("enabled"), RefEq, If(EMPTY)]);
                field(class, enabled, 0, &mut c);
                c.push(boxed!());
                if write {
                    locals.push(PAYLOAD);
                    let boolean = l.classes.load(BOOL)?;
                    c.extend([
                        LocalSet(next),
                        LocalGet(2),
                        RefTestNonNull(HeapType::Concrete(boolean)),
                        I32Eqz,
                        If(EMPTY),
                        I32Const(0),
                        boxed!(),
                        LocalSet(2),
                        End,
                        LocalGet(0),
                        cast(class),
                        LocalGet(2),
                        invoke!(BOOL, "booleanValue", "()Z"),
                        store(class, enabled),
                        LocalGet(0),
                        LocalGet(1),
                        LocalGet(next),
                        LocalGet(2),
                        invoke!(ACTION, "firePropertyChange", FIRE),
                    ]);
                }
                c.extend([Return, End]);
            }
            if write {
                c.extend([LocalGet(0), cast(class)]);
            }
            c.push(I32Const(if keys { 2 } else { i32::from(write) }));
            field(class, entries, 0, &mut c);
            c.extend([
                RefCastNullable(HeapType::Concrete(array)),
                I32Const(0),
                l.new_array(array),
                if keys { RefNull(NULL_REF) } else { LocalGet(1) },
                if write {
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
            if write {
                c.extend([
                    LocalSet(next),
                    store(class, entries),
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(next),
                    LocalGet(2),
                    invoke!(ACTION, "firePropertyChange", FIRE),
                ]);
            } else if keys {
                c.push(Drop)
            } else {
                locals.push(PAYLOAD);
                c.extend([LocalSet(next), Drop, LocalGet(next)]);
            }
        }
        "firePropertyChange"
        | "addPropertyChangeListener"
        | "removePropertyChangeListener"
        | "getPropertyChangeListeners" => {
            field(class, support, 0, &mut c);
            c.extend([RefIsNull, If(EMPTY)]);
            if key == "addPropertyChangeListener" {
                locals.push(PAYLOAD);
                let id = l.allocate(class, SUPPORT_EDT)?;
                let ctor = l
                    .construct(
                        class,
                        &method(SUPPORT_EDT, "<init>", "(Ljava/lang/Object;)V"),
                        id,
                        id,
                    )?
                    .context("action change support")?;
                c.extend([
                    l.new_object(id),
                    LocalTee(next),
                    LocalGet(0),
                    Call(ctor),
                    LocalGet(0),
                    cast(class),
                    LocalGet(next),
                    store(class, support),
                ]);
            } else {
                if key == "getPropertyChangeListeners" {
                    let ty = l.classes.load("[Ljava/beans/PropertyChangeListener;")?;
                    c.extend([I32Const(0), l.new_array(ty)]);
                }
                c.push(Return);
            }
            c.push(End);
            field(class, support, 0, &mut c);
            c.extend((1..next).map(LocalGet));
            c.push(invoke!(PROPS, key, &m.descriptor));
        }
        _ => bail!("unexpected action method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}

pub(super) fn stroke<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    use crate::java::classfile::swing::action::{AS_STROKE, AWT_STROKE, STROKE};
    const MAP: &str = "java/util/HashMap";
    let key = m.name.as_str();
    let desc = m.descriptor.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    macro_rules! invoke {
        ($owner:expr,$name:expr,$desc:expr) => {
            Call(
                l.virtual_call(class, &method($owner, $name, $desc), false)?
                    .0,
            )
        };
    }
    macro_rules! init {
        ($ty:expr,$desc:expr) => {{
            let id = l.allocate(class, $ty)?;
            let ctor = l
                .construct(class, &method($ty, "<init>", $desc), id, id)?
                .context("keystroke constructor")?;
            (l.new_object(id), Call(ctor))
        }};
    }
    match key {
        "<init>" => {
            let parent = l.classes.load(AWT_STROKE)?;
            if let Some(init) = l.construct(class, &method(AWT_STROKE, key, desc), parent, class)? {
                c.extend((0..=l.signature(desc)?.params.len() as u32).map(LocalGet));
                c.push(Call(init));
            }
        }
        "asKeyStroke" | "readResolve" => {
            let cache = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: STROKE.into(),
                        name: "strokes".into(),
                        descriptor: "Ljava/util/HashMap;".into(),
                    },
                    true,
                    false,
                )?
                .index;
            locals.push(PAYLOAD);
            let (map, new_map) = init!(MAP, "()V");
            let (stroke, new_stroke) = init!(STROKE, "(CIIZ)V");
            c.extend([
                LocalGet(0),
                RefIsNull,
                If(EMPTY),
                RefNull(NULL_REF),
                Return,
                End,
                GlobalGet(cache),
                RefIsNull,
                If(EMPTY),
                map,
                GlobalSet(cache),
                GlobalGet(cache),
                new_map,
                End,
                GlobalGet(cache),
                LocalGet(0),
                invoke!(MAP, "get", "(Ljava/lang/Object;)Ljava/lang/Object;"),
                LocalTee(1),
                RefIsNull,
                If(EMPTY),
                stroke,
                LocalTee(1),
            ]);
            for (name, ty) in [
                ("getKeyChar", "()C"),
                ("getKeyCode", "()I"),
                ("getModifiers", "()I"),
                ("isOnKeyRelease", "()Z"),
            ] {
                c.extend([LocalGet(0), invoke!(AWT_STROKE, name, ty)]);
            }
            c.extend([
                new_stroke,
                GlobalGet(cache),
                LocalGet(0),
                LocalGet(1),
                invoke!(
                    MAP,
                    "put",
                    "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;"
                ),
                Drop,
                End,
                LocalGet(1),
            ]);
        }
        "getKeyStroke" if desc.starts_with("(CZ)") => {
            locals.push(PAYLOAD);
            let (stroke, new_stroke) = init!(STROKE, "(CIIZ)V");
            c.extend([
                stroke,
                LocalTee(2),
                LocalGet(0),
                I32Const(0),
                I32Const(0),
                LocalGet(1),
                new_stroke,
                LocalGet(2),
            ]);
        }
        _ => {
            let string = desc.starts_with("(Ljava/lang/String;");
            let name = key.replacen("getKeyStroke", "getAWTKeyStroke", 1);
            let signature = desc.replace("Ljavax/swing/KeyStroke;", "Ljava/awt/AWTKeyStroke;");
            if string {
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(0),
                    RefIsNull,
                    If(EMPTY),
                    RefNull(NULL_REF),
                    Return,
                    End,
                ]);
                exceptions::open_catch(&mut c);
            }
            c.extend((0..l.signature(desc)?.params.len() as u32).map(LocalGet));
            c.extend([
                Call(l.call(class, &method(AWT_STROKE, &name, &signature), false)?),
                Call(l.call(class, &method(STROKE, "asKeyStroke", AS_STROKE), false)?),
            ]);
            if string {
                c.push(Return);
                exceptions::close_catch(&mut c);
                c.extend([
                    LocalTee(1),
                    RefTestNonNull(HeapType::Concrete(
                        l.exception(Builtin::IllegalArgumentException),
                    )),
                    If(EMPTY),
                    RefNull(NULL_REF),
                    Return,
                    End,
                    LocalGet(1),
                    Throw(exceptions::TAG),
                ]);
            }
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
