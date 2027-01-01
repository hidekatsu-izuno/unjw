//! The current look and feel and auxiliary instances belong to the guest
//! application's UIManager. Localized text is resolved by unjw-swing.
use super::*;
use unjw_swing::api::laf::*;
use unjw_swing::{INSTALLED, Theme};
const EMPTY: BlockType = BlockType::Empty;
const VECTOR: &str = "java/util/Vector";
const STRING: &str = "java/lang/String";
type Op = W<'static>;
fn literal<R: Read + Seek>(l: &mut Linker<R>, value: &str) -> Op {
    Call(
        l.string_literal(&value.encode_utf16().collect::<Vec<_>>())
            .1,
    )
}
fn allocate<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    name: &str,
    temp: u32,
    c: &mut Vec<Op>,
) -> Result<()> {
    let id = l.allocate(class, name)?;
    let init = l
        .construct(class, &method(name, "<init>", "()V"), id, id)?
        .context("look and feel initialization")?;
    c.extend([l.new_object(id), LocalTee(temp), Call(init), LocalGet(temp)]);
    Ok(())
}
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let owner = m.class.as_str();
    let key = m.name.as_str();
    if owner == unjw_swing::api::defaults::LAYERS
        || (owner == DEFAULTS && key != "getUI")
        || (owner == MANAGER
            && (matches!(
                key,
                "<init>"
                    | "get"
                    | "put"
                    | "getInstalledLookAndFeels"
                    | "setInstalledLookAndFeels"
                    | "installLookAndFeel"
                    | "createLookAndFeel"
            ) || key.contains("PropertyChange")
                || (key != "getString"
                    && unjw_swing::defaults::runtime::TYPES
                        .iter()
                        .any(|(k, _, _)| *k == key))))
    {
        return super::defaults::bind(l, class, m);
    }
    let mut c = vec![];
    let mut locals = vec![];
    if owner == unjw_swing::api::filechooser::widget::UI && key == "getDefaultButton" {
        nonnull(0, l, &mut c);
        c.extend([RefNull(NULL_REF), End]);
        return Ok(Body::new(locals, c));
    }
    let args = l.signature(&m.descriptor)?.params.len() as u32;
    macro_rules! invoke {
        ($owner:expr,$key:expr,$desc:expr) => {
            Call(
                l.virtual_call(class, &method($owner, $key, $desc), false)?
                    .0,
            )
        };
    }
    macro_rules! manager {
        ($key:expr,$desc:expr) => {
            Call(l.call(class, &method(MANAGER, $key, $desc), false)?)
        };
    }
    if matches!(
        owner,
        BASIC_SCROLL_BAR | METAL_SCROLL_BAR | SYNTH_SCROLL_BAR
    ) && key == "getPreferredSize"
    {
        return super::range_controls::bind(l, class, m);
    }
    if owner == MENU_DRAG || (owner == BASIC_ITEM && key == "doClick") {
        return super::basic_menu::bind(l, class, m);
    }
    if owner == LABEL_ACTION
        || (owner == BASIC_LABEL
            && matches!(
                key,
                "labelInputMap"
                    | "labelActionMap"
                    | "propertyChange"
                    | "installKeyboardActions"
                    | "uninstallKeyboardActions"
            ))
    {
        return super::label_keys::bind(l, class, m);
    }
    if matches!(owner, LAF | METAL | NIMBUS)
        && matches!(key, "getDisabledIcon" | "getDisabledSelectedIcon")
    {
        use unjw_swing::api::icon::{GRAY, IMAGE_ICON, IMAGE_RESOURCE, OCEAN};
        nonnull(0, l, &mut c);
        if key == "getDisabledSelectedIcon" {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                invoke!(LAF, "getDisabledIcon", DISABLED_ICON),
                End,
            ]);
            return Ok(Body::new(locals, c));
        }
        locals.extend([PAYLOAD, PAYLOAD]);
        let image = l.classes.load(IMAGE_ICON)?;
        if owner == NIMBUS {
            let synth = "javax/swing/plaf/synth/SynthIcon";
            let id = l.classes.load(synth)?;
            let ty = "java/awt/image/BufferedImage";
            let buf = l.allocate(class, ty)?;
            let init = l
                .construct(class, &method(ty, "<init>", "(III)V"), buf, buf)?
                .context("Nimbus icon")?;
            c.push(LocalGet(2));
            l.type_test(id, &mut c);
            c.extend([If(EMPTY), l.new_object(buf), LocalTee(3)]);
            for dimension in ["getIconWidth", "getIconHeight"] {
                c.extend([
                    LocalGet(2),
                    Call(
                        l.virtual_call(class, &method("javax/swing/Icon", dimension, "()I"), true)?
                            .0,
                    ),
                ]);
            }
            c.extend([
                I32Const(2),
                Call(init),
                LocalGet(3),
                invoke!(ty, "createGraphics", "()Ljava/awt/Graphics2D;"),
                LocalSet(4),
                LocalGet(2),
                LocalGet(1),
                LocalGet(4),
                I32Const(0),
                I32Const(0),
                Call(
                    l.virtual_call(
                        class,
                        &method(
                            "javax/swing/Icon",
                            "paintIcon",
                            "(Ljava/awt/Component;Ljava/awt/Graphics;II)V",
                        ),
                        true,
                    )?
                    .0,
                ),
                LocalGet(4),
                invoke!("java/awt/Graphics", "dispose", "()V"),
                Else,
            ]);
        }
        c.extend([
            LocalGet(2),
            RefTestNonNull(HeapType::Concrete(image)),
            I32Eqz,
            If(EMPTY),
            RefNull(NULL_REF),
            Return,
            End,
            LocalGet(2),
            invoke!(IMAGE_ICON, "getImage", "()Ljava/awt/Image;"),
            LocalSet(3),
        ]);
        if owner == NIMBUS {
            c.push(End);
        }
        let id = l.allocate(class, IMAGE_RESOURCE)?;
        let init = l
            .construct(
                class,
                &method(IMAGE_RESOURCE, "<init>", "(Ljava/awt/Image;)V"),
                id,
                id,
            )?
            .context("disabled icon")?;
        let (filter, method_name) = if owner == METAL {
            (OCEAN, "createDisabledImageImpl")
        } else {
            (GRAY, "createDisabledImage")
        };
        c.extend([
            Call(l.initialize(id)),
            l.new_object(id),
            LocalTee(4),
            LocalGet(3),
            Call(l.call(
                class,
                &method(filter, method_name, "(Ljava/awt/Image;)Ljava/awt/Image;"),
                false,
            )?),
            Call(init),
            LocalGet(4),
            End,
        ]);
        return Ok(Body::new(locals, c));
    }
    if owner == LAF
        && matches!(
            key,
            "installColors" | "installColorsAndFont" | "installBorder" | "uninstallBorder"
        )
    {
        use unjw_swing::api::{component::COMPONENT, resources::RESOURCE};
        nonnull(0, l, &mut c);
        locals.push(PAYLOAD);
        let res = l.classes.load(RESOURCE)?;
        let mut properties = vec![];
        if key == "installColorsAndFont" {
            properties.push(("Font", "java/awt/Font", 3));
        }
        if key.ends_with("Border") {
            properties.push(("Border", "javax/swing/border/Border", 1));
        } else {
            properties.push(("Background", "java/awt/Color", 1));
            properties.push(("Foreground", "java/awt/Color", 2));
        }
        for (prop, ty, arg) in properties {
            let owner = if prop == "Border" {
                COMPONENT
            } else {
                "java/awt/Component"
            };
            let getter = format!("get{prop}");
            let setter = format!("set{prop}");
            c.extend([
                LocalGet(0),
                invoke!(owner, &getter, &format!("()L{ty};")),
                LocalTee(args),
            ]);
            l.type_test(res, &mut c);
            if key != "uninstallBorder" {
                c.extend([LocalGet(args), RefIsNull, I32Or]);
            }
            c.extend([If(EMPTY), LocalGet(0)]);
            if key == "uninstallBorder" {
                c.push(RefNull(NULL_REF));
            } else {
                let name = if ty == "java/awt/Color" {
                    "getColor"
                } else {
                    &getter
                };
                c.extend([
                    LocalGet(arg),
                    manager!(name, &format!("(Ljava/lang/Object;)L{ty};")),
                ]);
            }
            c.extend([invoke!(owner, &setter, &format!("(L{ty};)V")), End]);
        }
        c.push(End);
        return Ok(Body::new(locals, c));
    }
    if (owner == BASIC_LABEL
        && matches!(
            key,
            "layoutCL"
                | "paintEnabledText"
                | "paintDisabledText"
                | "paint"
                | "getPreferredSize"
                | "getMinimumSize"
                | "getMaximumSize"
                | "getBaseline"
                | "getBaselineResizeBehavior"
        ))
        || (owner == METAL_LABEL && key == "paintDisabledText")
    {
        return super::basic_label::bind(l, class, m);
    }
    if owner != MANAGER
        && !matches!(
            key,
            "getSharedInstance" | "setSharedInstance" | "createUI" | "createUIs" | "uisToArray"
        )
    {
        nonnull(0, l, &mut c);
    }
    if owner == INFO {
        for (arg, name) in [(1, "Name"), (2, "ClassName")] {
            let idx = slot(l, class, m, owner, name, "Ljava/lang/String;")?;
            if key == "<init>" {
                c.extend([LocalGet(0), cast(class), LocalGet(arg), store(class, idx)]);
            } else if key.strip_prefix("get") == Some(name) {
                field(class, idx, 0, &mut c);
            }
        }
    } else if owner == MULTI && key == "getDefaults" {
        locals.push(PAYLOAD);
        allocate(l, class, DEFAULTS, 1, &mut c)?;
        let chars = l.classes.load("[C")?;
        c.extend([
            I32Const(0),
            l.new_array(chars),
            RefFunc(l.call(
                class,
                &method(STRING, "valueOf", "([C)Ljava/lang/String;"),
                false,
            )?),
            RefFunc(
                l.virtual_call(
                    class,
                    &method(
                        "java/util/Hashtable",
                        "put",
                        "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
                    ),
                    false,
                )?
                .0,
            ),
            Call(l.import(Import::SwingMultiDefaults)),
            LocalGet(1),
        ]);
    } else if owner == MULTI && key == "createUIs" {
        c.extend([
            LocalGet(0),
            LocalGet(1),
            LocalGet(2),
            manager!("getDefaults", GET_DEFAULTS),
            RefFunc(l.call(
                class,
                &method(
                    MANAGER,
                    "getAuxiliaryLookAndFeels",
                    "()[Ljavax/swing/LookAndFeel;",
                ),
                false,
            )?),
        ]);
        for (ty, name, desc) in [
            (LAF, "getDefaults", GET_DEFAULTS),
            (DEFAULTS, "getUI", GET_UI),
            (VECTOR, "size", "()I"),
            (VECTOR, "elementAt", "(I)Ljava/lang/Object;"),
            (VECTOR, "addElement", "(Ljava/lang/Object;)V"),
        ] {
            c.push(RefFunc(
                l.virtual_call(class, &method(ty, name, desc), false)?.0,
            ));
        }
        c.push(Call(l.import(Import::SwingCreateUIs)));
    } else if owner == MULTI && key == "uisToArray" {
        let array = l.classes.load(UI_ARRAY)?;
        locals.extend([ValType::I32, PAYLOAD]);
        c.extend([
            LocalGet(0),
            RefIsNull,
            If(EMPTY),
            I32Const(0),
            l.new_array(array),
            Return,
            End,
            LocalGet(0),
            invoke!(VECTOR, "size", "()I"),
            LocalTee(1),
            I32Eqz,
            If(EMPTY),
            RefNull(NULL_REF),
            Return,
            End,
            LocalGet(0),
            LocalGet(1),
            l.new_array(array),
            LocalTee(2),
            invoke!(VECTOR, "copyInto", "([Ljava/lang/Object;)V"),
            LocalGet(2),
        ]);
    } else if multi_parent(owner).is_some() {
        let idx = slot(l, class, m, owner, "uis", DELEGATES)?;
        match key {
            "<init>" => {
                locals.push(PAYLOAD);
                c.extend([LocalGet(0), cast(class)]);
                allocate(l, class, VECTOR, 1, &mut c)?;
                c.push(store(class, idx));
            }
            "createUI" => {
                locals.push(PAYLOAD);
                allocate(l, class, owner, 1, &mut c)?;
                field(class, idx, 1, &mut c);
                c.extend([
                    LocalGet(0),
                    Call(l.call(class, &method(MULTI, "createUIs", CREATE_UIS), false)?),
                ]);
            }
            "getUIs" => {
                field(class, idx, 0, &mut c);
                c.push(Call(l.call(
                    class,
                    &method(MULTI, "uisToArray", UIS_TO_ARRAY),
                    false,
                )?));
            }
            _ => {
                let parent = multi_parent(owner).unwrap();
                let target = if COMPONENT_METHODS.contains(&(key, m.descriptor.as_str())) {
                    UI
                } else {
                    parent
                };
                let sig = l.signature(&m.descriptor)?;
                let mut refs = Vec::new();
                let mut ints = Vec::new();
                for (i, ty) in sig.params.iter().enumerate() {
                    let value = LocalGet(i as u32 + 1);
                    match ty {
                        Value::Int => ints.push(value),
                        Value::Ref(_) => refs.push(value),
                        _ => bail!("unsupported multi delegate parameter {ty:?}"),
                    }
                }
                ensure!(
                    refs.len() <= 3 && ints.len() <= 2,
                    "unsupported multi UI method {m:?}"
                );
                field(class, idx, 0, &mut c);
                c.extend(
                    refs.into_iter()
                        .chain(std::iter::repeat_with(|| RefNull(NULL_REF)))
                        .take(3),
                );
                c.extend(
                    ints.into_iter()
                        .chain(std::iter::repeat_with(|| I32Const(0)))
                        .take(2),
                );
                for (ty, name, desc) in [
                    (VECTOR, "size", "()I"),
                    (VECTOR, "elementAt", "(I)Ljava/lang/Object;"),
                    (target, key, m.descriptor.as_str()),
                ] {
                    c.push(RefFunc(
                        l.virtual_call(class, &method(ty, name, desc), false)?.0,
                    ));
                }
                c.push(Call(l.import(Import::SwingDispatchUI)));
                match sig.result {
                    None => c.extend([W::Drop, W::Drop]),
                    Some(Value::Ref(_)) => c.push(W::Drop),
                    Some(Value::Int) => {
                        locals.push(ValType::I32);
                        c.extend([LocalSet(args + 1), W::Drop, LocalGet(args + 1)]);
                    }
                    _ => bail!("unsupported multi UI method result {m:?}"),
                }
            }
        }
    } else if owner == FACTORY {
        match key {
            "<init>" => {}
            "getSharedInstance" | "setSharedInstance" => {
                let index = l
                    .field(
                        class,
                        m,
                        &FieldRef {
                            class: FACTORY.into(),
                            name: "factory".into(),
                            descriptor: "Ljavax/swing/PopupFactory;".into(),
                        },
                        true,
                        true,
                    )?
                    .index;
                if key == "getSharedInstance" {
                    locals.push(PAYLOAD);
                    c.extend([GlobalGet(index), RefIsNull, If(EMPTY)]);
                    allocate(l, class, FACTORY, 0, &mut c)?;
                    c.extend([GlobalSet(index), End, GlobalGet(index)]);
                } else {
                    require_popup_arg(l, 0, "PopupFactory can not be null", &mut c);
                    c.extend([LocalGet(0), GlobalSet(index)]);
                }
            }
            "getPopup" if m.descriptor == GET_POPUP => {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    LocalGet(3),
                    LocalGet(4),
                    I32Const(0),
                    invoke!(FACTORY, "getPopup", GET_HEAVY),
                ]);
            }
            "getPopup" => {
                require_popup_arg(
                    l,
                    2,
                    "Popup.getPopup must be passed non-null contents",
                    &mut c,
                );
                let popup = l.allocate(class, POPUP)?;
                let init = l
                    .construct(class, &method(POPUP, "<init>", POPUP_INIT), popup, popup)?
                    .context("headless popup")?;
                locals.push(PAYLOAD);
                c.extend([
                    l.new_object(popup),
                    LocalTee(6),
                    LocalGet(1),
                    LocalGet(2),
                    LocalGet(3),
                    LocalGet(4),
                    Call(init),
                    LocalGet(6),
                ]);
            }
            _ => bail!("unknown popup factory method {m:?}"),
        }
    } else if owner == POPUP {
        // In a headless application the popup has no native peer. Custom
        // popup subclasses still receive virtual show and hide calls.
        match key {
            "<init>" if m.descriptor == POPUP_INIT => {
                require_popup_arg(l, 2, "Contents must be non-null", &mut c)
            }
            "<init>" | "show" | "hide" => {}
            _ => bail!("unknown popup method {m:?}"),
        }
    } else if owner == "javax/swing/plaf/basic/BasicPopupMenuUI" && key == "isPopupTrigger" {
        c.extend([
            LocalGet(1),
            invoke!("java/awt/AWTEvent", "getID", "()I"),
            LocalGet(1),
            invoke!("java/awt/event/InputEvent", "getModifiers", "()I"),
            Call(l.import(Import::SwingPopupTrigger)),
        ]);
    } else if owner == POPUP_UI && key != "<init>" {
        if key == "isPopupTrigger" {
            c.extend([
                LocalGet(1),
                invoke!("java/awt/event/MouseEvent", "isPopupTrigger", "()Z"),
            ]);
        } else {
            c.extend([
                Call(l.call(
                    class,
                    &method(FACTORY, "getSharedInstance", GET_FACTORY),
                    false,
                )?),
                LocalGet(1),
                invoke!(
                    "javax/swing/JPopupMenu",
                    "getInvoker",
                    "()Ljava/awt/Component;"
                ),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                invoke!(FACTORY, "getPopup", GET_POPUP),
            ]);
        }
    } else if owner == TEXT_DELEGATE && key != "<init>" {
        match key {
            "getToolTipText"=>c.push(RefNull(NULL_REF)),
            "modelToView2D"=>c.extend([LocalGet(0),LocalGet(1),LocalGet(2),LocalGet(3),invoke!(TEXT_DELEGATE,"modelToView","(Ljavax/swing/text/JTextComponent;ILjavax/swing/text/Position$Bias;)Ljava/awt/Rectangle;")]),
            "viewToModel2D"|"getToolTipText2D"=>{
                let point=l.allocate(class,"java/awt/Point")?;
                let init=l.construct(class,&method("java/awt/Point","<init>","(II)V"),point,point)?.context("text UI point")?;
                locals.push(PAYLOAD);
                c.extend([l.new_object(point),LocalTee(args+1),LocalGet(2),invoke!("java/awt/geom/Point2D","getX","()D"),I32TruncSatF64S,
                LocalGet(2),invoke!("java/awt/geom/Point2D","getY","()D"),I32TruncSatF64S,Call(init),LocalGet(0),LocalGet(1),LocalGet(args+1)]);
                if key=="viewToModel2D" {
                    c.extend([LocalGet(3),invoke!(TEXT_DELEGATE,"viewToModel","(Ljavax/swing/text/JTextComponent;Ljava/awt/Point;[Ljavax/swing/text/Position$Bias;)I")]);
                } else {
                    c.push(invoke!(TEXT_DELEGATE,"getToolTipText","(Ljavax/swing/text/JTextComponent;Ljava/awt/Point;)Ljava/lang/String;"));
                }
            }
            _=>bail!("unknown text UI method {m:?}"),
        }
    } else if owner == BASIC_LABEL && matches!(key, "installUI" | "uninstallUI") {
        let prefix = if key == "installUI" {
            "install"
        } else {
            "uninstall"
        };
        for which in ["Defaults", "Components", "Listeners", "KeyboardActions"] {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                invoke!(
                    owner,
                    &format!("{prefix}{which}"),
                    "(Ljavax/swing/JLabel;)V"
                ),
            ]);
        }
    } else if owner == BASIC_LABEL && key == "installDefaults" {
        c.extend([LocalGet(1),literal(l,"Label.background"),literal(l,"Label.foreground"),literal(l,"Label.font"),
            Call(l.call(class,&method(LAF,"installColorsAndFont","(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V"),false)?)]);
    } else if owner == BASIC_LABEL && matches!(key, "installListeners" | "uninstallListeners") {
        let op = if key == "installListeners" {
            "addPropertyChangeListener"
        } else {
            "removePropertyChangeListener"
        };
        c.extend([
            LocalGet(1),
            LocalGet(0),
            invoke!(
                "java/awt/Component",
                op,
                "(Ljava/beans/PropertyChangeListener;)V"
            ),
        ]);
    } else if owner == BASIC_LABEL && matches!(key, "installComponents" | "uninstallComponents") {
        c.push(LocalGet(1));
        if key == "installComponents" {
            c.extend([
                LocalGet(1),
                invoke!("javax/swing/JLabel", "getText", "()Ljava/lang/String;"),
            ]);
        } else {
            c.push(literal(l, ""));
        }
        c.push(Call(l.call(
            class,
            &method(
                unjw_swing::api::basic_html::HTML,
                "updateRenderer",
                "(Ljavax/swing/JComponent;Ljava/lang/String;)V",
            ),
            false,
        )?));
        if key == "installComponents" {
            c.extend([
                LocalGet(1),
                I32Const(1),
                invoke!("javax/swing/JComponent", "setInheritsPopupMenu", "(Z)V"),
            ]);
        }
    } else if owner == BASIC_LABEL && key == "uninstallDefaults" {
    } else if owner == UI {
        match key {
            "createUI" => exceptions::throw_new_with_message(
                l.exception(Builtin::Error),literal(l,"ComponentUI.createUI not implemented."),&mut c),
            "<init>" | "installUI" | "uninstallUI" | "paint" => {}
            "getBaseline" | "getBaselineResizeBehavior" => {
                c.extend([LocalGet(1), RefIsNull, If(EMPTY)]);
                exceptions::throw_new_with_message(
                    l.exception(Builtin::NullPointerException),
                    literal(l, "Component must be non-null"),
                    &mut c,
                );
                c.push(End);
                if key == "getBaseline" {
                    c.extend([
                        LocalGet(2),
                        LocalGet(3),
                        I32Or,
                        I32Const(0),
                        I32LtS,
                        If(EMPTY),
                    ]);
                    exceptions::throw_new_with_message(
                        l.exception(Builtin::IllegalArgumentException),
                        literal(l, "Width and height must be >= 0"),
                        &mut c,
                    );
                    c.extend([End, I32Const(-1)]);
                } else {
                    let kind = Builtin::Desktop(
                        crate::wasm::bytecode::desktop::Class::BaselineResizeBehavior,
                    );
                    let id = l.classes.load_builtin(kind);
                    c.extend([
                        Call(l.initialize(id)),
                        GlobalGet(l.object_constant(kind, "OTHER").index),
                    ]);
                }
            }
            "getPreferredSize" => c.push(RefNull(NULL_REF)),
            "getMinimumSize" | "getMaximumSize" => c.extend([
                LocalGet(0),
                LocalGet(1),
                invoke!(
                    UI,
                    "getPreferredSize",
                    "(Ljavax/swing/JComponent;)Ljava/awt/Dimension;"
                ),
            ]),
            "contains" => c.extend([
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                invoke!("java/awt/Component", "inside", "(II)Z"),
            ]),
            "update" => {
                c.extend([LocalGet(0), LocalGet(1), LocalGet(2)]);
                for (ty, name, desc) in [
                    ("javax/swing/JComponent", "isOpaque", "()Z"),
                    ("java/awt/Component", "getBackground", "()Ljava/awt/Color;"),
                    ("java/awt/Component", "getWidth", "()I"),
                    ("java/awt/Component", "getHeight", "()I"),
                    ("java/awt/Graphics", "setColor", "(Ljava/awt/Color;)V"),
                    ("java/awt/Graphics", "fillRect", "(IIII)V"),
                    (
                        UI,
                        "paint",
                        "(Ljava/awt/Graphics;Ljavax/swing/JComponent;)V",
                    ),
                ] {
                    c.push(RefFunc(
                        l.virtual_call(class, &method(ty, name, desc), false)?.0,
                    ));
                }
                c.push(Call(l.import(Import::SwingUIUpdate)));
            }
            "getAccessibleChildrenCount" => c.extend([
                LocalGet(1),
                invoke!("java/awt/Container", "getComponentCount", "()I"),
            ]),
            "getAccessibleChild" => {
                let accessible = l.classes.load("javax/accessibility/Accessible")?;
                c.extend([
                    LocalGet(2),
                    LocalGet(1),
                    invoke!("java/awt/Container", "getComponentCount", "()I"),
                    I32GeU,
                    If(EMPTY),
                    RefNull(NULL_REF),
                    Return,
                    End,
                    LocalGet(1),
                    LocalGet(2),
                    invoke!(
                        "java/awt/Container",
                        "getComponent",
                        "(I)Ljava/awt/Component;"
                    ),
                    LocalTee(1),
                    RefTestNonNull(HeapType::Concrete(accessible)),
                    If(BlockType::Result(PAYLOAD)),
                    LocalGet(1),
                    Else,
                    RefNull(NULL_REF),
                    End,
                ]);
            }
            _ => bail!("unknown UI method {m:?}"),
        }
    } else if owner == DEFAULTS {
        locals.extend([PAYLOAD, PAYLOAD, ValType::I32]);
        let synth = l.classes.load(SYNTH)?;
        c.extend([
            LocalGet(1),
            invoke!("javax/swing/JComponent", "getUIClassID", GET_TEXT),
            LocalSet(2),
            manager!("getLookAndFeel", GET_LAF),
            RefTestNonNull(HeapType::Concrete(synth)),
            LocalSet(4),
        ]);
        for (id, metal, synth) in UI_CLASSES {
            c.extend([
                literal(l, id),
                LocalGet(2),
                invoke!(STRING, "equals", "(Ljava/lang/Object;)Z"),
                If(EMPTY),
                LocalGet(4),
                If(EMPTY),
            ]);
            if id == "InternalFrameUI" {
                c.extend([
                    LocalGet(1),
                    Call(l.call(class, &method(synth, "createUI", GET_UI), false)?),
                ]);
            } else {
                allocate(l, class, synth, 3, &mut c)?;
            }
            c.push(Return);
            c.push(End);
            if matches!(
                id,
                "InternalFrameUI"
                    | "ToolTipUI"
                    | "PanelUI"
                    | "ViewportUI"
                    | "ButtonUI"
                    | "ToggleButtonUI"
                    | "RadioButtonUI"
                    | "CheckBoxUI"
            ) {
                c.extend([
                    LocalGet(1),
                    Call(l.call(class, &method(metal, "createUI", GET_UI), false)?),
                ]);
            } else {
                allocate(l, class, metal, 3, &mut c)?;
            }
            c.extend([Return, End]);
        }
        c.push(RefNull(NULL_REF));
    } else if owner == MANAGER {
        let global = |l: &mut Linker<R>, name: &str, ty: &str| -> Result<u32> {
            Ok(l.field(
                class,
                m,
                &FieldRef {
                    class: MANAGER.into(),
                    name: name.into(),
                    descriptor: ty.into(),
                },
                true,
                true,
            )?
            .index)
        };
        match key {
            "getCrossPlatformLookAndFeelClassName" | "getSystemLookAndFeelClassName" => {
                let system = key == "getSystemLookAndFeelClassName";
                locals.push(PAYLOAD);
                c.extend([
                    literal(
                        l,
                        if system {
                            "swing.systemlaf"
                        } else {
                            "swing.crossplatformlaf"
                        },
                    ),
                    Call(l.call(
                        class,
                        &method(
                            "java/lang/System",
                            "getProperty",
                            "(Ljava/lang/String;)Ljava/lang/String;",
                        ),
                        false,
                    )?),
                    LocalTee(0),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(0),
                    Return,
                    End,
                ]);
                c.push(if system {
                    manager!("getCrossPlatformLookAndFeelClassName", GET_TEXT)
                } else {
                    literal(l, Theme::Metal.class())
                });
            }
            "getLookAndFeel" => {
                let look = global(l, "look", "Ljavax/swing/LookAndFeel;")?;
                locals.push(PAYLOAD);
                c.extend([GlobalGet(look), RefIsNull, If(EMPTY)]);
                allocate(l, class, METAL, 0, &mut c)?;
                c.extend([
                    GlobalSet(look),
                    GlobalGet(look),
                    invoke!(LAF, "initialize", "()V"),
                    End,
                    GlobalGet(look),
                ]);
            }
            "setLookAndFeel" if m.descriptor == SET_LAF => {
                let look = global(l, "look", "Ljavax/swing/LookAndFeel;")?;
                let support = global(
                    l,
                    "changeSupport",
                    unjw_swing::api::tree_selection::PROP_DESC,
                )?;
                locals.push(PAYLOAD);
                c.extend([
                    GlobalGet(look),
                    LocalSet(1),
                    GlobalGet(look),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    GlobalGet(look),
                    invoke!(LAF, "uninitialize", "()V"),
                    End,
                    LocalGet(0),
                    GlobalSet(look),
                    RefNull(NULL_REF),
                    Call(l.call(
                        class,
                        &method(
                            unjw_swing::api::lookup::LOOKUP,
                            "setDefaultLookup",
                            unjw_swing::api::lookup::INSTALL,
                        ),
                        false,
                    )?),
                    LocalGet(0),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(0),
                    invoke!(LAF, "initialize", "()V"),
                    End,
                ]);
                use unjw_swing::api::defaults::TABLES;
                let tables = global(l, "tables", TABLES)?;
                let array = l.classes.load(TABLES)?;
                c.extend([
                    GlobalGet(tables),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    GlobalGet(tables),
                    cast(array),
                    I32Const(0),
                    LocalGet(0),
                    RefIsNull,
                    If(BlockType::Result(PAYLOAD)),
                    RefNull(NULL_REF),
                    Else,
                    LocalGet(0),
                    invoke!(LAF, "getDefaults", GET_DEFAULTS),
                    End,
                    ArraySet(array),
                    End,
                ]);
                c.extend([
                    GlobalGet(support),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    GlobalGet(support),
                    literal(l, "lookAndFeel"),
                    LocalGet(1),
                    LocalGet(0),
                    invoke!(
                        "java/beans/PropertyChangeSupport",
                        "firePropertyChange",
                        "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V"
                    ),
                    End,
                ]);
            }
            "setLookAndFeel" => {
                nonnull(0, l, &mut c);
                locals.push(PAYLOAD);
                for theme in INSTALLED.into_iter().chain([Theme::Synth, Theme::Multi]) {
                    c.extend([
                        LocalGet(0),
                        literal(l, theme.class()),
                        invoke!(STRING, "equals", "(Ljava/lang/Object;)Z"),
                        If(EMPTY),
                    ]);
                    allocate(l, class, &theme.class().replace('.', "/"), 1, &mut c)?;
                    c.extend([manager!("setLookAndFeel", SET_LAF), Return, End]);
                }
                throw(Builtin::ClassNotFoundException, l, &mut c);
            }
            "getDefaults" | "getLookAndFeelDefaults" => {
                use unjw_swing::api::defaults::{LAYER_CTOR, LAYERS, TABLES};
                let tables = global(l, "tables", TABLES)?;
                let combined = global(l, "combined", "Ljavax/swing/UIDefaults;")?;
                let array = l.classes.load(TABLES)?;
                let ty = l.allocate(class, LAYERS)?;
                let init = l
                    .construct(class, &method(LAYERS, "<init>", LAYER_CTOR), ty, ty)?
                    .context("application UI defaults")?;
                locals.push(PAYLOAD);
                c.extend([
                    GlobalGet(tables),
                    RefIsNull,
                    If(EMPTY),
                    I32Const(1),
                    l.new_array(array),
                    GlobalSet(tables),
                    l.new_object(ty),
                    LocalTee(0),
                    GlobalGet(tables),
                    Call(init),
                    LocalGet(0),
                    GlobalSet(combined),
                    GlobalGet(tables),
                    cast(array),
                    I32Const(0),
                    manager!("getLookAndFeel", GET_LAF),
                    invoke!(LAF, "getDefaults", GET_DEFAULTS),
                    ArraySet(array),
                    End,
                ]);
                if key == "getDefaults" {
                    c.push(GlobalGet(combined));
                } else {
                    c.extend([GlobalGet(tables), cast(array), I32Const(0), ArrayGet(array)]);
                }
            }
            "getString" => {
                let chars = l.classes.load("[C")?;
                let string = l.classes.load(STRING)?;
                let synth = l.classes.load(SYNTH)?;
                locals.push(PAYLOAD);
                c.extend([LocalGet(0)]);
                if args == 2 {
                    c.extend([
                        LocalGet(1),
                        manager!("get", unjw_swing::api::defaults::LOCALIZED),
                    ]);
                } else {
                    c.push(manager!("get", unjw_swing::api::defaults::GET));
                }
                c.extend([
                    LocalTee(args),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(args),
                    RefTestNonNull(HeapType::Concrete(string)),
                    If(EMPTY),
                    LocalGet(args),
                    Return,
                    End,
                    RefNull(NULL_REF),
                    Return,
                    End,
                    LocalGet(0),
                    invoke!("java/lang/Object", "toString", GET_TEXT),
                    invoke!(STRING, "toCharArray", "()[C"),
                    cast(chars),
                ]);
                let default = Call(l.call(
                    class,
                    &method("java/util/Locale", "getDefault", "()Ljava/util/Locale;"),
                    false,
                )?);
                if args == 2 {
                    c.extend([
                        LocalGet(1),
                        RefIsNull,
                        If(BlockType::Result(PAYLOAD)),
                        default,
                        Else,
                        LocalGet(1),
                        End,
                    ]);
                } else {
                    c.push(default);
                }
                c.extend([
                    invoke!("java/util/Locale", "toString", GET_TEXT),
                    invoke!(STRING, "toCharArray", "()[C"),
                    cast(chars),
                    manager!("getLookAndFeel", GET_LAF),
                    RefTestNonNull(HeapType::Concrete(synth)),
                    Call(l.import(Import::SwingResource)),
                    LocalTee(args),
                    RefIsNull,
                    If(EMPTY),
                    RefNull(NULL_REF),
                    Return,
                    End,
                    LocalGet(args),
                    Call(l.call(
                        class,
                        &method(STRING, "valueOf", "([C)Ljava/lang/String;"),
                        false,
                    )?),
                ]);
            }
            "addAuxiliaryLookAndFeel"
            | "removeAuxiliaryLookAndFeel"
            | "getAuxiliaryLookAndFeels" => {
                let aux = global(l, "aux", "Ljava/util/Vector;")?;
                locals.push(PAYLOAD);
                c.extend([GlobalGet(aux), RefIsNull, If(EMPTY)]);
                allocate(l, class, VECTOR, args, &mut c)?;
                c.extend([GlobalSet(aux), End]);
                if key == "addAuxiliaryLookAndFeel" {
                    c.extend([
                        LocalGet(0),
                        invoke!(LAF, "isSupportedLookAndFeel", "()Z"),
                        GlobalGet(aux),
                        LocalGet(0),
                        invoke!(VECTOR, "contains", "(Ljava/lang/Object;)Z"),
                        I32Eqz,
                        I32And,
                        If(EMPTY),
                        GlobalGet(aux),
                        LocalGet(0),
                        invoke!(VECTOR, "addElement", "(Ljava/lang/Object;)V"),
                        LocalGet(0),
                        invoke!(LAF, "initialize", "()V"),
                        End,
                    ]);
                } else if key == "removeAuxiliaryLookAndFeel" {
                    c.extend([
                        GlobalGet(aux),
                        LocalGet(0),
                        invoke!(VECTOR, "removeElement", "(Ljava/lang/Object;)Z"),
                        If(EMPTY),
                        LocalGet(0),
                        invoke!(LAF, "uninitialize", "()V"),
                        I32Const(1),
                        Return,
                        End,
                        I32Const(0),
                    ]);
                } else {
                    let array = l.classes.load("[Ljavax/swing/LookAndFeel;")?;
                    c.extend([
                        GlobalGet(aux),
                        invoke!(VECTOR, "isEmpty", "()Z"),
                        If(EMPTY),
                        RefNull(NULL_REF),
                        Return,
                        End,
                        GlobalGet(aux),
                        invoke!(VECTOR, "size", "()I"),
                        l.new_array(array),
                        LocalSet(0),
                        GlobalGet(aux),
                        LocalGet(0),
                        invoke!(VECTOR, "copyInto", "([Ljava/lang/Object;)V"),
                        LocalGet(0),
                    ]);
                }
            }
            "getUI" => {
                let aux = global(l, "aux", "Ljava/util/Vector;")?;
                c.extend([
                    GlobalGet(aux),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    GlobalGet(aux),
                    invoke!(VECTOR, "isEmpty", "()Z"),
                    I32Eqz,
                    If(EMPTY),
                ]);
                for (ty, wrapper) in MULTI_COMPONENTS {
                    let component = l.classes.load(ty)?;
                    c.extend([
                        LocalGet(0),
                        RefTestNonNull(HeapType::Concrete(component)),
                        If(EMPTY),
                        LocalGet(0),
                        Call(l.call(class, &method(wrapper, "createUI", GET_UI), false)?),
                        Return,
                        End,
                    ]);
                }
                c.extend([
                    End,
                    End,
                    manager!("getDefaults", GET_DEFAULTS),
                    LocalGet(0),
                    invoke!(DEFAULTS, "getUI", GET_UI),
                ]);
            }
            _ => bail!("unknown UIManager operation"),
        }
    } else if key == "getDefaults" {
        let cache = slot(l, class, m, LAF, "defaults", "Ljavax/swing/UIDefaults;")?;
        locals.push(PAYLOAD);
        field(class, cache, 0, &mut c);
        c.extend([RefIsNull, If(EMPTY), LocalGet(0), cast(class)]);
        allocate(l, class, DEFAULTS, 1, &mut c)?;
        c.push(store(class, cache));
        title_defaults(l, class, &mut locals, &mut c)?;
        super::metal_buttons::defaults(l, class, &mut c)?;
        c.push(End);
        field(class, cache, 0, &mut c);
    } else if !matches!(key, "<init>" | "initialize" | "uninitialize") {
        let theme = match owner {
            METAL => Theme::Metal,
            NIMBUS => Theme::Nimbus,
            SYNTH => Theme::Synth,
            MULTI => Theme::Multi,
            _ => bail!("unknown look and feel"),
        };
        c.push(match key {
            "getName" => literal(l, theme.name()),
            "getID" => literal(l, theme.id()),
            "getDescription" => literal(l, theme.description()),
            "isSupportedLookAndFeel" => I32Const(1),
            _ => I32Const(0),
        });
    }
    c.push(End);
    Ok(Body::new(locals, c))
}

