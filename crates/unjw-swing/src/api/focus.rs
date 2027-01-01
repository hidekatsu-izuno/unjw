//! Swing traversal policies build on the public AWT policy and manager types.
use super::*;
pub mod cycle;
pub const MANAGER: &str = "javax/swing/FocusManager";
pub const DEFAULT_MANAGER: &str = "javax/swing/DefaultFocusManager";
pub const DELEGATE: &str = "javax/swing/DelegatingDefaultFocusManager";
pub const INTERNAL: &str = "javax/swing/InternalFrameFocusTraversalPolicy";
pub const SORTING: &str = "javax/swing/SortingFocusTraversalPolicy";
pub const LAYOUT: &str = "javax/swing/LayoutFocusTraversalPolicy";
pub const COMPARATOR: &str = "javax/swing/LayoutComparator";
pub const TAB: &str = "javax/swing/CompareTabOrderComparator";
pub const GLUE: &str = "javax/swing/LegacyGlueFocusTraversalPolicy";
pub const FITNESS: &str = "javax/swing/SwingContainerOrderFocusTraversalPolicy";
pub const DEFAULT_FITNESS: &str = "javax/swing/SwingDefaultFocusTraversalPolicy";
pub const AWT: &str = "java/awt/KeyboardFocusManager";
pub const AWT_DEFAULT: &str = "java/awt/DefaultKeyboardFocusManager";
pub const POLICY: &str = "java/awt/FocusTraversalPolicy";
pub const ORDER: &str = "java/awt/ContainerOrderFocusTraversalPolicy";
pub const STANDARD: &str = "java/awt/DefaultFocusTraversalPolicy";
pub const POLICY_TYPE: &str = "Ljava/awt/FocusTraversalPolicy;";
pub const READ_POLICY: &str = "()Ljava/awt/FocusTraversalPolicy;";
pub const SET_POLICY: &str = "(Ljava/awt/FocusTraversalPolicy;)V";
pub const AWT_TYPE: &str = "Ljava/awt/KeyboardFocusManager;";
pub const READ_AWT: &str = "()Ljava/awt/KeyboardFocusManager;";
pub const SET_AWT: &str = "(Ljava/awt/KeyboardFocusManager;)V";
pub const GET_CMP: &str = "()Ljava/util/Comparator;";
pub const SET_CMP: &str = "(Ljava/util/Comparator;)V";
pub const CMP_TYPE: &str = "Ljava/util/Comparator;";
pub const COMPARE: &str = "(Ljava/lang/Object;Ljava/lang/Object;)I";
pub const MANAGER_TYPE: &str = "Ljavax/swing/DefaultFocusManager;";
pub const INIT_MANAGER: &str = "(Ljavax/swing/DefaultFocusManager;)V";
pub const TAB_ORDER: &str = "(Ljava/awt/Component;Ljava/awt/Component;)Z";
pub const STEP: &str = "(Ljava/awt/Container;Ljava/awt/Component;)Ljava/awt/Component;";
pub const EDGE: &str = "(Ljava/awt/Container;)Ljava/awt/Component;";
pub const ACCEPT: &str = "(Ljava/awt/Component;)Z";
pub const ORIENT: &str = "(Ljava/awt/ComponentOrientation;)V";
pub const STATE: &str = "(Ljava/awt/Component;I)I";
pub const CHILD: &str = "(Ljava/awt/Component;I)Ljava/awt/Component;";
pub const ADVANCE: &str = "(Ljava/awt/Container;Ljava/awt/Component;Z)Ljava/awt/Component;";
pub const COMPARE_ITEMS: &str = "(Ljava/awt/Component;Ljava/awt/Component;)I";
pub const TRAVERSAL: [(&str, &str); 4] = [
    ("getComponentAfter", STEP),
    ("getComponentBefore", STEP),
    ("getFirstComponent", EDGE),
    ("getLastComponent", EDGE),
];
pub const FORWARD: &[(&str, &str)] = &[
    ("getDefaultFocusTraversalPolicy", READ_POLICY),
    ("setDefaultFocusTraversalPolicy", SET_POLICY),
    ("getDefaultFocusTraversalKeys", "(I)Ljava/util/Set;"),
    ("setDefaultFocusTraversalKeys", "(ILjava/util/Set;)V"),
    ("getCurrentFocusCycleRoot", "()Ljava/awt/Container;"),
    ("setGlobalCurrentFocusCycleRoot", "(Ljava/awt/Container;)V"),
    ("getFocusOwner", "()Ljava/awt/Component;"),
    ("getPermanentFocusOwner", "()Ljava/awt/Component;"),
    ("getFocusedWindow", "()Ljava/awt/Window;"),
    ("focusNextComponent", "(Ljava/awt/Component;)V"),
    ("focusPreviousComponent", "(Ljava/awt/Component;)V"),
    ("upFocusCycle", "(Ljava/awt/Component;)V"),
    ("downFocusCycle", "(Ljava/awt/Container;)V"),
    ("dispatchEvent", "(Ljava/awt/AWTEvent;)Z"),
    ("dispatchKeyEvent", "(Ljava/awt/event/KeyEvent;)Z"),
    (
        "processKeyEvent",
        "(Ljava/awt/Component;Ljava/awt/event/KeyEvent;)V",
    ),
    ("addKeyEventDispatcher", "(Ljava/awt/KeyEventDispatcher;)V"),
    (
        "removeKeyEventDispatcher",
        "(Ljava/awt/KeyEventDispatcher;)V",
    ),
    (
        "addPropertyChangeListener",
        "(Ljava/beans/PropertyChangeListener;)V",
    ),
    (
        "removePropertyChangeListener",
        "(Ljava/beans/PropertyChangeListener;)V",
    ),
    (
        "addPropertyChangeListener",
        "(Ljava/lang/String;Ljava/beans/PropertyChangeListener;)V",
    ),
    (
        "removePropertyChangeListener",
        "(Ljava/lang/String;Ljava/beans/PropertyChangeListener;)V",
    ),
];
pub fn binding(n: &str) -> bool {
    matches!(
        n,
        MANAGER
            | DEFAULT_MANAGER
            | DELEGATE
            | SORTING
            | LAYOUT
            | INTERNAL
            | COMPARATOR
            | TAB
            | GLUE
            | FITNESS
            | DEFAULT_FITNESS
    )
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    let s = STATIC | a;
    f.super_class = Some(
        match n {
            MANAGER => AWT_DEFAULT,
            DEFAULT_MANAGER => MANAGER,
            DELEGATE => DEFAULT_MANAGER,
            INTERNAL | GLUE => POLICY,
            SORTING => INTERNAL,
            LAYOUT => SORTING,
            FITNESS => ORDER,
            DEFAULT_FITNESS => STANDARD,
            _ => "java/lang/Object",
        }
        .into(),
    );
    if matches!(n, MANAGER | INTERNAL) {
        f.access |= ABSTRACT;
    }
    if matches!(n, LAYOUT | COMPARATOR | GLUE) {
        f.interfaces.push("java/io/Serializable".into());
    }
    if matches!(n, DEFAULT_MANAGER | LAYOUT | SORTING | GLUE) {
        for (k, d) in TRAVERSAL {
            f.declare_method(a, k, d);
        }
    }
    if matches!(n, GLUE | SORTING) {
        f.declare_method(a, "getDefaultComponent", EDGE);
    }
    match n {
        MANAGER => {
            f.declare_method(p, "<init>", "()V");
            string_constant(
                f,
                PUBLIC,
                "FOCUS_MANAGER_CLASS_PROPERTY",
                "FocusManagerClassName",
            );
            f.declare_field(PRIVATE | STATIC, "disabled", "Z");
            for (k, d) in [
                ("getCurrentManager", "()Ljavax/swing/FocusManager;"),
                ("setCurrentManager", "(Ljavax/swing/FocusManager;)V"),
                ("disableSwingFocusManager", "()V"),
                ("isFocusManagerEnabled", "()Z"),
            ] {
                f.declare_method(s, k, d);
            }
        }
        DEFAULT_MANAGER => {
            f.declare_method(a, "<init>", "()V");
            f.declare_field(FINAL, "gluePolicy", POLICY_TYPE);
            f.declare_field(PRIVATE | FINAL, "layoutPolicy", POLICY_TYPE);
            f.declare_field(PRIVATE | FINAL, "comparator", CMP_TYPE);
            f.declare_method(a, "compareTabOrder", TAB_ORDER);
        }
        DELEGATE => {
            f.declare_method(NATIVE, "<init>", SET_AWT);
            f.declare_field(PRIVATE | FINAL, "delegate", AWT_TYPE);
            f.declare_method(NATIVE, "getDelegate", READ_AWT);
            for &(k, d) in FORWARD {
                f.declare_method(a, k, d);
            }
        }
        INTERNAL => {
            f.declare_method(p, "<init>", "()V");
            f.declare_method(
                a,
                "getInitialComponent",
                "(Ljavax/swing/JInternalFrame;)Ljava/awt/Component;",
            );
        }
        SORTING => {
            f.declare_method(p, "<init>", "()V");
            f.declare_method(a, "<init>", SET_CMP);
            f.declare_field(PRIVATE, "implicit", "Z");
            f.declare_field(PRIVATE, "comparator", CMP_TYPE);
            f.declare_method(a, "getImplicitDownCycleTraversal", "()Z");
            f.declare_method(a, "setImplicitDownCycleTraversal", "(Z)V");
            f.declare_method(p, "getComparator", GET_CMP);
            f.declare_method(p, "setComparator", SET_CMP);
            f.declare_method(p, "accept", ACCEPT);
            for (k, d) in [
                ("focusState", STATE),
                ("focusChild", CHILD),
                ("focusAdvance", ADVANCE),
                ("focusCompare", COMPARE_ITEMS),
            ] {
                f.declare_method(FINAL | NATIVE, k, d);
            }
        }
        LAYOUT => {
            f.declare_method(a, "<init>", "()V");
            f.declare_method(NATIVE, "<init>", SET_CMP);
            f.declare_method(p, "accept", ACCEPT);
        }
        COMPARATOR | TAB | GLUE => {
            if n != GLUE {
                f.interfaces.push("java/util/Comparator".into());
                f.declare_method(a, "compare", COMPARE);
            }
            if n == COMPARATOR {
                f.declare_method(NATIVE, "<init>", "()V");
                f.declare_method(NATIVE, "setComponentOrientation", ORIENT);
                f.declare_field(PRIVATE, "horizontal", "Z");
                f.declare_field(PRIVATE, "leftToRight", "Z");
            } else {
                f.declare_method(NATIVE, "<init>", INIT_MANAGER);
                f.declare_field(FINAL, "manager", MANAGER_TYPE);
            }
        }
        FITNESS | DEFAULT_FITNESS => {
            f.declare_method(NATIVE, "<init>", "()V");
            f.declare_method(a, "accept", ACCEPT);
        }
        _ => unreachable!(),
    }
}
