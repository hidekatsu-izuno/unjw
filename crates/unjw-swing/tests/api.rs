//! The optional crate owns the Swing ABI independently of the VM.
use unjw_swing::api::{self, Literal};

#[test]
fn tabbed_pane_has_its_own_class_and_accessible_context() {
    let pane = api::definition("javax/swing/JTabbedPane").unwrap();
    assert_eq!(pane.super_class.as_deref(), Some("javax/swing/JComponent"));
    assert!(
        pane.interfaces
            .iter()
            .any(|v| v == "javax/accessibility/Accessible")
    );
    assert!(pane.methods.iter().any(|m| m.name == "getAccessibleContext"
        && m.descriptor == "()Ljavax/accessibility/AccessibleContext;"));
    for (name, value) in [("WRAP_TAB_LAYOUT", 0), ("SCROLL_TAB_LAYOUT", 1)] {
        let field = pane.fields.iter().find(|f| f.name == name).unwrap();
        assert!(
            matches!(pane.constants[field.constant.unwrap() as usize-1],Literal::Integer(n) if n==value)
        );
    }
    let ctx = api::definition("javax/swing/JTabbedPane$AccessibleJTabbedPane").unwrap();
    assert!(
        ctx.interfaces
            .iter()
            .any(|v| v == "javax/accessibility/AccessibleSelection")
    );
}

#[test]
fn string_constants_reference_their_text() {
    let component = api::definition("javax/swing/JComponent").unwrap();
    let field = component
        .fields
        .iter()
        .find(|f| f.name == "TOOL_TIP_TEXT_KEY")
        .unwrap();
    let Literal::String(text) = component.constants[field.constant.unwrap() as usize - 1] else {
        panic!("expected string")
    };
    assert!(matches!(&component.constants[text as usize-1],Literal::Text(s) if s=="ToolTipText"));
}

#[test]
fn consumed_press_still_pairs_with_release() {
    use unjw_swing::bindings::KeyEventRuntime;
    #[derive(Default)]
    struct Input {
        id: i32,
        pressed: Vec<i32>,
        consumed: bool,
        events: Vec<&'static str>,
    }
    impl KeyEventRuntime for Input {
        type Error = ();
        fn notify_listeners(&mut self) -> Result<(), ()> {
            self.events.push("listener");
            self.consumed = self.id == 401;
            Ok(())
        }
        fn consumed(&mut self) -> Result<bool, ()> {
            Ok(self.consumed)
        }
        fn component_key(&mut self) -> Result<(), ()> {
            self.events.push("component");
            Ok(())
        }
        fn key(&mut self) -> Result<(i32, i32), ()> {
            Ok((self.id, 65))
        }
        fn pressed_keys(&mut self) -> Result<Vec<i32>, ()> {
            Ok(self.pressed.clone())
        }
        fn replace_pressed_keys(&mut self, codes: Vec<i32>) -> Result<(), ()> {
            self.pressed = codes;
            Ok(())
        }
        fn process_bindings(&mut self) -> Result<bool, ()> {
            assert!(self.pressed.is_empty());
            self.events.push("binding");
            Ok(true)
        }
        fn consume(&mut self) -> Result<(), ()> {
            self.events.push("consume");
            self.consumed = true;
            Ok(())
        }
    }
    let mut input = Input::default();
    for id in [401, 402, 402] {
        input.id = id;
        input.process_key_event().unwrap();
    }
    assert_eq!(
        input.events,
        [
            "listener",
            "listener",
            "component",
            "binding",
            "consume",
            "listener",
            "component"
        ]
    );
}

#[test]
fn focus_cause_overloads_require_java_9() {
    for owner in ["javax/swing/JComponent", "javax/swing/JToggleButton"] {
        for (release, count) in [(8, 0), (9, 2), (25, 2)] {
            let spec = api::definition_for(owner, release).unwrap();
            assert_eq!(
                spec.methods
                    .iter()
                    .filter(|m| m.descriptor.contains("FocusEvent$Cause"))
                    .count(),
                count,
                "{owner} on Java {release}"
            );
        }
    }
}

#[test]
fn multi_resolution_painter_requires_its_awt_superclass() {
    use api::cached_painter::{MULTI, PAINTER};
    assert!(api::available(PAINTER, 8));
    assert!(!api::available(MULTI, 8));
    assert!(api::available(MULTI, 9));
    assert_eq!(
        api::definition(MULTI).unwrap().super_class.as_deref(),
        Some("java/awt/image/AbstractMultiResolutionImage")
    );
}
