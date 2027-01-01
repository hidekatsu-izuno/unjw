//! Synth file chooser, and the concrete delegate used by Nimbus.
use super::*;
use crate::api::{synth as sy, text_views::themes as t};
pub const OWNER: &str = "Ljavax/swing/internal/plaf/synth/SynthFileChooserUI;";
pub const IMPL_INIT: &str = "(Ljavax/swing/internal/plaf/synth/SynthFileChooserUIImpl;)V";
pub const RENDERER_INIT: &str =
    "(Ljavax/swing/internal/plaf/synth/SynthFileChooserUIImpl;Ljavax/swing/ListCellRenderer;)V";
pub const DELEGATE: &str = "Ljavax/swing/ListCellRenderer;";
pub const FILTER_RENDER: &str =
    "(Ljavax/swing/JList;Ljavax/swing/filechooser/FileFilter;IZZ)Ljava/awt/Component;";
pub const INIT: &str = "(Ljavax/swing/internal/plaf/synth/SynthFileChooserUI;)V";
pub const LISTENER: &str =
    "javax/swing/internal/plaf/synth/SynthFileChooserUI$SynthFCPropertyChangeListener";
pub const GLOB: &str = "javax/swing/internal/plaf/synth/SynthFileChooserUI$GlobFilter";
pub const COMPLETE: &str =
    "javax/swing/internal/plaf/synth/SynthFileChooserUI$FileNameCompletionAction";
pub const DIRECTORY: &str =
    "javax/swing/internal/plaf/synth/SynthFileChooserUIImpl$DirectoryComboBoxModel";
pub const FILTER_MODEL: &str =
    "javax/swing/internal/plaf/synth/SynthFileChooserUIImpl$FilterComboBoxModel";
pub const FILTER_REF: &str =
    "Ljavax/swing/internal/plaf/synth/SynthFileChooserUIImpl$FilterComboBoxModel;";
pub const RENDERER: &str =
    "javax/swing/internal/plaf/synth/SynthFileChooserUIImpl$FilterComboBoxRenderer";
pub const DIR_RENDERER: &str =
    "javax/swing/internal/plaf/synth/SynthFileChooserUIImpl$DirectoryComboBoxRenderer";
pub const ACTION: &str =
    "javax/swing/internal/plaf/synth/SynthFileChooserUIImpl$DirectoryComboBoxAction";