fn require_popup_arg<R: Read + Seek>(l: &mut Linker<R>, arg: u32, message: &str, c: &mut Vec<Op>) {
    c.extend([LocalGet(arg), RefIsNull, If(EMPTY)]);
    exceptions::throw_new_with_message(
        l.exception(Builtin::IllegalArgumentException),
        literal(l, message),
        c,
    );
    c.push(End);
}

pub(super) fn title_defaults<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    locals: &mut Vec<ValType>,
    c: &mut Vec<Op>,
) -> Result<()> {
    use unjw_swing::api::resources::{BORDER_UI, COLOR, FONT, LINE_UI, LOWERED};
    let put = Call(
        l.virtual_call(
            class,
            &method(
                "java/util/Hashtable",
                "put",
                "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
            ),
            false,
        )?
        .0,
    );
    let color = l.allocate(class, COLOR)?;
    let font = l.allocate(class, FONT)?;
    let border = l.allocate(class, LINE_UI)?;
    let nimbus = l.classes.load(NIMBUS)?;
    let lowered = l.allocate(nimbus, LOWERED)?;
    let init_lowered = l
        .construct(nimbus, &method(LOWERED, "<init>", "()V"), lowered, lowered)?
        .context("Nimbus lowered border")?;
    let wrapper = l.allocate(class, BORDER_UI)?;
    let init_wrapper = l
        .construct(
            class,
            &method(BORDER_UI, "<init>", "(Ljavax/swing/border/Border;)V"),
            wrapper,
            wrapper,
        )?
        .context("Nimbus title border")?;
    let init_color = l
        .construct(class, &method(COLOR, "<init>", "(I)V"), color, color)?
        .context("UI color")?;
    let init_font = l
        .construct(
            class,
            &method(FONT, "<init>", "(Ljava/lang/String;II)V"),
            font,
            font,
        )?
        .context("UI font")?;
    let init_border = l
        .construct(
            class,
            &method(LINE_UI, "<init>", "(Ljava/awt/Color;)V"),
            border,
            border,
        )?
        .context("UI border")?;
    locals.extend([PAYLOAD, PAYLOAD]);
    let theme = unjw_swing::plaf::metal::OCEAN_THEME;
    for (key, metal, nimbus_color) in [
        ("Panel.foreground", theme.black, 0x000000),
        ("Panel.background", theme.secondary[2], 0xd6d9df),
        ("ToolTip.foreground", theme.black, 0x000000),
        ("ToolTip.background", theme.primary[2], 0xc8ddf2),
        ("Label.foreground", theme.black, 0x000000),
        ("Label.background", theme.secondary[2], 0xd6d9df),
        ("Label.disabledForeground", theme.secondary[1], 0x8e8f91),
    ] {
        c.extend([
            l.new_object(color),
            LocalTee(2),
            I32Const(nimbus_color),
            I32Const(metal as i32),
            LocalGet(0),
            RefTestNonNull(HeapType::Concrete(nimbus)),
            Select,
            Call(init_color),
            LocalGet(1),
            literal(l, key),
            LocalGet(2),
            put.clone(),
            Drop,
        ]);
    }
    c.extend([
        l.new_object(font),
        LocalTee(2),
        LocalGet(0),
        RefTestNonNull(HeapType::Concrete(nimbus)),
        If(BlockType::Result(PAYLOAD)),
        literal(l, "SansSerif"),
        Else,
        literal(l, "Dialog"),
        End,
        I32Const(0),
        I32Const(12),
        Call(init_font),
        LocalGet(1),
        literal(l, "Panel.font"),
        LocalGet(2),
        put.clone(),
        Drop,
        LocalGet(1),
        literal(l, "ToolTip.font"),
        LocalGet(2),
        put.clone(),
        Drop,
    ]);
    let empty = unjw_swing::api::resources::EMPTY_UI;
    let empty_ty = l.allocate(class, empty)?;
    let empty_init = l
        .construct(
            class,
            &method(empty, "<init>", "(IIII)V"),
            empty_ty,
            empty_ty,
        )?
        .context("Nimbus tooltip margins")?;
    c.extend([
        LocalGet(0),
        RefTestNonNull(HeapType::Concrete(nimbus)),
        If(EMPTY),
        l.new_object(empty_ty),
        LocalTee(3),
        I32Const(4),
        I32Const(4),
        I32Const(4),
        I32Const(4),
        Call(empty_init),
        Else,
        l.new_object(color),
        LocalTee(2),
        I32Const(theme.primary[0] as i32),
        Call(init_color),
        l.new_object(border),
        LocalTee(3),
        LocalGet(2),
        Call(init_border),
        End,
        LocalGet(1),
        literal(l, "ToolTip.border"),
        LocalGet(3),
        put.clone(),
        Drop,
    ]);
    c.extend([
        l.new_object(font),
        LocalTee(2),
        LocalGet(0),
        RefTestNonNull(HeapType::Concrete(nimbus)),
        If(BlockType::Result(PAYLOAD)),
        literal(l, "SansSerif"),
        Else,
        literal(l, "Dialog"),
        End,
        LocalGet(0),
        RefTestNonNull(HeapType::Concrete(nimbus)),
        I32Eqz,
        I32Const(12),
        Call(init_font),
        LocalGet(1),
        literal(l, "Label.font"),
        LocalGet(2),
        put.clone(),
        Drop,
    ]);
    c.extend([
        l.new_object(font),
        LocalTee(2),
        LocalGet(0),
        RefTestNonNull(HeapType::Concrete(nimbus)),
        If(BlockType::Result(PAYLOAD)),
        literal(l, "SansSerif"),
        Else,
        literal(l, "Dialog"),
        End,
        I32Const(1),
        I32Const(12),
        Call(init_font),
        LocalGet(1),
        literal(l, "TitledBorder.font"),
        LocalGet(2),
        put.clone(),
        Drop,
        l.new_object(color),
        LocalTee(2),
        I32Const(0x3b3b3b),
        I32Const(unjw_swing::plaf::metal::OCEAN_THEME.black as i32),
        LocalGet(0),
        RefTestNonNull(HeapType::Concrete(nimbus)),
        Select,
        Call(init_color),
        LocalGet(1),
        literal(l, "TitledBorder.titleColor"),
        LocalGet(2),
        put.clone(),
        Drop,
        LocalGet(0),
        RefTestNonNull(HeapType::Concrete(nimbus)),
        If(EMPTY),
        l.new_object(lowered),
        LocalTee(2),
        Call(init_lowered),
        l.new_object(wrapper),
        LocalTee(3),
        LocalGet(2),
        Call(init_wrapper),
        LocalGet(1),
        literal(l, "TitledBorder.position"),
        literal(l, "ABOVE_TOP"),
        put.clone(),
        Drop,
        Else,
        l.new_object(color),
        LocalTee(2),
        I32Const(unjw_swing::plaf::metal::OCEAN_THEME.secondary[1] as i32),
        Call(init_color),
        l.new_object(border),
        LocalTee(3),
        LocalGet(2),
        Call(init_border),
        End,
        LocalGet(1),
        literal(l, "TitledBorder.border"),
        LocalGet(3),
        put,
        Drop,
    ]);
    Ok(())
}
