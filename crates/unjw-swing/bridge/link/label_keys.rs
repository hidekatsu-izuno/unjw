use super::*;
use unjw_swing::api::{
    UTILITIES,
    action::{ACTION, STROKE},
    component::LABEL,
    laf::{BASIC_LABEL, LABEL_ACTION, LABEL_ARG, MAP_FN},
    maps::{ACTION_MAP, INPUT, UI_METHODS},
};
const AWT: &str = "java/awt/Component";
const EMPTY: BlockType = BlockType::Empty;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let name = m.name.as_str();
    macro_rules! invoke {
        ($ty:expr,$key:expr,$desc:expr) => {
            Call(l.virtual_call(class, &method($ty, $key, $desc), false)?.0)
        };
    }
    macro_rules! utility {
        ($i:expr) => {
            Call(l.call(
                class,
                &method(UTILITIES, UI_METHODS[$i].0, UI_METHODS[$i].1),
                false,
            )?)
        };
    }
    macro_rules! literal {
        ($text:expr) => {
            Call(
                l.string_literal(&$text.encode_utf16().collect::<Vec<_>>())
                    .1,
            )
        };
    }
    nonnull(0, l, &mut c);
    match name {
        "<init>" => {
            let id = l.classes.load(ACTION)?;
            let init = l
                .construct(
                    class,
                    &method(ACTION, "<init>", "(Ljava/lang/String;)V"),
                    id,
                    class,
                )?
                .context("label action")?;
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(init),
                LocalGet(0),
                cast(class),
                LocalGet(2),
                store(class, slot(l, class, m, LABEL_ACTION, "operation", "I")?),
            ]);
        }
        "labelInputMap" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                utility!(0),
                LocalTee(3),
                RefIsNull,
                LocalGet(2),
                I32And,
                If(EMPTY),
                LocalGet(1),
                If(EMPTY),
            ]);
            for (ty, desc, window) in [
                (
                    "javax/swing/plaf/ComponentInputMapUIResource",
                    "(Ljavax/swing/JComponent;)V",
                    true,
                ),
                ("javax/swing/plaf/InputMapUIResource", "()V", false),
            ] {
                let id = l.allocate(class, ty)?;
                let init = l
                    .construct(class, &method(ty, "<init>", desc), id, id)?
                    .context("label input map")?;
                c.extend([l.new_object(id), LocalTee(3)]);
                if window {
                    c.push(LocalGet(0));
                }
                c.push(Call(init));
                c.push(if window { Else } else { End });
            }
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(3),
                utility!(2),
                End,
                LocalGet(3),
            ]);
        }
        "labelActionMap" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            let ty = "javax/swing/plaf/ActionMapUIResource";
            let id = l.allocate(class, ty)?;
            let init = l
                .construct(class, &method(ty, "<init>", "()V"), id, id)?
                .context("label action map")?;
            c.extend([l.new_object(id), LocalTee(1), Call(init)]);
            let action = l.allocate(class, LABEL_ACTION)?;
            let init = l
                .construct(
                    class,
                    &method(LABEL_ACTION, "<init>", "(Ljava/lang/String;I)V"),
                    action,
                    action,
                )?
                .context("mnemonic action")?;
            for (key, op) in [("press", 1), ("release", 2)] {
                c.extend([
                    l.new_object(action),
                    LocalTee(2),
                    literal!(key),
                    I32Const(op),
                    Call(init),
                    LocalGet(1),
                    literal!(key),
                    LocalGet(2),
                    invoke!(
                        ACTION_MAP,
                        "put",
                        "(Ljava/lang/Object;Ljavax/swing/Action;)V"
                    ),
                ]);
            }
            c.extend([LocalGet(0), LocalGet(1), utility!(3)]);
        }
        "propertyChange" => {
            const EVENT: &str = "java/beans/PropertyChangeEvent";
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                invoke!(EVENT, "getPropertyName", "()Ljava/lang/String;"),
                LocalSet(2),
            ]);
            locals.push(PAYLOAD);
            for (i, key) in ["text", "font", "foreground", "graphicsConfiguration"]
                .into_iter()
                .enumerate()
            {
                c.extend([literal!(key), LocalGet(2), RefEq]);
                if i != 0 {
                    c.push(I32Or);
                }
            }
            c.extend([
                If(EMPTY),
                LocalGet(1),
                invoke!(EVENT, "getSource", "()Ljava/lang/Object;"),
                LocalTee(3),
                LocalGet(3),
                invoke!("javax/swing/JLabel", "getText", "()Ljava/lang/String;"),
                Call(l.call(
                    class,
                    &method(
                        unjw_swing::api::basic_html::HTML,
                        "updateRenderer",
                        "(Ljavax/swing/JComponent;Ljava/lang/String;)V",
                    ),
                    false,
                )?),
                Return,
                End,
            ]);
            for key in ["labelFor", "displayedMnemonic"] {
                c.extend([literal!(key), LocalGet(2), RefEq]);
            }
            c.extend([
                I32Or,
                If(EMPTY),
                LocalGet(0),
                LocalGet(1),
                invoke!(EVENT, "getSource", "()Ljava/lang/Object;"),
                invoke!(BASIC_LABEL, "installKeyboardActions", LABEL_ARG),
                End,
            ]);
        }
        "uninstallKeyboardActions" => {
            for scope in [0, 2] {
                c.extend([LocalGet(1), I32Const(scope), RefNull(NULL_REF), utility!(2)]);
            }
            c.extend([LocalGet(1), RefNull(NULL_REF), utility!(3)]);
        }
        "actionPerformed" | "installKeyboardActions" => {
            let action = name == "actionPerformed";
            if action {
                locals.push(PAYLOAD);
                field(
                    class,
                    slot(l, class, m, LABEL_ACTION, "operation", "I")?,
                    0,
                    &mut c,
                );
                c.extend([
                    LocalGet(1),
                    invoke!(
                        "java/awt/event/ActionEvent",
                        "getSource",
                        "()Ljava/lang/Object;"
                    ),
                    LocalTee(2),
                ]);
            } else {
                c.extend([I32Const(0), LocalGet(1)]);
            }
            let label = if action { 2 } else { 1 };
            c.extend([
                LocalGet(label),
                invoke!(LABEL, "getLabelFor", "()Ljava/awt/Component;"),
                LocalGet(label),
                invoke!(LABEL, "getDisplayedMnemonic", "()I"),
            ]);
            if action {
                c.extend([
                    LocalGet(1),
                    invoke!(
                        "java/awt/event/ActionEvent",
                        "getActionCommand",
                        "()Ljava/lang/String;"
                    ),
                ]);
            } else {
                c.push(RefNull(NULL_REF));
            }
            c.extend([
                literal!("press"),
                literal!("release"),
                RefFunc(l.call(class, &method(BASIC_LABEL, "labelInputMap", MAP_FN), false)?),
                RefFunc(
                    l.virtual_call(class, &method(INPUT, "clear", "()V"), false)?
                        .0,
                ),
                RefFunc(l.call(
                    class,
                    &method(BASIC_LABEL, "labelActionMap", LABEL_ARG),
                    false,
                )?),
                RefFunc(l.call(
                    class,
                    &method(STROKE, "getKeyStroke", "(IIZ)Ljavax/swing/KeyStroke;"),
                    false,
                )?),
            ]);
            for (ty, key, d) in [
                (INPUT, "put", "(Ljavax/swing/KeyStroke;Ljava/lang/Object;)V"),
                (INPUT, "remove", "(Ljavax/swing/KeyStroke;)V"),
                (AWT, "requestFocus", "()V"),
                (AWT, "isEnabled", "()Z"),
                (AWT, "hasFocus", "()Z"),
            ] {
                c.push(RefFunc(
                    l.virtual_call(class, &method(ty, key, d), false)?.0,
                ));
            }
            c.push(Call(l.import(Import::SwingLabelKeys)));
        }
        _ => bail!("unknown label key action {name}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
