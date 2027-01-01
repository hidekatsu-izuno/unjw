//! Install panels through the chooser UI so replacing a delegate also
//! replaces the model subscription and honors application factories.
use super::*;
use unjw_swing::api::{
    color_ui as u, colorchooser as cc,
    component::{COMPONENT as JC, PANEL},
    laf::LAF,
    spinner::{CHANGE_DESC, CHANGE_EVENT},
    tabbed::PANE as TABS,
};
const AWT: &str = "java/awt/Component";
const CON: &str = "java/awt/Container";
const E: BlockType = BlockType::Empty;
const I: ValType = ValType::I32;
const PROP: &str = "(Ljava/beans/PropertyChangeListener;)V";
const EVENT: &str = "java/beans/PropertyChangeEvent";
const STR: &str = "(Ljava/lang/String;)V";
const ADD: &str = "(Ljava/awt/Component;)Ljava/awt/Component;";
const REMOVE: &str = "(Ljava/awt/Component;)V";
const PLACE: &str = "(Ljava/awt/Component;Ljava/lang/Object;)V";
macro_rules! ops {
    ($l:ident,$class:ident,$m:ident,$c:ident,$ui:expr) => {
        #[allow(unused_macros)]
        macro_rules! lit {
            ($key:expr) => {
                Call(
                    $l.string_literal(&$key.encode_utf16().collect::<Vec<_>>())
                        .1,
                )
            };
        }
        macro_rules! call {
            ($t:expr,$k:expr,$d:expr) => {
                Call(
                    $l.virtual_call(
                        $class,
                        &method($t, $k, $d),
                        $t == cc::API || $t == "javax/swing/event/ChangeListener",
                    )?
                    .0,
                )
            };
        }
        #[allow(unused_macros)]
        macro_rules! stat {
            ($t:expr,$k:expr,$d:expr) => {
                Call($l.call($class, &method($t, $k, $d), false)?)
            };
        }
        macro_rules! read {
            ($k:expr,$d:expr) => {
                field(
                    $l.classes.load(u::BASIC)?,
                    read_slot($l, $class, $m, u::BASIC, $k, $d)?,
                    $ui,
                    &mut $c,
                )
            };
        }
        macro_rules! chooser {
            () => {
                read!("chooser", cc::CHOOSER_API)
            };
        }
        #[allow(unused_macros)]
        macro_rules! put {
            ($k:expr,$d:expr,$v:expr) => {{
                $c.extend([
                    LocalGet($ui),
                    cast($l.classes.load(u::BASIC)?),
                    $v,
                    store(
                        $l.classes.load(u::BASIC)?,
                        slot($l, $class, $m, u::BASIC, $k, $d)?,
                    ),
                ]);
            }};
        }
        #[allow(unused_macros)]
        macro_rules! ctor {
            ($t:expr,$d:expr,$id:expr) => {
                Call(
                    $l.construct($class, &method($t, "<init>", $d), $id, $id)?
                        .context("chooser UI dependency")?,
                )
            };
        }
    };
}
mod panels;
mod synth;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let (n, k) = (m.class.as_str(), m.name.as_str());
    let mut c = vec![];
    let mut locals = vec![];
    if k != "createUI" {
        nonnull(0, l, &mut c);
    }
    if n == u::SYNTH {
        return synth::bind(l, class, m, c);
    }
    if n == u::HANDLER || k == "panelsChanged" {
        return panels::bind(l, class, m, c);
    }
    ops!(l, class, m, c, 0);
    use unjw_swing::api::{resources::RESOURCE, transfer};
    if n == u::TRANSFER {
        let parent = l.classes.load(transfer::HANDLER)?;
        c.extend([
            LocalGet(0),
            lit!("color"),
            Call(
                l.construct(
                    class,
                    &method(transfer::HANDLER, "<init>", STR),
                    parent,
                    class,
                )?
                .context("color transfer")?,
            ),
            End,
        ]);
        return Ok(Body::new(locals, c));
    }
    match k {
        "createUI" => {
            let id = l.allocate(class, n)?;
            locals.push(PAYLOAD);
            c.extend([
                l.new_object(id),
                LocalTee(1),
                ctor!(n, "()V", id),
                LocalGet(1),
            ]);
        }
        "installUI" => {
            locals.push(PAYLOAD);
            put!("chooser", cc::CHOOSER_API, LocalGet(1));
            for method_name in ["installDefaults", "installListeners"] {
                c.extend([LocalGet(0), call!(n, method_name, "()V")]);
            }
            for (key, ty, name, widget) in [
                ("tabbedPane", u::TABS, "ColorChooser.tabPane", TABS),
                ("singlePanel", u::PANEL, "ColorChooser.panel", PANEL),
                (
                    "previewPanelHolder",
                    u::PANEL,
                    "ColorChooser.previewPanelHolder",
                    PANEL,
                ),
            ] {
                let id = l.allocate(class, widget)?;
                c.extend([
                    l.new_object(id),
                    LocalTee(2),
                    ctor!(widget, "()V", id),
                    LocalGet(2),
                    lit!(name),
                    call!(AWT, "setName", STR),
                    LocalGet(2),
                    I32Const(1),
                    call!(JC, "setInheritsPopupMenu", "(Z)V"),
                ]);
                put!(key, ty, LocalGet(2));
            }
            let layout = "java/awt/BorderLayout";
            let id = l.allocate(class, layout)?;
            c.extend([
                l.new_object(id),
                LocalTee(2),
                ctor!(layout, "()V", id),
                LocalGet(1),
                LocalGet(2),
                call!(CON, "setLayout", "(Ljava/awt/LayoutManager;)V"),
                LocalGet(0),
                call!(n, "createDefaultChoosers", cc::GET_PANELS),
                LocalSet(2),
            ]);
            put!("defaultChoosers", cc::PANELS, LocalGet(2));
            c.extend([
                LocalGet(1),
                LocalGet(2),
                call!(cc::CHOOSER, "setChooserPanels", cc::SET_PANELS),
                LocalGet(0),
                call!(n, "installPreviewPanel", "()V"),
            ]);
        }
        "uninstallUI" => {
            for (key, ty) in [
                ("tabbedPane", u::TABS),
                ("singlePanel", u::PANEL),
                ("previewPanelHolder", u::PANEL),
            ] {
                c.push(LocalGet(1));
                read!(key, ty);
                c.push(call!(CON, "remove", REMOVE));
            }
            for op in [
                "uninstallDefaultChoosers",
                "uninstallListeners",
                "uninstallPreviewPanel",
                "uninstallDefaults",
            ] {
                c.extend([LocalGet(0), call!(n, op, "()V")]);
            }
            for (key, ty) in [
                ("tabbedPane", u::TABS),
                ("singlePanel", u::PANEL),
                ("previewPanelHolder", u::PANEL),
                ("previewPanel", u::COMPONENT),
                ("defaultChoosers", cc::PANELS),
                ("chooser", cc::CHOOSER_API),
            ] {
                put!(key, ty, RefNull(NULL_REF));
            }
        }
        "createDefaultChoosers" => c.push(stat!(
            cc::FACTORY,
            "getDefaultChooserPanels",
            cc::GET_PANELS
        )),
        "uninstallDefaultChoosers" => {
            locals.extend([PAYLOAD, I]);
            let arr = l.classes.load(cc::PANELS)?;
            chooser!();
            c.extend([
                call!(cc::CHOOSER, "getChooserPanels", cc::GET_PANELS),
                LocalSet(1),
                Block(E),
                Loop(E),
                LocalGet(2),
                LocalGet(1),
                cast(arr),
                ArrayLen,
                I32GeU,
                BrIf(1),
            ]);
            chooser!();
            c.extend([LocalGet(1),cast(arr),LocalGet(2),ArrayGet(arr),call!(cc::CHOOSER,"removeChooserPanel","(Ljavax/swing/colorchooser/AbstractColorChooserPanel;)Ljavax/swing/colorchooser/AbstractColorChooserPanel;"),Drop,LocalGet(2),I32Const(1),I32Add,LocalSet(2),Br(0),End,End]);
        }
        "installListeners" | "uninstallListeners" => {
            let add = k == "installListeners";
            if add {
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(0),
                    call!(n, "createPropertyChangeListener", u::MAKE),
                    LocalSet(1),
                ]);
                put!("propertyChangeListener", cc::PROPERTY_LISTENER, LocalGet(1));
                let id = l.allocate(class, cc::RELAY)?;
                c.extend([l.new_object(id), LocalTee(1)]);
                chooser!();
                c.push(ctor!(cc::RELAY, cc::INSTALL, id));
                put!("previewListener", u::CHANGE, LocalGet(1));
            }
            chooser!();
            read!("propertyChangeListener", cc::PROPERTY_LISTENER);
            c.push(call!(
                AWT,
                if add {
                    "addPropertyChangeListener"
                } else {
                    "removePropertyChangeListener"
                },
                PROP
            ));
            chooser!();
            c.push(call!(cc::CHOOSER, "getSelectionModel", cc::GET_MODEL));
            read!("previewListener", u::CHANGE);
            c.push(call!(
                cc::API,
                if add {
                    "addChangeListener"
                } else {
                    "removeChangeListener"
                },
                CHANGE_DESC
            ));
            if !add {
                put!("previewListener", u::CHANGE, RefNull(NULL_REF));
            }
        }
        "createPropertyChangeListener" => {
            let id = l.allocate(class, u::HANDLER)?;
            locals.push(PAYLOAD);
            c.extend([
                l.new_object(id),
                LocalTee(1),
                LocalGet(0),
                ctor!(u::HANDLER, u::INIT, id),
                LocalGet(1),
            ]);
        }
        "installDefaults" => {
            chooser!();
            c.extend([lit!("ColorChooser.background"),lit!("ColorChooser.foreground"),lit!("ColorChooser.font"),stat!(LAF,"installColorsAndFont","(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V")]);
            chooser!();
            c.extend([
                lit!("opaque"),
                I32Const(1),
                stat!("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
                stat!(
                    LAF,
                    "installProperty",
                    "(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/lang/Object;)V"
                ),
            ]);

            let id = l.allocate(class, u::TRANSFER)?;
            let resource = l.classes.load(RESOURCE)?;
            locals.push(PAYLOAD);
            chooser!();
            c.extend([
                call!(JC, "getTransferHandler", transfer::GET),
                LocalTee(1),
                RefIsNull,
                LocalGet(1),
            ]);
            l.type_test(resource, &mut c);
            c.extend([
                I32Or,
                If(E),
                l.new_object(id),
                LocalTee(1),
                ctor!(u::TRANSFER, "()V", id),
            ]);
            chooser!();
            c.extend([
                LocalGet(1),
                call!(JC, "setTransferHandler", "(Ljavax/swing/TransferHandler;)V"),
                End,
            ]);
        }
        "uninstallDefaults" => {
            let resource = l.classes.load(RESOURCE)?;
            chooser!();
            c.push(call!(JC, "getTransferHandler", transfer::GET));
            l.type_test(resource, &mut c);
            c.push(If(E));
            chooser!();
            c.extend([
                RefNull(NULL_REF),
                call!(JC, "setTransferHandler", "(Ljavax/swing/TransferHandler;)V"),
                End,
            ]);
        }
        "installPreviewPanel" => {
            locals.push(PAYLOAD);
            let panel = l.classes.load(PANEL)?;
            chooser!();
            c.extend([
                call!(cc::CHOOSER, "getPreviewPanel", cc::GET_PREVIEW),
                LocalTee(1),
                RefIsNull,
                If(E),
                stat!(cc::FACTORY, "getPreviewPanel", cc::GET_PREVIEW),
                LocalSet(1),
                Else,
                LocalGet(1),
                call!("java/lang/Object", "getClass", "()Ljava/lang/Class;"),
                Call(l.class_mirror(panel).1),
                RefEq,
                LocalGet(1),
                call!(CON, "getComponentCount", "()I"),
                I32Eqz,
                I32And,
                If(E),
                RefNull(NULL_REF),
                LocalSet(1),
                End,
                End,
            ]);
            put!("previewPanel", u::COMPONENT, LocalGet(1));
            c.extend([LocalGet(1), RefIsNull, If(E), Return, End]);
            chooser!();
            read!("previewPanelHolder", u::PANEL);
            c.extend([lit!("South"), call!(CON, "add", PLACE), LocalGet(1)]);
            chooser!();
            c.extend([
                call!(cc::CHOOSER, "getColor", cc::GET_COLOR),
                call!(AWT, "setForeground", cc::SET_COLOR),
            ]);
            read!("previewPanelHolder", u::PANEL);
            c.extend([
                LocalGet(1),
                call!(CON, "add", ADD),
                Drop,
                LocalGet(1),
                I32Const(1),
                call!(JC, "setInheritsPopupMenu", "(Z)V"),
            ]);
        }
        "uninstallPreviewPanel" => {
            read!("previewPanel", u::COMPONENT);
            c.extend([RefIsNull, I32Eqz, If(E)]);
            read!("previewPanelHolder", u::PANEL);
            read!("previewPanel", u::COMPONENT);
            c.extend([call!(CON, "remove", REMOVE), End]);
            chooser!();
            read!("previewPanelHolder", u::PANEL);
            c.push(call!(CON, "remove", REMOVE));
        }
        _ => bail!("unknown color delegate {n}.{k}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
