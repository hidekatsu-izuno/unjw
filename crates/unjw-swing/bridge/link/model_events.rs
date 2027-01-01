//! A model's protected listenerList is its actual callback registry.
//! Subclasses may inspect it, replace it, or register listeners directly.
use super::*;
use unjw_swing::api::{
    events::REGISTRY,
    model_events::{RANGE_MODEL, REG},
};
const E: BlockType = BlockType::Empty;
pub(super) fn initialize<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    receiver: u32,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let owner = match m.class.as_str() {
        TOGGLE => BUTTON,
        LIST | COMBO => BASE,
        n => n,
    };
    let index = slot(l, class, m, owner, "listenerList", REG)?;
    let id = l.allocate(class, REGISTRY)?;
    let ctor = l
        .construct(class, &method(REGISTRY, "<init>", "()V"), id, id)?
        .context("listener registry constructor")?;
    c.extend([
        LocalGet(receiver),
        cast(class),
        l.new_object(id),
        store(class, index),
    ]);
    field(class, index, receiver, c);
    c.push(Call(ctor));
    Ok(())
}
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    if m.name == "toString" {
        return describe(l, class, m, c);
    }
    let idx = slot(l, class, m, &m.class, "listenerList", REG)?;
    field(class, idx, 0, &mut c);
    if m.name == "getListeners" {
        c.push(LocalGet(1));
    } else {
        let ty = match m.class.as_str() {
            BASE => DATA_LISTENER,
            SELECTION => SELECTION_LISTENER,
            BUTTON if m.name.contains("Action") => ACTION_LISTENER,
            BUTTON if m.name.contains("Item") => ITEM_LISTENER,
            _ => LISTENER,
        };
        let id = l.classes.load(ty)?;
        c.push(Call(l.class_mirror(id).1));
    }
    let (key, desc) = if m.name.starts_with("add") || m.name.starts_with("remove") {
        c.push(LocalGet(1));
        (
            if m.name.starts_with("add") {
                "add"
            } else {
                "remove"
            },
            "(Ljava/lang/Class;Ljava/util/EventListener;)V",
        )
    } else {
        (
            "getListeners",
            "(Ljava/lang/Class;)[Ljava/util/EventListener;",
        )
    };
    c.push(Call(
        l.virtual_call(class, &method(REGISTRY, key, desc), false)?
            .0,
    ));
    if m.name == "fireStateChanged" {
        let arr = snapshot_storage(l, "[Ljavax/swing/event/ChangeListener;")?;
        c.extend([
            LocalTee(2),
            cast(arr),
            ArrayLen,
            LocalTee(3),
            I32Eqz,
            If(E),
            Return,
            End,
        ]);
        return change_callbacks(l, class, m, c, arr);
    }
    c.push(End);
    Ok(Body::new([], c))
}
fn describe<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    const STR: &str = "java/lang/String";
    const OBJ: &str = "java/lang/Object";
    macro_rules! call {
        ($n:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($n, $k, $d), false)?.0)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    let concat = call!(STR, "concat", "(Ljava/lang/String;)Ljava/lang/String;");
    let int = Call(l.call(
        class,
        &method(STR, "valueOf", "(I)Ljava/lang/String;"),
        false,
    )?);
    let mut locals = vec![];
    c.extend([
        LocalGet(0),
        call!(OBJ, "getClass", "()Ljava/lang/Class;"),
        call!("java/lang/Class", "getName", "()Ljava/lang/String;"),
    ]);
    if m.class == RANGE_MODEL {
        for (label, getter) in [
            ("[value=", "getValue"),
            (", extent=", "getExtent"),
            (", min=", "getMinimum"),
            (", max=", "getMaximum"),
        ] {
            c.extend([
                lit!(label),
                concat.clone(),
                LocalGet(0),
                call!(RANGE_MODEL, getter, "()I"),
                int.clone(),
                concat.clone(),
            ]);
        }
        c.extend([
            lit!(", adj="),
            concat.clone(),
            LocalGet(0),
            call!(RANGE_MODEL, "getValueIsAdjusting", "()Z"),
            Call(l.call(
                class,
                &method(STR, "valueOf", "(Z)Ljava/lang/String;"),
                false,
            )?),
            concat.clone(),
            lit!("]"),
            concat,
        ]);
    } else {
        locals.extend([PAYLOAD, PAYLOAD, ValType::I32]);
        let arr = l.classes.load("[I")?;
        c.extend([
            lit!(" "),
            concat.clone(),
            LocalGet(0),
            call!(OBJ, "hashCode", "()I"),
            int.clone(),
            concat.clone(),
            LocalGet(0),
            call!(SELECTION, "getValueIsAdjusting", "()Z"),
            If(BlockType::Result(PAYLOAD)),
            lit!(" ~{"),
            Else,
            lit!(" ={"),
            End,
            concat.clone(),
            LocalSet(1),
            LocalGet(0),
            call!(SELECTION, "getSelectedIndices", "()[I"),
            LocalSet(2),
            Block(E),
            Loop(E),
            LocalGet(3),
            LocalGet(2),
            cast(arr),
            ArrayLen,
            I32GeU,
            BrIf(1),
            LocalGet(3),
            If(E),
            LocalGet(1),
            lit!(", "),
            concat.clone(),
            LocalSet(1),
            End,
            LocalGet(1),
            LocalGet(2),
            cast(arr),
            LocalGet(3),
            ArrayGet(arr),
            int,
            concat.clone(),
            LocalSet(1),
            LocalGet(3),
            I32Const(1),
            I32Add,
            LocalSet(3),
            Br(0),
            End,
            End,
            LocalGet(1),
            lit!("}"),
            concat,
        ]);
    }
    c.push(End);
    Ok(Body::new(locals, c))
}

