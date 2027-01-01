//! Applet lifecycle and accessible contexts for the server-side AWT tree.
use super::*;
use crate::wasm::bytecode::desktop::widgets::access::{self, Query, text::ReadText, actions::Op as Act};
use crate::java::classfile::FINAL;
use crate::wasm::bytecode::{instant::static_call, link::NULL_REF, soundclip};
use wasm_encoder::BlockType;

const URL: &str = "()Ljava/net/URL;";
const PARAM: &str = "(Ljava/lang/String;)Ljava/lang/String;";
const STUB: u32 = crate::wasm::bytecode::desktop::widgets::FIELDS.len() as u32;
const ACCESSIBLE: u32 = crate::wasm::bytecode::desktop::widgets::CONTEXT;
const CONTEXT: &str = "()Ljava/applet/AppletContext;";
const AUDIO: &str = "(Ljava/net/URL;)Ljava/applet/AudioClip;";
const IMAGE: &str = "(Ljava/net/URL;)Ljava/awt/Image;";
const ACTIVE: &str = "()Z";
pub(super) const INITIALIZE: &str = "(Ljava/applet/Applet;Ljava/beans/beancontext/BeanContext;)V";
pub(super) const ACTIVATE: &str = "(Ljava/applet/Applet;)V";

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Abstract,
    Constructor,
    PanelInit(bool),
    Context(bool),
    ContextInit(bool),
    WidgetRole,
    AccessibleComponent,
    ScreenLocation,
    Forward(&'static str, &'static str),
    Role(bool),
    States(bool),
    AccessibleQuery(Query),
    TextQuery(ReadText),
    ControlQuery(Act),
    Empty,
    Null,
    SetStub,
    Resize(bool),
    AppletLocale,
    Stub(&'static str, &'static str),
    Root,
    Clip,
    Status,
}
impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (AppletInitializer, "initialize", INITIALIZE) => Self::Abstract,
        (AppletInitializer, "activate", ACTIVATE) => Self::Abstract,
        (AppletStub, "isActive", ACTIVE) => Self::Abstract,
        (AppletStub, "getDocumentBase" | "getCodeBase", URL) => Self::Abstract,
        (AppletStub, "getParameter", PARAM) => Self::Abstract,
        (AppletStub, "getAppletContext", CONTEXT) => Self::Abstract,
        (AppletStub, "appletResize", "(II)V") => Self::Abstract,
        (AppletContext, "getAudioClip", AUDIO) => Self::Abstract,
        (AppletContext, "getImage", IMAGE) => Self::Abstract,
        (AppletContext, "getApplet", "(Ljava/lang/String;)Ljava/applet/Applet;") => Self::Abstract,
        (AppletContext, "getApplets", GET_ENUMERATION) => Self::Abstract,
        (AppletContext, "showDocument", "(Ljava/net/URL;)V" | "(Ljava/net/URL;Ljava/lang/String;)V") => Self::Abstract,
        (AppletContext, "showStatus", SET_STRING) => Self::Abstract,
        (AppletContext, "setStream", "(Ljava/lang/String;Ljava/io/InputStream;)V") => Self::Abstract,
        (AppletContext, "getStream", "(Ljava/lang/String;)Ljava/io/InputStream;") => Self::Abstract,
        (AppletContext, "getStreamKeys", "()Ljava/util/Iterator;") => Self::Abstract,
        (Panel, "<init>", "()V") => Self::PanelInit(false),
        (Panel, "<init>", "(Ljava/awt/LayoutManager;)V") => Self::PanelInit(true),
        (Applet, "<init>", "()V") => Self::Constructor,
        (Applet, "init" | "start" | "stop" | "destroy", "()V") => Self::Empty,
        (Applet, "setStub", "(Ljava/applet/AppletStub;)V") => Self::SetStub,
        (Applet, "isActive", ACTIVE) => Self::Stub("isActive", ACTIVE),
        (Applet, "getDocumentBase", URL) => Self::Stub("getDocumentBase", URL),
        (Applet, "getCodeBase", URL) => Self::Stub("getCodeBase", URL),
        (Applet, "getParameter", PARAM) => Self::Stub("getParameter", PARAM),
        (Applet, "getAppletContext", CONTEXT) => Self::Stub("getAppletContext", CONTEXT),
        (Applet, "resize", "(II)V") => Self::Resize(false),
        (Applet, "resize", "(Ljava/awt/Dimension;)V") => Self::Resize(true),
        (Applet, "isValidateRoot", ACTIVE) => Self::Root,
        (Applet, "showStatus", SET_STRING) => Self::Status,
        (Applet, "getImage", IMAGE | "(Ljava/net/URL;Ljava/lang/String;)Ljava/awt/Image;") => Self::Null,
        (Applet, "newAudioClip", AUDIO) => Self::Clip,
        (Applet, "getAudioClip", AUDIO | "(Ljava/net/URL;Ljava/lang/String;)Ljava/applet/AudioClip;") => Self::Null,
        (Applet, "play", "(Ljava/net/URL;)V" | "(Ljava/net/URL;Ljava/lang/String;)V") => Self::Empty,
        (Applet, "getLocale", "()Ljava/util/Locale;") => Self::AppletLocale,
        (Applet, "getAppletInfo", GET_STRING) => Self::Null,
        (Applet, "getParameterInfo", "()[[Ljava/lang/String;") => Self::Null,
        (Applet, "getAccessibleContext", "()Ljavax/accessibility/AccessibleContext;") => Self::Context(true),
        (Panel, "getAccessibleContext", "()Ljavax/accessibility/AccessibleContext;") => Self::Context(false),
        (AccessibleApplet, "<init>", ACTIVATE) => Self::ContextInit(true),
        (AccessibleEditor, "getAccessibleText", "()Ljavax/accessibility/AccessibleText;") => Self::TextQuery(ReadText::Context),
        (AccessibleEditor, "getCharCount", "()I") => Self::TextQuery(ReadText::Count),
        (AccessibleEditor, "getCaretPosition", "()I") => Self::TextQuery(ReadText::Position("getCaretPosition")),
        (AccessibleEditor, "getSelectionStart", "()I") => Self::TextQuery(ReadText::Position("getSelectionStart")),
        (AccessibleEditor, "getSelectionEnd", "()I") => Self::TextQuery(ReadText::Position("getSelectionEnd")),
        (AccessibleEditor, "getSelectedText", GET_STRING) => Self::TextQuery(ReadText::Selected),
        (AccessibleEditor, "getAfterIndex", "(II)Ljava/lang/String;") => Self::TextQuery(ReadText::Segment(1)),
        (AccessibleEditor, "getBeforeIndex", "(II)Ljava/lang/String;") => Self::TextQuery(ReadText::Segment(-1)),
        (AccessibleEditor, "getAtIndex", "(II)Ljava/lang/String;") => Self::TextQuery(ReadText::Segment(0)),
        (AccessibleEditor, "getIndexAtPoint", "(Ljava/awt/Point;)I") => Self::TextQuery(ReadText::NoIndex),
        (AccessibleEditor, "getCharacterBounds", "(I)Ljava/awt/Rectangle;") => Self::Null,
        (AccessibleEditor, "getCharacterAttribute", "(I)Ljavax/swing/text/AttributeSet;") => Self::Null,
        (AccessibleMenuBar, "getAccessibleComponent", "()Ljavax/accessibility/AccessibleComponent;") => Self::ControlQuery(Act::This),
        (AccessibleMenuBar, "getAccessibleSelection", "()Ljavax/accessibility/AccessibleSelection;") => Self::ControlQuery(Act::This),
        (AccessibleMenuBar, "getAccessibleSelectionCount", "()I") => Self::ControlQuery(Act::Constant(0)),
        (AccessibleMenuBar, "getAccessibleSelection", "(I)Ljavax/accessibility/Accessible;") => Self::Null,
        (AccessibleMenuBar, "isAccessibleChildSelected", "(I)Z") => Self::ControlQuery(Act::Constant(0)),
        (AccessibleMenuBar, "addAccessibleSelection" | "removeAccessibleSelection", "(I)V") => Self::Empty,
        (AccessibleMenuBar, "clearAccessibleSelection" | "selectAllAccessibleSelection", "()V") => Self::Empty,
        (AccessibleMenuBar, "isEnabled" | "isShowing" | "isVisible" | "isFocusTraversable", "()Z") => Self::ControlQuery(Act::Constant(1)),
        (AccessibleMenuBar, "contains", "(Ljava/awt/Point;)Z") => Self::ControlQuery(Act::Constant(0)),
        (AccessibleMenuBar, "getBackground" | "getForeground", "()Ljava/awt/Color;") => Self::Null,
        (AccessibleMenuBar, "getCursor", "()Ljava/awt/Cursor;") => Self::Null,
        (AccessibleMenuBar, "getLocation" | "getLocationOnScreen", "()Ljava/awt/Point;") => Self::Null,
        (AccessibleMenuBar, "getSize", "()Ljava/awt/Dimension;") => Self::Null,
        (AccessibleMenuBar, "getBounds", "()Ljava/awt/Rectangle;") => Self::Null,
        (AccessibleMenuBar, "getAccessibleAt", "(Ljava/awt/Point;)Ljavax/accessibility/Accessible;") => Self::Null,
        (AccessibleMenuBar, "getFont", "()Ljava/awt/Font;") => Self::ControlQuery(Act::MenuFont(false)),
        (AccessibleMenuBar, "setFont", "(Ljava/awt/Font;)V") => Self::ControlQuery(Act::MenuFont(true)),
        (AccessibleMenuBar, "getFontMetrics", "(Ljava/awt/Font;)Ljava/awt/FontMetrics;") => Self::Null,
        (AccessibleMenuBar, "setBackground" | "setForeground", "(Ljava/awt/Color;)V") => Self::Empty,
        (AccessibleMenuBar, "setCursor", "(Ljava/awt/Cursor;)V") => Self::Empty,
        (AccessibleMenuBar, "setEnabled" | "setVisible", "(Z)V") => Self::Empty,
        (AccessibleMenuBar, "setLocation", "(Ljava/awt/Point;)V") => Self::Empty,
        (AccessibleMenuBar, "setSize", "(Ljava/awt/Dimension;)V") => Self::Empty,
        (AccessibleMenuBar, "setBounds", "(Ljava/awt/Rectangle;)V") => Self::Empty,
        (AccessibleMenuBar, "requestFocus", "()V") => Self::Empty,
        (AccessibleMenuBar, "addFocusListener" | "removeFocusListener", "(Ljava/awt/event/FocusListener;)V") => Self::Empty,
        (AccessibleButton | AccessibleCheck | AccessibleChoice | AccessibleMenuItem, "getAccessibleAction", "()Ljavax/accessibility/AccessibleAction;") => Self::ControlQuery(Act::This),
        (AccessibleSlider | AccessibleCheck | AccessibleMenuItem, "getAccessibleValue", "()Ljavax/accessibility/AccessibleValue;") => Self::ControlQuery(Act::This),
        (AccessibleList, "getAccessibleSelection", "()Ljavax/accessibility/AccessibleSelection;") => Self::ControlQuery(Act::This),
        (AccessibleListItem, "getAccessibleContext", "()Ljavax/accessibility/AccessibleContext;") => Self::ControlQuery(Act::This),
        (AccessibleButton | AccessibleMenuItem, "getAccessibleActionCount", "()I") => Self::ControlQuery(Act::Constant(1)),
        (AccessibleButton | AccessibleMenuItem, "getAccessibleActionDescription", "(I)Ljava/lang/String;") => Self::ControlQuery(Act::Description),
        (AccessibleButton | AccessibleMenuItem, "doAccessibleAction", "(I)Z") => Self::ControlQuery(Act::Click),
        (AccessibleCheck | AccessibleChoice | AccessibleMenuCheck, "getAccessibleActionCount", "()I") => Self::ControlQuery(Act::Constant(0)),
        (AccessibleCheck | AccessibleChoice | AccessibleMenuCheck, "getAccessibleActionDescription", "(I)Ljava/lang/String;") => Self::Null,
        (AccessibleCheck | AccessibleChoice | AccessibleMenuCheck, "doAccessibleAction", "(I)Z") => Self::ControlQuery(Act::Constant(0)),
        (AccessibleCheck | AccessibleMenuCheck, "getCurrentAccessibleValue", "()Ljava/lang/Number;") => Self::Null,
        (AccessibleCheck | AccessibleMenuCheck, "getMinimumAccessibleValue", "()Ljava/lang/Number;") => Self::Null,
        (AccessibleCheck | AccessibleMenuCheck, "getMaximumAccessibleValue", "()Ljava/lang/Number;") => Self::Null,
        (AccessibleCheck | AccessibleMenuItem, "setCurrentAccessibleValue", "(Ljava/lang/Number;)Z") => Self::ControlQuery(Act::Constant(0)),
        (AccessibleMenuItem, "getCurrentAccessibleValue" | "getMinimumAccessibleValue" | "getMaximumAccessibleValue", "()Ljava/lang/Number;") => Self::ControlQuery(Act::ZeroValue),
        (AccessibleSlider, "getCurrentAccessibleValue", "()Ljava/lang/Number;") => Self::ControlQuery(Act::Value("getValue")),
        (AccessibleSlider, "getMinimumAccessibleValue", "()Ljava/lang/Number;") => Self::ControlQuery(Act::Value("getMinimum")),
        (AccessibleSlider, "getMaximumAccessibleValue", "()Ljava/lang/Number;") => Self::ControlQuery(Act::Value("getMaximum")),
        (AccessibleSlider, "setCurrentAccessibleValue", "(Ljava/lang/Number;)Z") => Self::ControlQuery(Act::SetValue),
        (AccessibleList, "getAccessibleChildrenCount", "()I") => Self::ControlQuery(Act::Count(false)),
        (AccessibleList, "getAccessibleChild", "(I)Ljavax/accessibility/Accessible;") => Self::ControlQuery(Act::Child(false)),
        (AccessibleList, "getAccessibleSelectionCount", "()I") => Self::ControlQuery(Act::Count(true)),
        (AccessibleList, "getAccessibleSelection", "(I)Ljavax/accessibility/Accessible;") => Self::ControlQuery(Act::Child(true)),
        (AccessibleList, "isAccessibleChildSelected", "(I)Z") => Self::ControlQuery(Act::IsSelected),
        (AccessibleList, "addAccessibleSelection", "(I)V") => Self::ControlQuery(Act::Select(true)),
        (AccessibleList, "removeAccessibleSelection", "(I)V") => Self::ControlQuery(Act::Select(false)),
        (AccessibleList, "selectAllAccessibleSelection", "()V") => Self::ControlQuery(Act::All(true)),
        (AccessibleList, "clearAccessibleSelection", "()V") => Self::ControlQuery(Act::All(false)),
        (AccessibleListItem, "getAccessibleName", "()Ljava/lang/String;") => Self::ControlQuery(Act::Name),
        (AccessibleListItem, "getAccessibleParent", "()Ljavax/accessibility/Accessible;") => Self::ControlQuery(Act::Parent),
        (AccessibleListItem, "getAccessibleIndexInParent", "()I") => Self::ControlQuery(Act::Index),
        (AccessibleListItem, "getAccessibleStateSet", "()Ljavax/accessibility/AccessibleStateSet;") => Self::ControlQuery(Act::ItemStates),
        (AccessibleListItem, "getAccessibleChildrenCount", "()I") => Self::ControlQuery(Act::Constant(0)),
        (AccessibleListItem, "getAccessibleChild", "(I)Ljavax/accessibility/Accessible;") => Self::Null,
        (AccessibleWidget | AccessibleEditor | AccessibleButton | AccessibleCheck | AccessibleSlider | AccessibleList | AccessibleListItem | AccessibleChoice | AccessibleMenuBar | AccessibleMenuItem | AccessibleMenuCheck, "<init>", "()V") => Self::ContextInit(false),
        (AccessibleWidget, "getAccessibleRole", "()Ljavax/accessibility/AccessibleRole;") => Self::WidgetRole,
        (AccessibleAWTComponent, "<init>", "(Ljava/awt/Component;)V") => Self::ContextInit(true),
        (AccessibleAWTContainer, "<init>", "(Ljava/awt/Container;)V") => Self::ContextInit(true),
        (AccessibleAWTWindow, "<init>", "(Ljava/awt/Window;)V") => Self::ContextInit(true),
        (AccessibleAWTFrame, "<init>", "(Ljava/awt/Frame;)V") => Self::ContextInit(true),
        (AccessibleAWTDialog, "<init>", "(Ljava/awt/Dialog;)V") => Self::ContextInit(true),
        (AccessiblePanel, "<init>", "(Ljava/awt/Panel;)V") => Self::ContextInit(true),
        (AccessibleApplet, "getAccessibleRole", "()Ljavax/accessibility/AccessibleRole;") => Self::Role(true),
        (AccessiblePanel, "getAccessibleRole", "()Ljavax/accessibility/AccessibleRole;") => Self::Role(false),
        (AccessibleApplet, "getAccessibleStateSet", "()Ljavax/accessibility/AccessibleStateSet;") => Self::States(true),
        (AccessibleAWTComponent | AccessiblePanel | AccessibleWidget, "getAccessibleStateSet", "()Ljavax/accessibility/AccessibleStateSet;") => Self::States(false),
        (AccessibleAWTComponent | AccessiblePanel | AccessibleWidget, "getAccessibleIndexInParent", "()I") => Self::AccessibleQuery(Query::Index),
        (AccessibleAWTComponent | AccessiblePanel | AccessibleWidget, "getAccessibleChildrenCount", "()I") => Self::AccessibleQuery(Query::Count),
        (AccessibleAWTComponent | AccessiblePanel | AccessibleWidget, "getAccessibleChild", "(I)Ljavax/accessibility/Accessible;") => Self::AccessibleQuery(Query::Child),
        (AccessibleAWTComponent | AccessiblePanel | AccessibleWidget, "getAccessibleParent", "()Ljavax/accessibility/Accessible;") => Self::AccessibleQuery(Query::Parent),
        (AccessibleAWTComponent | AccessiblePanel | AccessibleWidget, "getAccessibleComponent", "()Ljavax/accessibility/AccessibleComponent;") => Self::AccessibleComponent,
        (AccessibleAWTComponent | AccessiblePanel | AccessibleWidget, "isShowing", "()Z") => Self::Forward("isShowing", "()Z"),
        (AccessibleAWTComponent | AccessiblePanel | AccessibleWidget, "getFontMetrics", "(Ljava/awt/Font;)Ljava/awt/FontMetrics;") => Self::Forward("getFontMetrics", "(Ljava/awt/Font;)Ljava/awt/FontMetrics;"),
        (AccessibleAWTComponent | AccessiblePanel | AccessibleWidget, "getForeground", "()Ljava/awt/Color;") => Self::Forward("getForeground", "()Ljava/awt/Color;"),
        (AccessibleAWTComponent | AccessiblePanel | AccessibleWidget, "setForeground", "(Ljava/awt/Color;)V") => Self::Forward("setForeground", "(Ljava/awt/Color;)V"),
        (AccessibleAWTComponent | AccessiblePanel | AccessibleWidget, "getBackground", "()Ljava/awt/Color;") => Self::Forward("getBackground", "()Ljava/awt/Color;"),
        (AccessibleAWTComponent | AccessiblePanel | AccessibleWidget, "setBackground", "(Ljava/awt/Color;)V") => Self::Forward("setBackground", "(Ljava/awt/Color;)V"),
        (AccessibleAWTComponent | AccessiblePanel | AccessibleWidget, "getCursor", "()Ljava/awt/Cursor;") => Self::Forward("getCursor", "()Ljava/awt/Cursor;"),
        (AccessibleAWTComponent | AccessiblePanel | AccessibleWidget, "setCursor", "(Ljava/awt/Cursor;)V") => Self::Forward("setCursor", "(Ljava/awt/Cursor;)V"),
        (AccessibleAWTComponent | AccessiblePanel | AccessibleWidget, "isEnabled", "()Z") => Self::Forward("isEnabled", "()Z"),
        (AccessibleAWTComponent | AccessiblePanel | AccessibleWidget, "isVisible", "()Z") => Self::Forward("isVisible", "()Z"),
        (AccessibleAWTComponent | AccessiblePanel | AccessibleWidget, "isFocusTraversable", "()Z") => Self::Forward("isFocusTraversable", "()Z"),
        (AccessibleAWTComponent | AccessiblePanel | AccessibleWidget, "requestFocus", "()V") => Self::Forward("requestFocus", "()V"),
        (AccessibleAWTComponent | AccessiblePanel | AccessibleWidget, "setEnabled", "(Z)V") => Self::Forward("setEnabled", "(Z)V"),
        (AccessibleAWTComponent | AccessiblePanel | AccessibleWidget, "setVisible", "(Z)V") => Self::Forward("setVisible", "(Z)V"),
        (AccessibleAWTComponent | AccessiblePanel | AccessibleWidget, "addFocusListener", "(Ljava/awt/event/FocusListener;)V") => Self::Forward("addFocusListener", "(Ljava/awt/event/FocusListener;)V"),
        (AccessibleAWTComponent | AccessiblePanel | AccessibleWidget, "removeFocusListener", "(Ljava/awt/event/FocusListener;)V") => Self::Forward("removeFocusListener", "(Ljava/awt/event/FocusListener;)V"),
        (AccessibleAWTComponent | AccessiblePanel | AccessibleWidget, "contains", "(Ljava/awt/Point;)Z") => Self::Forward("contains", "(Ljava/awt/Point;)Z"),
        (AccessibleAWTComponent | AccessiblePanel | AccessibleWidget, "getBounds", "()Ljava/awt/Rectangle;") => Self::Forward("getBounds", "()Ljava/awt/Rectangle;"),
        (AccessibleAWTComponent | AccessiblePanel | AccessibleWidget, "getSize", "()Ljava/awt/Dimension;") => Self::Forward("getSize", "()Ljava/awt/Dimension;"),
        (AccessibleAWTComponent | AccessiblePanel | AccessibleWidget, "getLocationOnScreen", "()Ljava/awt/Point;") => Self::ScreenLocation,
        (AccessibleAWTComponent | AccessiblePanel | AccessibleWidget, "getLocation", "()Ljava/awt/Point;") => Self::Forward("getLocation", "()Ljava/awt/Point;"),
        (AccessibleAWTComponent | AccessiblePanel | AccessibleWidget, "getFont", "()Ljava/awt/Font;") => Self::Forward("getFont", "()Ljava/awt/Font;"),
        (AccessibleAWTComponent | AccessiblePanel | AccessibleWidget, "setBounds", "(Ljava/awt/Rectangle;)V") => Self::Forward("setBounds", "(Ljava/awt/Rectangle;)V"),
        (AccessibleAWTComponent | AccessiblePanel | AccessibleWidget, "setSize", "(Ljava/awt/Dimension;)V") => Self::Forward("setSize", "(Ljava/awt/Dimension;)V"),
        (AccessibleAWTComponent | AccessiblePanel | AccessibleWidget, "setLocation", "(Ljava/awt/Point;)V") => Self::Forward("setLocation", "(Ljava/awt/Point;)V"),
        (AccessibleAWTComponent | AccessiblePanel | AccessibleWidget, "setFont", "(Ljava/awt/Font;)V") => Self::Forward("setFont", "(Ljava/awt/Font;)V"),
        (AccessibleWidget, "getAccessibleName", GET_STRING) => Self::AccessibleQuery(Query::Name),
        (AccessibleAWTComponent | AccessiblePanel | AccessibleWidget, "getLocale", "()Ljava/util/Locale;") => Self::AccessibleQuery(Query::Locale),
    }

    pub(super) fn access(self) -> u16 {
        match self {
            Self::Abstract => PUBLIC | ABSTRACT,
            Self::SetStub => PUBLIC | FINAL,
            Self::Clip => PUBLIC | STATIC | FINAL,
            _ => PUBLIC,
        }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        use crate::wasm::bytecode::accessibility::Class as Access;
        let nil = W::RefNull(NULL_REF);
        match self {
            Self::Abstract => c.push(W::Unreachable),
            Self::PanelInit(explicit) => {
                crate::wasm::bytecode::desktop::widgets::init_panel(explicit, l, c)
            }
            Self::Constructor => {
                use crate::wasm::bytecode::{desktop::Class as Awt, exceptions};
                c.extend([
                    W::Call(static_call(
                        class,
                        Builtin::Desktop(Awt::GraphicsEnvironment),
                        "isHeadless",
                        "()Z",
                        l,
                    )?),
                    W::If(BlockType::Empty),
                ]);
                c.extend(exceptions::throw_new(
                    l.exception(Builtin::Desktop(Awt::HeadlessException)),
                ));
                c.push(W::End);
                crate::wasm::bytecode::desktop::widgets::init_panel(false, l, c);
            }
            Self::Context(applet) => {
                let (context, desc) = if applet {
                    (Builtin::Beans(AccessibleApplet), ACTIVATE)
                } else {
                    (Builtin::Beans(AccessiblePanel), "(Ljava/awt/Panel;)V")
                };
                c.extend(get(class, ACCESSIBLE, 0));
                c.extend([
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                    W::StructNewDefault(l.builtin_instance(context)),
                    W::LocalTee(1),
                    W::LocalGet(0),
                    W::Call(accessibility_constructor(class, context, desc, l)?),
                ]);
                c.extend(set(class, ACCESSIBLE, W::LocalGet(1)));
                c.push(W::End);
                c.extend(get(class, ACCESSIBLE, 0));
                return Ok(vec![PAYLOAD]);
            }
            Self::ContextInit(owner) => {
                let context = Builtin::Accessibility(Access::AccessibleContext);
                c.extend([
                    W::LocalGet(0),
                    W::Call(accessibility_constructor(class, context, "()V", l)?),
                ]);
                if owner {
                    c.extend(set(class, access::OWNER, W::LocalGet(1)));
                }
            }
            Self::AccessibleComponent => {
                c.extend(get(class, access::OWNER, 0));
                let component = l.classes.load_builtin(Builtin::Desktop(crate::wasm::bytecode::desktop::Class::Component));
                c.extend([W::RefTestNonNull(wasm_encoder::HeapType::Concrete(component)),
                    W::If(BlockType::Result(PAYLOAD)), W::LocalGet(0), W::Else, nil, W::End]);
            }
            Self::ScreenLocation => {
                let component = Builtin::Desktop(crate::wasm::bytecode::desktop::Class::Component);
                c.extend(get(class, access::OWNER, 0));
                c.extend([
                    W::Call(virtual_call(component, "isShowing", "()Z", l)?),
                    W::If(BlockType::Result(PAYLOAD)),
                ]);
                c.extend(get(class, access::OWNER, 0));
                c.extend([
                    W::Call(virtual_call(component, "getLocationOnScreen", "()Ljava/awt/Point;", l)?),
                    W::Else, nil, W::End,
                ]);
            }
            Self::Forward(name, descriptor) => {
                c.extend(get(class, access::OWNER, 0));
                if !descriptor.starts_with("()") {
                    c.push(W::LocalGet(1));
                }
                let component = Builtin::Desktop(crate::wasm::bytecode::desktop::Class::Component);
                c.push(W::Call(virtual_call(component, name, descriptor, l)?));
            }
            Self::WidgetRole => c.extend(get(class, 5, 0)),
            Self::Role(applet) => {
                let role = Builtin::Accessibility(Access::AccessibleRole);
                let owner = l.classes.load_builtin(role);
                c.push(W::Call(l.initialize(owner)));
                c.push(W::GlobalGet(
                    l.object_constant(role, if applet { "FRAME" } else { "PANEL" })
                        .index,
                ));
            }
            Self::States(applet) => {
                let set = Builtin::Accessibility(Access::AccessibleStateSet);
                c.extend([
                    W::StructNewDefault(l.builtin_instance(set)),
                    W::LocalTee(1),
                    W::Call(accessibility_constructor(class, set, "()V", l)?),
                ]);
                if applet {
                    let state = Builtin::Accessibility(Access::AccessibleState);
                    let owner = l.classes.load_builtin(state);
                    c.extend([
                        W::Call(l.initialize(owner)),
                        W::LocalGet(1),
                        W::GlobalGet(l.object_constant(state, "ACTIVE").index),
                        W::Call(virtual_call(
                            set,
                            "add",
                            "(Ljavax/accessibility/AccessibleState;)Z",
                            l,
                        )?),
                        W::Drop,
                    ]);
                }
                access::states(class,l,c)?;
                c.push(W::LocalGet(1));
                return Ok(vec![PAYLOAD;4]);
            }
            Self::ControlQuery(query) => return query.emit(class,l,c),
            Self::TextQuery(query) => return query.emit(class,l,c),
            Self::AccessibleQuery(query) => return query.emit(class,l,c),
            Self::AppletLocale => {
                // Retain Applet's own declaration for reflection. Component
                // handles explicit, inherited and browser-default locales.
                let target = crate::java::classfile::MethodRef {
                    class: "java/awt/Panel".into(),
                    name: "getLocale".into(),
                    descriptor: "()Ljava/util/Locale;".into(),
                };
                c.extend([W::LocalGet(0), W::Call(l.special_call(class, &target, false)?.0)]);
            }
            Self::Resize(object) => {
                use crate::wasm::bytecode::{desktop::Class as Awt, documents::nonnull};
                let component = Builtin::Desktop(Awt::Component);
                let dimension = l.classes.load_builtin(Builtin::Desktop(Awt::Dimension));
                if object {
                    nonnull(1, l, c);
                    c.push(W::LocalGet(0));
                    for axis in 0..2 {
                        c.extend(get(dimension, axis, 1));
                    }
                    c.push(W::Call(virtual_call(component, "resize", "(II)V", l)?));
                } else {
                    c.extend([W::LocalGet(0), W::Call(virtual_call(
                        component, "size", "()Ljava/awt/Dimension;", l,
                    )?), W::LocalSet(3)]);
                    for axis in 0..2 {
                        c.extend(get(dimension, axis, 3));
                        c.extend([W::LocalGet(1 + axis), W::I32Ne]);
                    }
                    let (resize, _) = l.special_call(class, &reference(component, "resize", "(II)V"), false)?;
                    c.extend([W::I32Or, W::If(BlockType::Empty),
                        W::LocalGet(0), W::LocalGet(1), W::LocalGet(2), W::Call(resize)]);
                    c.extend(get(class, STUB, 0));
                    c.extend([W::LocalTee(3), W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty),
                        W::LocalGet(3), W::LocalGet(1), W::LocalGet(2),
                        W::Call(virtual_call(Builtin::Beans(AppletStub), "appletResize", "(II)V", l)?),
                        W::End, W::End]);
                    return Ok(vec![PAYLOAD]);
                }
            }
            Self::Empty => {}
            Self::Null => c.push(nil),
            Self::SetStub => c.extend(set(class, STUB, W::LocalGet(1))),
            Self::Root => c.push(W::I32Const(1)),
            Self::Clip => c.push(W::StructNewDefault(
                l.builtin_instance(Builtin::SoundClip(soundclip::Class::JavaSoundClip)),
            )),
            Self::Stub(name, desc) => {
                c.extend(get(class, STUB, 0));
                c.extend([W::RefIsNull, W::If(BlockType::Empty)]);
                if desc == ACTIVE {
                    c.extend(get(
                        class,
                        crate::wasm::bytecode::desktop::widgets::ACTIVE,
                        0,
                    ));
                } else {
                    c.push(nil);
                }
                c.extend([W::Return, W::End]);
                c.extend(get(class, STUB, 0));
                if desc == PARAM {
                    c.push(W::LocalGet(1));
                }
                c.push(W::Call(virtual_call(
                    Builtin::Beans(AppletStub),
                    name,
                    desc,
                    l,
                )?));
            }
            Self::Status => {
                c.extend([
                    W::LocalGet(0),
                    W::Call(virtual_call(
                        Builtin::Beans(Applet),
                        "getAppletContext",
                        CONTEXT,
                        l,
                    )?),
                    W::LocalTee(2),
                    W::RefIsNull,
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::LocalGet(2),
                    W::LocalGet(1),
                    W::Call(virtual_call(
                        Builtin::Beans(AppletContext),
                        "showStatus",
                        SET_STRING,
                        l,
                    )?),
                ]);
                if let Some(display) = l.browser {
                    c.push(W::Else);
                    display.status(l, c)?;
                }
                c.push(W::End);
                return Ok(vec![PAYLOAD]);
            }
        }
        Ok(vec![])
    }
}