pub const FACTORIES: [(&str, &str, &str); 4] = [
    (
        "createDirectoryComboBoxModel",
        DIRECTORY,
        "(Ljavax/swing/JFileChooser;)Ljavax/swing/internal/plaf/synth/SynthFileChooserUIImpl$DirectoryComboBoxModel;",
    ),
    (
        "createFilterComboBoxModel",
        FILTER_MODEL,
        "()Ljavax/swing/internal/plaf/synth/SynthFileChooserUIImpl$FilterComboBoxModel;",
    ),
    (
        "createFilterComboBoxRenderer",
        RENDERER,
        "()Ljavax/swing/internal/plaf/synth/SynthFileChooserUIImpl$FilterComboBoxRenderer;",
    ),
    (
        "createDirectoryComboBoxRenderer",
        DIR_RENDERER,
        "(Ljavax/swing/JFileChooser;)Ljavax/swing/internal/plaf/synth/SynthFileChooserUIImpl$DirectoryComboBoxRenderer;",
    ),
];
pub const HOOKS: &[(&str, &str)] = &[
    ("SelectedFileChangedProperty", "doSelectedFileChanged"),
    ("SelectedFilesChangedProperty", "doSelectedFilesChanged"),
    ("directoryChanged", "doDirectoryChanged"),
    ("AccessoryChangedProperty", "doAccessoryChanged"),
    ("fileSelectionChanged", "doFileSelectionModeChanged"),
    (
        "ControlButtonsAreShownChangedProperty",
        "doControlButtonsChanged",
    ),
    (
        "MultiSelectionEnabledChangedProperty",
        "doMultiSelectionChanged",
    ),
    ("ancestor", "doAncestorChanged"),
];
pub fn kind(n: &str) -> &str {
    match n {
        DIRECTORY => super::DIRECTORY,
        FILTER_MODEL => super::FILTER_MODEL,
        RENDERER => super::RENDERER,
        ACTION => super::ACTION,
        DIR_RENDERER => super::FILE_RENDERER,
        _ => n,
    }
}
pub fn binding(n: &str) -> bool {
    kind(n) != n || matches!(n, LISTENER | COMPLETE | GLOB)
}
pub fn handles(n: &str, k: &str) -> bool {
    binding(n)
        || matches!(n, SYNTH | SYNTH_IMPL)
            && !matches!(k, "<init>" | "createUI" | "rescanCurrentDirectory")
}
pub(super) fn declare(f: &mut Definition, n: &str) -> bool {
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    match n {
        GLOB => {
            f.super_class = Some(FILTER.into());
            f.declare_method(NATIVE, "<init>", SET_TEXT);
            f.declare_field(PRIVATE, "globPattern", TEXT);
            f.declare_method(a, "accept", FILE_TEST);
            f.declare_method(a, "getDescription", GET_TEXT);
            return true;
        }
        LISTENER | COMPLETE => {
            f.declare_field(FINAL | SYNTHETIC, "this$0", OWNER);
            f.declare_method(NATIVE, "<init>", INIT);
            if n == COMPLETE {
                f.super_class = Some(action::ACTION.into());
                f.declare_method(a, "actionPerformed", button::ACTION_DESC);
            } else {
                f.interfaces
                    .push("java/beans/PropertyChangeListener".into());
                f.declare_method(a, "propertyChange", directory::CHANGE);
            }
            return true;
        }
        SYNTH => {
            f.interfaces.push(t::SYNTH_UI.into());
            f.interfaces.push(list::DATA_LISTENER.into());
            for k in list::CALLBACKS {
                f.declare_method(a, k, "(Ljavax/swing/event/ListDataEvent;)V");
            }
            f.interfaces.push("java/lang/Runnable".into());
            f.declare_method(a, "run", "()V");
            f.declare_field(PRIVATE, "completionPrefix", TEXT);
            f.declare_field(PRIVATE, "originalFilter", FILTER_TYPE);
            f.declare_field(PRIVATE, "completionFilter", FILTER_TYPE);
            f.declare_field(PRIVATE, "style", sy::STYLE_REF);
            f.declare_method(a, "getContext", t::GET_CONTEXT);
            f.declare_method(p, "getContext", panel_ui::CONTEXT);
            f.declare_method(PRIVATE | NATIVE, "updateStyle", tree_ui::INSTALL);
            f.declare_method(PRIVATE | NATIVE, "applyStyle", tree_ui::INSTALL);
            f.declare_method(a, "paintBorder", t::PAINT_BOUNDARY);
            f.declare_method(a, "update", tree_ui::PAINT);
            f.declare_method(a, "paint", tree_ui::PAINT);
            f.declare_method(p, "paint", t::PAINT_CONTEXT);
            f.declare_method(p, "installIcons", CHOOSER_ARG);
            f.declare_method(p, "installDefaults", CHOOSER_ARG);
            f.declare_method(p, "uninstallDefaults", CHOOSER_ARG);
            f.declare_method(p, "getCancelButton", defaults::BUTTON);
            f.declare_method(a, "clearIconCache", "()V");
            f.declare_method(a, "getFileNameCompletionAction", actions::GET_ACTION);
            f.declare_field(PRIVATE, "fileNameCompletionAction", actions::ACTION_TYPE);
            f.declare_method(NATIVE, "completeFileName", "()V");
            f.declare_method(NATIVE, "applyChooserEvent", directory::CHANGE);
            f.declare_field(0, "directoryComboBox", combo::BOX_TYPE);
            f.declare_field(0, "filterComboBox", combo::BOX_TYPE);
            f.declare_method(NATIVE, "directoryCombo", COMBO);
            for &(_, k) in HOOKS {
                f.declare_method(p, k, directory::CHANGE);
            }
            for &(field, ty) in components::FIELDS {
                f.declare_field(
                    0,
                    field,
                    if field == "filterComboBoxModel" {
                        FILTER_REF
                    } else {
                        ty
                    },
                );
            }
            for (k, d) in [
                ("installUI", tree_ui::INSTALL),
                ("installComponents", CHOOSER_ARG),
                ("uninstallComponents", CHOOSER_ARG),
                ("createPropertyChangeListener", components::PROPERTY),
            ] {
                f.declare_method(a, k, d);
            }
            f.declare_method(PUBLIC | ABSTRACT, "getFileName", GET_TEXT);
            f.declare_method(PUBLIC | ABSTRACT, "setFileName", SET_TEXT);
            f.declare_method(PROTECTED | ABSTRACT, "createActionMap", components::MAP);
            for (k, d) in [
                ("getApproveButton", defaults::BUTTON),
                ("installListeners", CHOOSER_ARG),
            ] {
                f.declare_method(p, k, d);
            }
            for (k, d) in [
                ("refreshApproval", "()V"),
                ("getButtonPanel", components::PANEL),
                ("getBottomPanel", components::PANEL),
                ("fileNameString", FILE_TEXT),
                ("chooserChanged", directory::CHANGE),
            ] {
                f.declare_method(NATIVE, k, d);
            }
        }
        SYNTH_IMPL => {
            for &(key, _, desc) in &FACTORIES {
                f.declare_method(p, key, desc);
            }
            for &(key, d) in &[
                ("installDefaults", CHOOSER_ARG),
                ("installListeners", CHOOSER_ARG),
                ("uninstallListeners", CHOOSER_ARG),
                ("installStrings", CHOOSER_ARG),
                ("createActionMap", components::MAP),
                ("addControlButtons", "()V"),
                ("removeControlButtons", "()V"),
                ("getDirectoryComboBox", "()Ljavax/swing/JComponent;"),
                ("getDirectoryComboBoxAction", actions::GET_ACTION),
            ] {
                f.declare_method(p, key, d);
            }
            for &(_, k) in &HOOKS[..6] {
                f.declare_method(p, k, directory::CHANGE);
            }
            for (k, d) in [
                ("getFileName", GET_TEXT),
                ("setFileName", SET_TEXT),
                ("installComponents", CHOOSER_ARG),
                ("uninstallUI", tree_ui::INSTALL),
            ] {
                f.declare_method(a, k, d);
            }
        }
        _ => {}
    }
    false
}