// Both the installed model relay and the legacy ButtonChangeListener forward
// to the same handler. Calling createChangeListener here would call a subclass
// factory again for every event, possibly returning this very listener.
pub(super) fn button_change<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    use unjw_swing::api::{button::BUTTON_API, component::GET_MODEL};
    macro_rules! call {
        ($owner:expr, $key:expr, $d:expr) => {
            Call(
                l.virtual_call(class, &method($owner, $key, $d), $owner == BUTTON_API)?
                    .0,
            )
        };
    }
    // Local 1 holds the change event and local 2 the enclosing button.
    c.extend([
        LocalGet(1),
        call!(
            "javax/swing/event/ChangeEvent",
            "getSource",
            "()Ljava/lang/Object;"
        ),
        W::Drop,
        LocalGet(2),
        call!(ABSTRACT_BUTTON, "syncMnemonic", "()V"),
        LocalGet(2),
        call!(ABSTRACT_BUTTON, "isEnabled", "()Z"),
        LocalGet(2),
        call!(ABSTRACT_BUTTON, "getModel", GET_MODEL),
        call!(BUTTON_API, "isEnabled", "()Z"),
        I32Ne,
        If(E),
        LocalGet(2),
        LocalGet(2),
        call!(ABSTRACT_BUTTON, "getModel", GET_MODEL),
        call!(BUTTON_API, "isEnabled", "()Z"),
        call!(ABSTRACT_BUTTON, "setEnabled", "(Z)V"),
        End,
        LocalGet(2),
        call!(ABSTRACT_BUTTON, "fireStateChanged", "()V"),
        LocalGet(2),
        call!("java/awt/Component", "repaint", "()V"),
    ]);
    Ok(())
}

pub(super) fn legacy<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    use unjw_swing::api::model_events::BUTTON_REF;
    let mut c = vec![];
    nonnull(0, l, &mut c);
    if m.name == "<init>" {
        let outer = slot(l, class, m, &m.class, "this$0", BUTTON_REF)?;
        c.extend([
            LocalGet(0),
            cast(class),
            LocalGet(1),
            store(class, outer),
            End,
        ]);
        return Ok(Body::new([], c));
    }
    let outer = read_slot(l, class, m, &m.class, "this$0", BUTTON_REF)?;
    field(class, outer, 0, &mut c);
    c.push(LocalSet(2));
    button_change(l, class, &mut c)?;
    c.push(End);
    Ok(Body::new([PAYLOAD], c))
}

/// EventListenerList creates snapshots with Array.newInstance. Their runtime
/// component type is retained by the array mirror, and their Wasm storage
/// can be the common reference array even for an exact Java array type.
pub(super) fn snapshot_storage<R: Read + Seek>(l: &mut Linker<R>, descriptor: &str) -> Result<u32> {
    l.classes.load(descriptor)?;
    l.classes
        .reference_array()
        .context("listener array storage")
}
