//! MetalFileChooserUI's protected combo models and compatibility renderers.
use super::*;
pub mod components;
pub mod synth;
pub const DIRECTORY: &str = "javax/swing/plaf/metal/MetalFileChooserUI$DirectoryComboBoxModel";
pub const FILTER_MODEL: &str = "javax/swing/plaf/metal/MetalFileChooserUI$FilterComboBoxModel";
pub const RENDERER: &str = "javax/swing/plaf/metal/MetalFileChooserUI$FilterComboBoxRenderer";
pub const CLICK: &str = "javax/swing/plaf/metal/MetalFileChooserUI$SingleClickListener";
pub const FILE_RENDERER: &str = "javax/swing/plaf/metal/MetalFileChooserUI$FileRenderer";
pub const ACTION: &str = "javax/swing/plaf/metal/MetalFileChooserUI$DirectoryComboBoxAction";
pub const OWNER: &str = "Ljavax/swing/plaf/metal/MetalFileChooserUI;";
pub const INIT: &str = "(Ljavax/swing/plaf/metal/MetalFileChooserUI;)V";
pub const CLICK_INIT: &str = "(Ljavax/swing/plaf/metal/MetalFileChooserUI;Ljavax/swing/JList;)V";
pub const FACTORIES: [(&str, &str, &str); 3] = [
    (
        "createDirectoryComboBoxModel",
        DIRECTORY,
        "(Ljavax/swing/JFileChooser;)Ljavax/swing/plaf/metal/MetalFileChooserUI$DirectoryComboBoxModel;",
    ),
    (
        "createFilterComboBoxModel",
        FILTER_MODEL,
        "()Ljavax/swing/plaf/metal/MetalFileChooserUI$FilterComboBoxModel;",
    ),
    (
        "createFilterComboBoxRenderer",
        RENDERER,
        "()Ljavax/swing/plaf/metal/MetalFileChooserUI$FilterComboBoxRenderer;",
    ),
];
pub const OBJ: &str = "()Ljava/lang/Object;";
pub const SET: &str = "(Ljava/lang/Object;)V";
pub const AT: &str = "(I)Ljava/lang/Object;";
pub const COMBO: &str = "()Ljavax/swing/JComboBox;";
pub fn binding(n: &str) -> bool {
    n == components::LISTENER
        || synth::binding(n)
        || matches!(
            n,
            DIRECTORY | FILTER_MODEL | RENDERER | FILE_RENDERER | CLICK | ACTION
        )
}
pub fn handles(n: &str, k: &str) -> bool {
    synth::handles(n, k)
        || components::handles(n, k)
        || binding(n)
        || n == METAL && (FACTORIES.iter().any(|i| i.0 == k) || k == "directoryCombo")
}
pub fn parent(n: &str) -> &'static str {
    match n {
        ACTION => action::ACTION,
        DIRECTORY | FILTER_MODEL => list::BASE,
        CLICK => "java/awt/event/MouseAdapter",
        _ => jlist::RENDERER,
    }
}
pub(super) fn declare(f: &mut Definition, n: &str) -> bool {
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    if components::declare(f, n) || synth::declare(f, n) {
        return true;
    }
    if n == METAL {
        for (k, _, d) in FACTORIES {
            f.declare_method(p, k, d);
        }
        f.declare_field(PRIVATE, "directoryComboBox", combo::BOX_TYPE);
        f.declare_method(NATIVE, "directoryCombo", COMBO);
        return false;
    }
    if !binding(n) {
        return false;
    }
    if n == synth::RENDERER {
        f.interfaces.push("javax/swing/ListCellRenderer".into());
        f.declare_field(PRIVATE, "delegate", synth::DELEGATE);
        f.declare_method(NATIVE, "<init>", synth::RENDERER_INIT);
        let key = "getListCellRendererComponent";
        f.declare_method(a, key, synth::FILTER_RENDER);
        f.declare_method(a | BRIDGE | SYNTHETIC, key, jlist::RENDER);
        return true;
    }
    if n == synth::DIR_RENDERER {
        f.declare_method(a, "getListCellRendererComponent", jlist::RENDER);
    }
    if matches!(n, synth::DIRECTORY | synth::FILTER_MODEL) {
        f.declare_method(
            a,
            "getElementAt",
            if n == synth::DIRECTORY {
                "(I)Ljava/io/File;"
            } else {
                "(I)Ljavax/swing/filechooser/FileFilter;"
            },
        );
    }
    let themed = synth::binding(n);
    let n = synth::kind(n);
    f.super_class = Some(parent(n).into());
    f.declare_field(
        SYNTHETIC | FINAL,
        "this$0",
        if themed { synth::OWNER } else { OWNER },
    );
    f.declare_method(
        if matches!(n, ACTION | FILTER_MODEL | FILE_RENDERER) {
            p
        } else {
            a
        },
        "<init>",
        if n == CLICK {
            CLICK_INIT
        } else if themed {
            synth::IMPL_INIT
        } else {
            INIT
        },
    );
    match n {
        DIRECTORY | FILTER_MODEL => {
            f.interfaces.push(combo::MODEL.into());
            for (k, d) in [
                ("getSize", "()I"),
                ("getElementAt", AT),
                ("setSelectedItem", SET),
                ("getSelectedItem", OBJ),
            ] {
                f.declare_method(a, k, d);
            }
            if n == FILTER_MODEL {
                f.interfaces
                    .push("java/beans/PropertyChangeListener".into());
                f.declare_field(PROTECTED, "filters", FILTERS);
                f.declare_method(a, "propertyChange", directory::CHANGE);
            } else {
                f.declare_field(0, "directories", LIST);
                f.declare_field(0, "depths", "[I");
                f.declare_field(0, "selectedDirectory", FILE_TYPE);
                f.declare_method(a, "getDepth", "(I)I");
                f.declare_method(if themed { a } else { NATIVE }, "addItem", SET_FILE);
            }
        }
        RENDERER => f.declare_method(a, "getListCellRendererComponent", jlist::RENDER),
        ACTION => f.declare_method(a, "actionPerformed", button::ACTION_DESC),
        _ => {}
    }
    true
}
