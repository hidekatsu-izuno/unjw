//! Application-supplied chooser panels, color models and associated UI resources.
use super::*;
use crate::java::classfile::swing::{
    colorchooser::*,
    component::{COMPONENT, PANEL},
    laf::{GET_UI, MANAGER},
    spinner::{CHANGE_DESC, CHANGE_EVENT},
};
use unjw_swing::colorchooser::{ChooserPanel, ColorChooserComponentFactory};
const EMPTY: BlockType = BlockType::Empty;
const LISTENER_TYPE: &str = "Ljavax/swing/event/ChangeListener;";
const AWT: &str = "java/awt/Component";
fn literal<R: Read + Seek>(l: &mut Linker<R>, text: &str) -> W<'static> {
    Call(l.string_literal(&text.encode_utf16().collect::<Vec<_>>()).1)
}
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let owner = m.class.as_str();
    let key = m.name.as_str();
    let desc = m.descriptor.as_str();
    let mut locals = vec![];
    let mut c = vec![];
    macro_rules! get {
        ($name:expr,$ty:expr) => {
            field(class, slot(l, class, m, owner, $name, $ty)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($name:expr,$ty:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, owner, $name, $ty)?),
            ])
        };
    }
    macro_rules! function {
        ($class:expr,$k:expr,$d:expr) => {
            l.virtual_call(class, &method($class, $k, $d), $class == API)?
                .0
        };
    }
    macro_rules! invoke {
        ($class:expr,$k:expr,$d:expr) => {
            Call(function!($class, $k, $d))
        };
    }
    macro_rules! static_call {
        ($class:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($class, $k, $d), false)?)
        };
    }
    macro_rules! init{($name:expr,$d:expr,$temp:expr,$($args:expr),*)=>{{
        let id=l.allocate(class,$name)?;
        let ctor=l.construct(class,&method($name,"<init>",$d),id,id)?.context("color chooser dependency")?;
        c.extend([l.new_object(id),LocalTee($temp),$($args,)*Call(ctor)]);
    }}}
    macro_rules! parent {
        ($ty:expr) => {{
            let id = l.classes.load($ty)?;
            if let Some(ctor) = l.construct(class, &method($ty, "<init>", "()V"), id, class)? {
                c.extend([LocalGet(0), Call(ctor)]);
            }
        }};
    }
    macro_rules! sync_preview {
        ($chooser:expr, $preview:expr, $install:expr) => {{
            c.extend([
                $chooser,
                invoke!(CHOOSER, "getPreviewPanel", GET_PREVIEW),
                LocalTee($preview),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet($preview),
                $chooser,
                invoke!(CHOOSER, "getColor", GET_COLOR),
                invoke!(AWT, "setForeground", SET_COLOR),
            ]);
            if $install {
                c.extend([
                    LocalGet($preview),
                    I32Const(1),
                    invoke!(COMPONENT, "setInheritsPopupMenu", "(Z)V"),
                ]);
            } else {
                c.extend([LocalGet($preview), invoke!(AWT, "repaint", "()V")]);
            }
            c.push(End);
        }};
    }
    let arr = l.classes.load(PANELS)?;
    if owner != FACTORY {
        nonnull(0, l, &mut c);
    }
    match (owner, key) {
        (FACTORY, "getDefaultChooserPanels") => {
            locals.extend([PAYLOAD, PAYLOAD]);
            let panels = ColorChooserComponentFactory::default_chooser_panels();
            c.extend([I32Const(panels.len() as i32), l.new_array(arr), LocalSet(0)]);
            for (i, panel) in panels.into_iter().enumerate() {
                let ty = if panel == ChooserPanel::Swatches {
                    SWATCHES
                } else {
                    CHANNELS
                };
                init!(ty, "(I)V", 1, I32Const(i as i32));
                c.extend([
                    LocalGet(0),
                    cast(arr),
                    I32Const(i as i32),
                    LocalGet(1),
                    ArraySet(arr),
                ]);
            }
            c.push(LocalGet(0));
        }
        (FACTORY, "getPreviewPanel") => {
            locals.push(PAYLOAD);
            init!(PREVIEW, "()V", 0,);
            c.push(LocalGet(0));
        }
        (PREVIEW, "paintComponent" | "getPreferredSize") => {
            const METRICS: &str = "java/awt/FontMetrics";
            const GRAPHICS: &str = "java/awt/Graphics";
            const TEXT: &str = "Ljava/lang/String;";
            let paint = key == "paintComponent";
            let sample = if paint { 2 } else { 1 };
            let metrics = sample + 1;
            let font = sample + 2;
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
            get!("sampleText", TEXT);
            c.extend([
                LocalTee(sample),
                RefIsNull,
                If(EMPTY),
                literal(l, "ColorChooser.sampleText"),
                LocalGet(0),
                invoke!(AWT, "getLocale", "()Ljava/util/Locale;"),
                static_call!(
                    MANAGER,
                    "getString",
                    "(Ljava/lang/Object;Ljava/util/Locale;)Ljava/lang/String;"
                ),
                LocalSet(sample),
            ]);
            put!("sampleText", TEXT, LocalGet(sample));
            c.extend([
                End,
                LocalGet(0),
                invoke!(AWT, "getFont", "()Ljava/awt/Font;"),
                LocalTee(font),
                RefIsNull,
                If(EMPTY),
                literal(l, "Label.font"),
                static_call!(MANAGER, "getFont", "(Ljava/lang/Object;)Ljava/awt/Font;"),
                LocalSet(font),
                End,
            ]);
            if paint {
                c.extend([
                    LocalGet(1),
                    LocalGet(font),
                    invoke!(GRAPHICS, "setFont", "(Ljava/awt/Font;)V"),
                ]);
                get!("oldColor", COLOR_TYPE);
                c.extend([
                    RefIsNull,
                    If(EMPTY),
                    LocalGet(0),
                    cast(class),
                    LocalGet(0),
                    invoke!(AWT, "getForeground", GET_COLOR),
                    store(class, slot(l, class, m, PREVIEW, "oldColor", COLOR_TYPE)?),
                    End,
                    LocalGet(1),
                    LocalGet(sample),
                    LocalGet(0),
                    invoke!(AWT, "getWidth", "()I"),
                    LocalGet(0),
                    invoke!(AWT, "getHeight", "()I"),
                ]);
            } else {
                let id = l.allocate(class, "java/awt/Dimension")?;
                c.extend([l.new_object(id), LocalTee(font + 1)]);
                locals.push(PAYLOAD);
            }
            c.extend([
                LocalGet(0),
                LocalGet(font),
                invoke!(
                    AWT,
                    "getFontMetrics",
                    "(Ljava/awt/Font;)Ljava/awt/FontMetrics;"
                ),
                LocalTee(metrics),
                LocalGet(sample),
                invoke!(METRICS, "stringWidth", "(Ljava/lang/String;)I"),
                LocalGet(metrics),
                invoke!(METRICS, "getHeight", "()I"),
            ]);
            if paint {
                c.extend([
                    LocalGet(metrics),
                    invoke!(METRICS, "getAscent", "()I"),
                    LocalGet(0),
                    invoke!(
                        AWT,
                        "getComponentOrientation",
                        "()Ljava/awt/ComponentOrientation;"
                    ),
                    invoke!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
                    LocalGet(0),
                    invoke!(AWT, "getBackground", GET_COLOR),
                ]);
                get!("oldColor", COLOR_TYPE);
                c.extend([LocalGet(0), invoke!(AWT, "getForeground", GET_COLOR)]);
                let color = l.classes.load("java/awt/Color")?;
                c.push(Call(l.initialize(color)));
                for name in ["WHITE", "BLACK"] {
                    let field = l.field(
                        class,
                        m,
                        &FieldRef {
                            class: "java/awt/Color".into(),
                            name: name.into(),
                            descriptor: COLOR_TYPE.into(),
                        },
                        true,
                        false,
                    )?;
                    c.push(GlobalGet(field.index));
                }
                c.extend([
                    RefFunc(function!(GRAPHICS, "setColor", SET_COLOR)),
                    RefFunc(function!(GRAPHICS, "fillRect", "(IIII)V")),
                    RefFunc(function!(GRAPHICS, "drawString", "(Ljava/lang/String;II)V")),
                    Call(l.import(Import::SwingPreview)),
                ]);
            } else {
                let id = l.classes.load("java/awt/Dimension")?;
                let init = l
                    .construct(
                        class,
                        &method("java/awt/Dimension", "<init>", "(II)V"),
                        id,
                        id,
                    )?
                    .context("preview size")?;
                c.extend([
                    Call(l.import(Import::SwingPreviewSize)),
                    Call(init),
                    LocalGet(font + 1),
                ]);
            }
        }
        (PREVIEW, "<init>") => parent!(PANEL),
        (PANEL_BASE, "<init>") => {
            parent!(PANEL);
            locals.push(PAYLOAD);
            init!(ENABLED, ENABLED_INIT, 1, LocalGet(0));
            put!("enabledListener", PROPERTY_LISTENER, LocalGet(1));
        }
        (ENABLED, "<init>") => put!("panel", PANEL_TYPE, LocalGet(1)),
        (ENABLED, "propertyChange") => {
            locals.push(PAYLOAD);
            let boolean = l.classes.load("java/lang/Boolean")?;
            c.extend([
                LocalGet(1),
                invoke!(
                    "java/beans/PropertyChangeEvent",
                    "getNewValue",
                    "()Ljava/lang/Object;"
                ),
                LocalTee(2),
                RefTestNonNull(HeapType::Concrete(boolean)),
                If(EMPTY),
            ]);
            get!("panel", PANEL_TYPE);
            c.extend([
                LocalGet(2),
                invoke!("java/lang/Boolean", "booleanValue", "()Z"),
                invoke!(AWT, "setEnabled", "(Z)V"),
                End,
            ]);
        }
        (SWATCHES | CHANNELS, "<init>") => {
            parent!(PANEL_BASE);
            put!("panelIndex", "I", LocalGet(1));
            put!("transparent", "Z", I32Const(1));
        }
        (RELAY, "<init>") => put!("chooser", CHOOSER_API, LocalGet(1)),
        (RELAY, "stateChanged") => {
            locals.extend([PAYLOAD, PAYLOAD]);
            get!("chooser", CHOOSER_API);
            c.push(LocalSet(2));
            sync_preview!(LocalGet(2), 3, false);
            c.push(LocalGet(2));
            c.extend([
                invoke!(CHOOSER, "getChooserPanels", GET_PANELS),
                cast(arr),
                RefNull(NULL_REF),
                RefFunc(function!(PANEL_BASE, "updateChooser", "()V")),
                Call(l.import(Import::SwingNotifyPanels)),
            ]);
        }
        (PANEL_BASE, "installChooserPanel") => {
            get!("chooser", CHOOSER_API);
            c.extend([RefIsNull, I32Eqz, If(EMPTY)]);
            exceptions::throw_new_with_message(
                l.exception(Builtin::RuntimeException),
                literal(l, "This chooser panel is already installed"),
                &mut c,
            );
            c.push(End);
            nonnull(1, l, &mut c);
            put!("chooser", CHOOSER_API, LocalGet(1));
            c.extend([LocalGet(1), literal(l, "enabled")]);
            get!("enabledListener", PROPERTY_LISTENER);
            c.extend([
                invoke!(
                    AWT,
                    "addPropertyChangeListener",
                    "(Ljava/lang/String;Ljava/beans/PropertyChangeListener;)V"
                ),
                LocalGet(0),
                LocalGet(1),
                invoke!(AWT, "isEnabled", "()Z"),
                invoke!(AWT, "setEnabled", "(Z)V"),
                LocalGet(0),
                invoke!(PANEL_BASE, "buildChooser", "()V"),
                LocalGet(0),
                invoke!(PANEL_BASE, "updateChooser", "()V"),
            ]);
        }
        (PANEL_BASE, "uninstallChooserPanel") => {
            get!("chooser", CHOOSER_API);
            c.push(literal(l, "enabled"));
            get!("enabledListener", PROPERTY_LISTENER);
            c.push(invoke!(
                AWT,
                "removePropertyChangeListener",
                "(Ljava/lang/String;Ljava/beans/PropertyChangeListener;)V"
            ));
            put!("chooser", CHOOSER_API, RefNull(NULL_REF));
        }
        (PANEL_BASE, "getColorSelectionModel" | "getColorFromModel") => {
            locals.push(PAYLOAD);
            if key == "getColorSelectionModel" {
                get!("chooser", CHOOSER_API);
            } else {
                c.extend([
                    LocalGet(0),
                    invoke!(PANEL_BASE, "getColorSelectionModel", GET_MODEL),
                ]);
            }
            c.extend([
                LocalTee(1),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                RefNull(NULL_REF),
                Else,
                LocalGet(1),
            ]);
            c.push(if key == "getColorSelectionModel" {
                invoke!(CHOOSER, "getSelectionModel", GET_MODEL)
            } else {
                invoke!(API, "getSelectedColor", GET_COLOR)
            });
            c.push(End);
        }
        (PANEL_BASE, "paint") => c.extend([
            LocalGet(0),
            LocalGet(1),
            Call(
                l.special_call(class, &method(PANEL, "paint", desc), false)?
                    .0,
            ),
        ]),
        (PANEL_BASE, "getMnemonic") => c.push(I32Const(0)),
        (PANEL_BASE, "getDisplayedMnemonicIndex") => c.push(I32Const(-1)),
        (PANEL_BASE | SWATCHES, "isColorTransparencySelectionEnabled") => c.push(I32Const(1)),
        (PANEL_BASE | SWATCHES, "setColorTransparencySelectionEnabled") => {}
        (CHANNELS | SWATCHES, "buildChooser") => {}
        (CHANNELS | SWATCHES, "updateChooser") => {
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet(0),
                invoke!(PANEL_BASE, "getColorFromModel", GET_COLOR),
                store(class, slot(l, class, m, owner, "selected", COLOR_TYPE)?),
            ]);
        }
        (CHANNELS | SWATCHES, "getSmallDisplayIcon" | "getLargeDisplayIcon") => {
            c.push(RefNull(NULL_REF))
        }
        (CHANNELS | SWATCHES, "getDisplayName" | "getMnemonic" | "getDisplayedMnemonicIndex") => {
            let suffix = match key {
                "getDisplayName" => "NameText",
                "getMnemonic" => "Mnemonic",
                _ => "DisplayedMnemonicIndex",
            };
            locals.push(PAYLOAD);
            for (i, panel) in ColorChooserComponentFactory::default_chooser_panels()
                .into_iter()
                .enumerate()
            {
                let prop = match panel {
                    ChooserPanel::Swatches => format!("ColorChooser.swatches{suffix}"),
                    ChooserPanel::Model(model) => model.key(suffix),
                    _ => continue,
                };
                get!("panelIndex", "I");
                c.extend([
                    I32Const(i as i32),
                    I32Eq,
                    If(EMPTY),
                    literal(l, &prop),
                    LocalGet(0),
                    invoke!(AWT, "getLocale", "()Ljava/util/Locale;"),
                    static_call!(
                        MANAGER,
                        "getString",
                        "(Ljava/lang/Object;Ljava/util/Locale;)Ljava/lang/String;"
                    ),
                    LocalSet(1),
                    End,
                ]);
            }
            c.push(LocalGet(1));
            if key != "getDisplayName" {
                c.extend([
                    RefIsNull,
                    If(BlockType::Result(ValType::I32)),
                    I32Const(-1),
                    Else,
                    LocalGet(1),
                    static_call!("java/lang/Integer", "parseInt", "(Ljava/lang/String;)I"),
                    End,
                ]);
            }
        }
        (CHANNELS, "isColorTransparencySelectionEnabled") => get!("transparent", "Z"),
        (CHANNELS, "setColorTransparencySelectionEnabled") => {
            get!("transparent", "Z");
            c.extend([LocalGet(1), I32Ne, If(EMPTY)]);
            put!("transparent", "Z", LocalGet(1));
            locals.extend([PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD]);
            c.extend([
                LocalGet(0),
                invoke!(PANEL_BASE, "getColorSelectionModel", GET_MODEL),
                LocalTee(2),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(2),
                invoke!(API, "getSelectedColor", GET_COLOR),
                LocalTee(3),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
            ]);
            get!("panelIndex", "I");
            c.extend([
                LocalGet(3),
                invoke!("java/awt/Color", "getRGB", "()I"),
                LocalGet(1),
                Call(l.import(Import::SwingChannelColor)),
                LocalSet(4),
            ]);
            init!("java/awt/Color", "(IZ)V", 5, LocalGet(4), I32Const(1));
            c.extend([
                LocalGet(2),
                LocalGet(5),
                invoke!(API, "setSelectedColor", SET_COLOR),
                End,
                End,
            ]);
            c.extend([
                LocalGet(0),
                literal(l, "TransparencyEnabled"),
                LocalGet(1),
                I32Eqz,
                LocalGet(1),
                invoke!(AWT, "firePropertyChange", "(Ljava/lang/String;ZZ)V"),
                End,
            ]);
        }
        (CHOOSER, "<init>") => {
            parent!(COMPONENT);
            let tmp = if desc == "()V" { 1 } else { 2 };
            locals.push(PAYLOAD);
            if desc == SET_MODEL {
                put!("selectionModel", MODEL_TYPE, LocalGet(1));
            } else {
                if desc == "()V" {
                    init!(MODEL, "()V", tmp,);
                } else {
                    init!(MODEL, SET_COLOR, tmp, LocalGet(1));
                }
                put!("selectionModel", MODEL_TYPE, LocalGet(tmp));
            }
            init!(RELAY, INSTALL, tmp, LocalGet(0));
            put!("relay", LISTENER_TYPE, LocalGet(tmp));
            get!("selectionModel", MODEL_TYPE);
            c.extend([
                LocalGet(tmp),
                invoke!(API, "addChangeListener", CHANGE_DESC),
            ]);
            put!(
                "previewPanel",
                "Ljavax/swing/JComponent;",
                static_call!(FACTORY, "getPreviewPanel", GET_PREVIEW)
            );
            sync_preview!(LocalGet(0), tmp, true);
            c.extend([I32Const(0), l.new_array(arr), LocalSet(tmp)]);
            put!("chooserPanels", PANELS, LocalGet(tmp));
            c.extend([LocalGet(0), invoke!(CHOOSER, "updateUI", "()V")]);
        }
        (CHOOSER, "getUIClassID") => c.push(literal(l, "ColorChooserUI")),
        (CHOOSER, "getUI" | "setUI") => return component::bind(l, class, m, c),
        (CHOOSER, "updateUI") => c.extend([
            LocalGet(0),
            LocalGet(0),
            static_call!(MANAGER, "getUI", GET_UI),
            invoke!(CHOOSER, "setUI", "(Ljavax/swing/plaf/ColorChooserUI;)V"),
            LocalGet(0),
            static_call!(FACTORY, "getDefaultChooserPanels", GET_PANELS),
            invoke!(CHOOSER, "setChooserPanels", SET_PANELS),
        ]),
        (CHOOSER, "getSelectionModel") => get!("selectionModel", MODEL_TYPE),
        (CHOOSER, "getColor") => {
            get!("selectionModel", MODEL_TYPE);
            c.push(invoke!(API, "getSelectedColor", GET_COLOR));
        }
        (CHOOSER, "setColor") => {
            if desc == SET_COLOR {
                get!("selectionModel", MODEL_TYPE);
                c.extend([LocalGet(1), invoke!(API, "setSelectedColor", SET_COLOR)]);
            } else {
                locals.push(PAYLOAD);
                let color = if desc == "(I)V" {
                    init!("java/awt/Color", desc, 2, LocalGet(1));
                    2
                } else {
                    init!(
                        "java/awt/Color",
                        desc,
                        4,
                        LocalGet(1),
                        LocalGet(2),
                        LocalGet(3)
                    );
                    4
                };
                c.extend([
                    LocalGet(0),
                    LocalGet(color),
                    invoke!(CHOOSER, "setColor", SET_COLOR),
                ]);
            }
        }
        (CHOOSER, "getDragEnabled") => get!("dragEnabled", "Z"),
        (CHOOSER, "setDragEnabled") => {
            c.extend([
                LocalGet(1),
                If(EMPTY),
                static_call!("java/awt/GraphicsEnvironment", "isHeadless", "()Z"),
                If(EMPTY),
            ]);
            throw(
                Builtin::Desktop(crate::wasm::bytecode::desktop::Class::HeadlessException),
                l,
                &mut c,
            );
            c.extend([End, End]);
            put!("dragEnabled", "Z", LocalGet(1));
        }
        (CHOOSER, "getPreviewPanel") => get!("previewPanel", "Ljavax/swing/JComponent;"),
        (CHOOSER, "getChooserPanels" | "addChooserPanel" | "removeChooserPanel") => {
            let op = match key {
                "getChooserPanels" => 0,
                "addChooserPanel" => 1,
                _ => 2,
            };
            get!("chooserPanels", PANELS);
            c.extend([
                cast(arr),
                I32Const(op),
                if op == 0 {
                    RefNull(NULL_REF)
                } else {
                    LocalGet(1)
                },
                Call(l.import(Import::SwingChooserPanels)),
            ]);
            if op != 0 {
                locals.push(PAYLOAD);
                c.extend([LocalTee(2), RefIsNull, If(EMPTY)]);
                exceptions::throw_new_with_message(
                    l.exception(Builtin::IllegalArgumentException),
                    literal(l, "chooser panel not in this chooser"),
                    &mut c,
                );
                c.extend([
                    End,
                    LocalGet(0),
                    LocalGet(2),
                    invoke!(CHOOSER, "setChooserPanels", SET_PANELS),
                ]);
                if op == 2 {
                    c.push(LocalGet(1));
                }
            }
        }
        (CHOOSER, "setSelectionModel" | "setChooserPanels" | "setPreviewPanel") => {
            let (prop, ty) = match key {
                "setSelectionModel" => ("selectionModel", MODEL_TYPE),
                "setChooserPanels" => ("chooserPanels", PANELS),
                _ => ("previewPanel", "Ljavax/swing/JComponent;"),
            };
            locals.push(PAYLOAD);
            get!(prop, ty);
            c.push(LocalSet(2));
            if ty == PANELS {
                nonnull(1, l, &mut c);
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(1),
                    cast(arr),
                    I32Const(0),
                    RefNull(NULL_REF),
                    Call(l.import(Import::SwingChooserPanels)),
                    LocalSet(3),
                ]);
                put!(prop, ty, LocalGet(3));
                for (arg, k) in [(2, "uninstallChooserPanel"), (1, "installChooserPanel")] {
                    c.extend([
                        LocalGet(arg),
                        cast(arr),
                        LocalGet(0),
                        RefFunc(function!(PANEL_BASE, k, INSTALL)),
                        Call(l.import(Import::SwingNotifyPanels)),
                    ]);
                }
            } else {
                c.extend([LocalGet(1), LocalGet(2), RefEq, If(EMPTY), Return, End]);
                put!(prop, ty, LocalGet(1));
                if key == "setPreviewPanel" {
                    locals.push(PAYLOAD);
                    sync_preview!(LocalGet(0), 3, true);
                }
                if ty == MODEL_TYPE {
                    for (arg, k) in [(2, "removeChangeListener"), (1, "addChangeListener")] {
                        c.push(LocalGet(arg));
                        get!("relay", LISTENER_TYPE);
                        c.push(invoke!(API, k, CHANGE_DESC));
                    }
                    get!("relay", LISTENER_TYPE);
                    c.extend([
                        RefNull(NULL_REF),
                        invoke!(RELAY, "stateChanged", CHANGE_EVENT),
                    ]);
                }
            }
            c.extend([
                LocalGet(0),
                literal(l, prop),
                LocalGet(2),
                LocalGet(1),
                invoke!(
                    AWT,
                    "firePropertyChange",
                    "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V"
                ),
            ]);
        }
        _ => bail!("unhandled color chooser {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
