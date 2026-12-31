//! Keep application Lists, array views and listener identities in the guest.
//! The shared Rust spinner model decides which index to use and when to notify.
use super::*;
mod date;
mod widget;
use crate::java::classfile::swing::{
    events::{OBJECTS, REGISTRY},
    spinner::*,
};
const LIST_API: &str = "java/util/List";
const EMPTY: BlockType = BlockType::Empty;

fn literal<R: Read + Seek>(l: &mut Linker<R>, s: &str) -> W<'static> {
    Call(l.string_literal(&s.encode_utf16().collect::<Vec<_>>()).1)
}
fn reject<R: Read + Seek>(l: &mut Linker<R>, message: &str, c: &mut Vec<W<'static>>) {
    c.push(If(EMPTY));
    exceptions::throw_new_with_message(
        l.exception(Builtin::IllegalArgumentException),
        literal(l, message),
        c,
    );
    c.push(End);
}

pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let key = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    if widget(&m.class)
        && !matches!(
            key,
            "addChangeListener"
                | "removeChangeListener"
                | "getChangeListeners"
                | "fireStateChanged"
        )
    {
        return widget::bind(l, class, m, c);
    }
    if m.class == SPINNER_DATE {
        return date::bind(l, class, m, c);
    }
    if m.class == SPINNER_NUMBER {
        return number(l, class, m, c);
    }
    macro_rules! call {
        ($owner:expr,$k:expr,$desc:expr) => {
            Call(
                l.virtual_call(class, &method($owner, $k, $desc), $owner == LIST_API)?
                    .0,
            )
        };
    }
    if matches!(m.class.as_str(), ABSTRACT_SPINNER | WIDGET)
        || crate::java::classfile::swing::colorchooser::binding(&m.class)
        || crate::java::classfile::swing::range_controls::binding(&m.class)
    {
        let registry = slot(l, class, m, &m.class, "listenerList", REG_TYPE)?;
        if key == "<init>" {
            let id = l.allocate(class, REGISTRY)?;
            let init = l
                .construct(class, &method(REGISTRY, key, "()V"), id, id)?
                .context("spinner listeners")?;
            locals.push(PAYLOAD);
            c.extend([
                l.new_object(id),
                LocalTee(1),
                Call(init),
                LocalGet(0),
                cast(class),
                LocalGet(1),
                store(class, registry),
            ]);
        } else {
            field(class, registry, 0, &mut c);
            let ty = l.classes.load(LISTENER)?;
            c.push(if key == "getListeners" {
                LocalGet(1)
            } else {
                Call(l.class_mirror(ty).1)
            });
            match key {
                "addChangeListener" | "removeChangeListener" => c.extend([
                    LocalGet(1),
                    call!(
                        REGISTRY,
                        if key == "addChangeListener" {
                            "add"
                        } else {
                            "remove"
                        },
                        "(Ljava/lang/Class;Ljava/util/EventListener;)V"
                    ),
                ]),
                "getListeners" | "getChangeListeners" | "fireStateChanged" => {
                    c.push(call!(REGISTRY, "getListeners", GET_LISTENERS));
                    if key == "fireStateChanged" {
                        // EventListenerList creates the result through reflection.
                        // The VM may use a runtime-defined reference array layout.
                        l.classes.load("[Ljavax/swing/event/ChangeListener;")?;
                        let array = l.classes.reference_array().context("listener snapshot")?;
                        c.extend([
                            LocalTee(2),
                            cast(array),
                            ArrayLen,
                            LocalTee(3),
                            I32Eqz,
                            If(EMPTY),
                            Return,
                            End,
                        ]);
                        return change_callbacks(l, class, m, c, array);
                    }
                }
                _ => bail!("unknown spinner listener {m:?}"),
            }
        }
    } else {
        let list = slot(l, class, m, SPINNER_LIST, "list", LIST_TYPE)?;
        let index = slot(l, class, m, SPINNER_LIST, "index", "I")?;
        match key {
            "getList" => field(class, list, 0, &mut c),
            "getValue" | "getNextValue" | "getPreviousValue" => {
                field(class, list, 0, &mut c);
                if key == "getValue" {
                    field(class, index, 0, &mut c);
                } else {
                    locals.push(ValType::I32);
                    c.push(I32Const(i32::from(key == "getNextValue")));
                    field(class, index, 0, &mut c);
                    if key == "getNextValue" {
                        field(class, list, 0, &mut c);
                        c.push(call!(LIST_API, "size", "()I"));
                    } else {
                        c.push(I32Const(0))
                    }
                    c.extend([
                        I32Const(0),
                        Call(l.import(Import::SwingSpinnerList)),
                        Drop,
                        LocalTee(1),
                        I32Const(-1),
                        I32Eq,
                        If(EMPTY),
                        RefNull(NULL_REF),
                        Return,
                        End,
                        LocalGet(1),
                    ]);
                }
                c.push(call!(LIST_API, "get", "(I)Ljava/lang/Object;"));
            }
            "<init>" | "setList" | "setValue" => {
                let init = key == "<init>";
                let is_array = m.descriptor == "([Ljava/lang/Object;)V";
                let default = m.descriptor == "()V";
                let message = match key {
                    "setList" => "invalid list",
                    "setValue" => "invalid sequence element",
                    _ if is_array => {
                        "SpinnerListModel(Object[]) expects non-null non-empty Object[]"
                    }
                    _ => "SpinnerListModel(List) expects non-null non-empty List",
                };
                if init {
                    let base = l.classes.load(ABSTRACT_SPINNER)?;
                    let ctor = l
                        .construct(class, &method(ABSTRACT_SPINNER, key, "()V"), base, class)?
                        .context("spinner base")?;
                    c.extend([LocalGet(0), Call(ctor)]);
                }
                if default {
                    locals.push(PAYLOAD);
                    let arr = l.classes.load(OBJECTS)?;
                    c.extend([
                        I32Const(1),
                        l.new_array(arr),
                        LocalSet(1),
                        LocalGet(1),
                        cast(arr),
                        I32Const(0),
                        literal(l, "empty"),
                        ArraySet(arr),
                    ]);
                } else if key != "setValue" {
                    c.extend([LocalGet(1), RefIsNull]);
                    reject(l, message, &mut c);
                }
                if default || is_array {
                    let arrays = l.call(
                        class,
                        &method(
                            "java/util/Arrays",
                            "asList",
                            "([Ljava/lang/Object;)Ljava/util/List;",
                        ),
                        false,
                    )?;
                    c.extend([LocalGet(1), Call(arrays), LocalSet(1)]);
                }
                locals.extend([ValType::I32, ValType::I32]);
                c.push(I32Const(if key == "setValue" { 2 } else { 3 }));
                field(class, index, 0, &mut c);
                if key == "setValue" {
                    c.push(I32Const(0));
                    field(class, list, 0, &mut c);
                    c.extend([
                        LocalGet(1),
                        call!(LIST_API, "indexOf", "(Ljava/lang/Object;)I"),
                    ]);
                } else {
                    c.extend([LocalGet(1), call!(LIST_API, "size", "()I")]);
                    if init {
                        c.push(I32Const(0))
                    } else {
                        c.push(LocalGet(1));
                        field(class, list, 0, &mut c);
                        c.push(call!("java/lang/Object", "equals", "(Ljava/lang/Object;)Z"));
                    }
                }
                c.extend([
                    Call(l.import(Import::SwingSpinnerList)),
                    LocalSet(3),
                    LocalSet(2),
                    LocalGet(3),
                    I32Const(0),
                    I32LtS,
                ]);
                reject(l, message, &mut c);
                c.extend([LocalGet(3), If(EMPTY)]);
                if key != "setValue" {
                    c.extend([LocalGet(0), cast(class), LocalGet(1), store(class, list)])
                }
                c.extend([LocalGet(0), cast(class), LocalGet(2), store(class, index)]);
                if !init {
                    c.extend([
                        LocalGet(0),
                        call!(ABSTRACT_SPINNER, "fireStateChanged", "()V"),
                    ])
                }
                c.push(End);
            }
            _ => bail!("unknown list spinner {m:?}"),
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}

pub(super) const WRAPPERS: [(&str, &str); 6] = [
    ("java/lang/Byte", "B"),
    ("java/lang/Short", "S"),
    ("java/lang/Integer", "I"),
    ("java/lang/Long", "J"),
    ("java/lang/Float", "F"),
    ("java/lang/Double", "D"),
];
pub(super) fn box_method(index: usize) -> MethodRef {
    let (name, ty) = WRAPPERS[index];
    method(name, "valueOf", &format!("({ty})L{name};"))
}
fn comparator<R: Read + Seek>(l: &mut Linker<R>, class: u32) -> Result<W<'static>> {
    Ok(RefFunc(
        l.virtual_call(
            class,
            &method("java/lang/Comparable", "compareTo", "(Ljava/lang/Object;)I"),
            true,
        )?
        .0,
    ))
}
fn number<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let mut fields = [0; 4];
    for (i, (name, ty, _)) in NUMBER_FIELDS.iter().enumerate() {
        fields[i] = slot(l, class, m, SPINNER_NUMBER, name, ty)?
    }
    let key = m.name.as_str();
    let mut locals = vec![];
    match key {
        "<init>" if m.descriptor != NUMBER_INIT => {
            let double = m.descriptor == "(DDDD)V";
            let boxer = l.call(class, &box_method(if double { 5 } else { 2 }), false)?;
            let ctor = l
                .construct(
                    class,
                    &method(SPINNER_NUMBER, key, NUMBER_INIT),
                    class,
                    class,
                )?
                .context("numeric spinner")?;
            c.push(LocalGet(0));
            if m.descriptor == "()V" {
                c.extend([
                    I32Const(0),
                    Call(boxer),
                    RefNull(NULL_REF),
                    RefNull(NULL_REF),
                    I32Const(1),
                    Call(boxer),
                ]);
            } else {
                for i in 1..=4 {
                    c.extend([LocalGet(i), Call(boxer)])
                }
            }
            c.push(Call(ctor));
        }
        "<init>" => {
            let base = l.classes.load(ABSTRACT_SPINNER)?;
            let ctor = l
                .construct(class, &method(ABSTRACT_SPINNER, key, "()V"), base, class)?
                .context("spinner base")?;
            c.extend([
                LocalGet(0),
                Call(ctor),
                LocalGet(1),
                RefIsNull,
                LocalGet(4),
                RefIsNull,
                I32Or,
            ]);
            reject(l, "value and stepSize must be non-null", &mut c);
            c.extend([
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                comparator(l, class)?,
                Call(l.import(Import::SwingSpinnerBounds)),
                I32Eqz,
            ]);
            reject(l, "(minimum <= value <= maximum) is false", &mut c);
            for (i, index) in fields.into_iter().enumerate() {
                c.extend([
                    LocalGet(0),
                    cast(class),
                    LocalGet(i as u32 + 1),
                    store(class, index),
                ])
            }
        }
        "getNextValue" | "getPreviousValue" => {
            for index in fields {
                field(class, index, 0, &mut c)
            }
            locals.push(ValType::I32);
            // Map the VM's concrete wrapper classes to the native numeric type.
            for (i, (name, _)) in WRAPPERS.iter().enumerate().skip(1) {
                field(class, fields[0], 0, &mut c);
                c.extend([
                    RefTestNonNull(HeapType::Concrete(l.classes.load(name)?)),
                    If(EMPTY),
                    I32Const(i as i32),
                    LocalSet(1),
                    End,
                ]);
            }
            c.extend([
                LocalGet(1),
                I32Const(if key == "getNextValue" { 1 } else { -1 }),
                comparator(l, class)?,
            ]);
            for (name, desc) in [("longValue", "()J"), ("doubleValue", "()D")] {
                c.push(RefFunc(
                    l.virtual_call(class, &method("java/lang/Number", name, desc), false)?
                        .0,
                ));
            }
            for i in 0..WRAPPERS.len() {
                c.push(RefFunc(l.call(class, &box_method(i), false)?))
            }
            c.push(Call(l.import(Import::SwingSpinnerStep)));
        }
        "getNumber" => field(class, fields[0], 0, &mut c),
        _ => {
            let i = NUMBER_FIELDS
                .iter()
                .position(|(_, _, suffix)| key.ends_with(suffix))
                .context("spinner property")?;
            let index = fields[i];
            if key.starts_with("get") {
                field(class, index, 0, &mut c);
            } else {
                if key == "setValue" {
                    c.extend([
                        LocalGet(1),
                        RefTestNonNull(HeapType::Concrete(l.classes.load("java/lang/Number")?)),
                        I32Eqz,
                    ]);
                    reject(l, "illegal value", &mut c);
                }
                if key == "setStepSize" {
                    c.extend([LocalGet(1), RefIsNull]);
                    reject(l, "null stepSize", &mut c);
                }
                let eq = l.call(
                    class,
                    &method(
                        "java/util/Objects",
                        "equals",
                        "(Ljava/lang/Object;Ljava/lang/Object;)Z",
                    ),
                    false,
                )?;
                let fire = l
                    .virtual_call(
                        class,
                        &method(ABSTRACT_SPINNER, "fireStateChanged", "()V"),
                        false,
                    )?
                    .0;
                c.push(LocalGet(1));
                field(class, index, 0, &mut c);
                c.extend([
                    Call(eq),
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(0),
                    cast(class),
                    LocalGet(1),
                    store(class, index),
                    LocalGet(0),
                    Call(fire),
                    End,
                ]);
            }
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
