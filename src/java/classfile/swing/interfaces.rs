//! Contracts implemented by guest applications, with no Java method bodies.
use super::*;

pub(super) fn declare(f: &mut ClassFile, name: &str) -> bool {
    let Some(key) = name.strip_prefix("javax/swing/") else {
        return false;
    };
    let methods: &[(&str, &str)] = match key {
        "Action" => {
            use unjw_swing::action;
            f.interfaces.push(button::ACTION_LISTENER.into());
            for (key, value) in [
                ("DEFAULT", action::DEFAULT),
                ("NAME", action::NAME),
                ("SHORT_DESCRIPTION", action::SHORT_DESCRIPTION),
                ("LONG_DESCRIPTION", action::LONG_DESCRIPTION),
                ("SMALL_ICON", action::SMALL_ICON),
                ("LARGE_ICON_KEY", action::LARGE_ICON_KEY),
                ("ACTION_COMMAND_KEY", action::ACTION_COMMAND_KEY),
                ("ACCELERATOR_KEY", action::ACCELERATOR_KEY),
                ("MNEMONIC_KEY", action::MNEMONIC_KEY),
                ("SELECTED_KEY", action::SELECTED_KEY),
                (
                    "DISPLAYED_MNEMONIC_INDEX_KEY",
                    action::DISPLAYED_MNEMONIC_INDEX_KEY,
                ),
            ] {
                string_constant(f, PUBLIC, key, value)
            }
            f.declare_method(PUBLIC | NATIVE, "accept", "(Ljava/lang/Object;)Z");
            &[
                ("getValue", "(Ljava/lang/String;)Ljava/lang/Object;"),
                ("putValue", "(Ljava/lang/String;Ljava/lang/Object;)V"),
                ("setEnabled", "(Z)V"),
                ("isEnabled", "()Z"),
                ("addPropertyChangeListener", column::PROPERTY_CALLBACK),
                ("removePropertyChangeListener", column::PROPERTY_CALLBACK),
            ]
        }
        "plaf/synth/SynthUI" => {
            f.interfaces
                .push("javax/swing/plaf/synth/SynthConstants".into());
            &[
                (
                    "getContext",
                    "(Ljavax/swing/JComponent;)Ljavax/swing/plaf/synth/SynthContext;",
                ),
                (
                    "paintBorder",
                    "(Ljavax/swing/plaf/synth/SynthContext;Ljava/awt/Graphics;IIII)V",
                ),
            ]
        }
        "plaf/synth/SynthIcon" => {
            f.interfaces.push(resources::ICON.into());
            f.declare_method(
                PUBLIC | NATIVE,
                "paintIcon",
                "(Ljava/awt/Component;Ljava/awt/Graphics;II)V",
            );
            for key in ["getIconWidth", "getIconHeight"] {
                f.declare_method(PUBLIC | NATIVE, key, "()I")
            }
            &[
                ("getIconWidth", "(Ljavax/swing/plaf/synth/SynthContext;)I"),
                ("getIconHeight", "(Ljavax/swing/plaf/synth/SynthContext;)I"),
                (
                    "paintIcon",
                    "(Ljavax/swing/plaf/synth/SynthContext;Ljava/awt/Graphics;IIII)V",
                ),
            ]
        }
        "RootPaneContainer" => &[
            ("getRootPane", "()Ljavax/swing/JRootPane;"),
            ("setContentPane", "(Ljava/awt/Container;)V"),
            ("getContentPane", "()Ljava/awt/Container;"),
            ("setLayeredPane", "(Ljavax/swing/JLayeredPane;)V"),
            ("getLayeredPane", "()Ljavax/swing/JLayeredPane;"),
            ("setGlassPane", "(Ljava/awt/Component;)V"),
            ("getGlassPane", "()Ljava/awt/Component;"),
        ],
        "SpinnerModel" => &[
            ("getValue", "()Ljava/lang/Object;"),
            ("setValue", "(Ljava/lang/Object;)V"),
            ("getNextValue", "()Ljava/lang/Object;"),
            ("getPreviousValue", "()Ljava/lang/Object;"),
        ],
        "colorchooser/ColorSelectionModel" => &[
            ("getSelectedColor", "()Ljava/awt/Color;"),
            ("setSelectedColor", "(Ljava/awt/Color;)V"),
        ],
        "Scrollable" => &[
            (
                "getPreferredScrollableViewportSize",
                "()Ljava/awt/Dimension;",
            ),
            ("getScrollableUnitIncrement", "(Ljava/awt/Rectangle;II)I"),
            ("getScrollableBlockIncrement", "(Ljava/awt/Rectangle;II)I"),
            ("getScrollableTracksViewportWidth", "()Z"),
            ("getScrollableTracksViewportHeight", "()Z"),
        ],
        "UIDefaults$LazyValue" | "UIDefaults$ActiveValue" => &[("createValue", defaults::CREATE)],
        "ComboBoxEditor" => &[
            ("getEditorComponent", "()Ljava/awt/Component;"),
            ("setItem", "(Ljava/lang/Object;)V"),
            ("getItem", "()Ljava/lang/Object;"),
            ("selectAll", "()V"),
            ("addActionListener", "(Ljava/awt/event/ActionListener;)V"),
            ("removeActionListener", "(Ljava/awt/event/ActionListener;)V"),
        ],
        "Renderer" => &[
            ("setValue", "(Ljava/lang/Object;Z)V"),
            ("getComponent", "()Ljava/awt/Component;"),
        ],
        "Painter" => &[("paint", "(Ljava/awt/Graphics2D;Ljava/lang/Object;II)V")],
        "ListCellRenderer" => &[(
            "getListCellRendererComponent",
            "(Ljavax/swing/JList;Ljava/lang/Object;IZZ)Ljava/awt/Component;",
        )],
        "tree/TreeCellRenderer" => &[(
            "getTreeCellRendererComponent",
            "(Ljavax/swing/JTree;Ljava/lang/Object;ZZZIZ)Ljava/awt/Component;",
        )],
        "tree/TreeCellEditor" => {
            f.interfaces.push("javax/swing/CellEditor".into());
            &[(
                "getTreeCellEditorComponent",
                "(Ljavax/swing/JTree;Ljava/lang/Object;ZZZI)Ljava/awt/Component;",
            )]
        }
        "DesktopManager" => {
            for op in [
                "open",
                "close",
                "maximize",
                "minimize",
                "iconify",
                "deiconify",
                "activate",
                "deactivate",
            ] {
                f.declare_method(
                    PUBLIC | ABSTRACT,
                    &format!("{op}Frame"),
                    "(Ljavax/swing/JInternalFrame;)V",
                );
            }
            &[
                ("beginDraggingFrame", "(Ljavax/swing/JComponent;)V"),
                ("dragFrame", "(Ljavax/swing/JComponent;II)V"),
                ("endDraggingFrame", "(Ljavax/swing/JComponent;)V"),
                ("beginResizingFrame", "(Ljavax/swing/JComponent;I)V"),
                ("resizeFrame", "(Ljavax/swing/JComponent;IIII)V"),
                ("endResizingFrame", "(Ljavax/swing/JComponent;)V"),
                ("setBoundsForFrame", "(Ljavax/swing/JComponent;IIII)V"),
            ]
        }
        "plaf/basic/ComboPopup" => &[
            ("show", "()V"),
            ("hide", "()V"),
            ("isVisible", "()Z"),
            ("getList", "()Ljavax/swing/JList;"),
            ("getMouseListener", "()Ljava/awt/event/MouseListener;"),
            (
                "getMouseMotionListener",
                "()Ljava/awt/event/MouseMotionListener;",
            ),
            ("getKeyListener", "()Ljava/awt/event/KeyListener;"),
            ("uninstallingUI", "()V"),
        ],
        "ScrollPaneConstants" => {
            for field in [
                "VIEWPORT",
                "VERTICAL_SCROLLBAR",
                "HORIZONTAL_SCROLLBAR",
                "ROW_HEADER",
                "COLUMN_HEADER",
                "LOWER_LEFT_CORNER",
                "LOWER_RIGHT_CORNER",
                "UPPER_LEFT_CORNER",
                "UPPER_RIGHT_CORNER",
                "LOWER_LEADING_CORNER",
                "LOWER_TRAILING_CORNER",
                "UPPER_LEADING_CORNER",
                "UPPER_TRAILING_CORNER",
                "VERTICAL_SCROLLBAR_POLICY",
                "HORIZONTAL_SCROLLBAR_POLICY",
            ] {
                string_constant(f, PUBLIC, field, field)
            }
            &[]
        }
        "JComboBox$KeySelectionManager" => {
            &[("selectionForKey", "(CLjavax/swing/ComboBoxModel;)I")]
        }
        "plaf/synth/SynthConstants"
        | "UIClientPropertyKey"
        | "text/AttributeSet$CharacterAttribute"
        | "text/AttributeSet$ColorAttribute"
        | "text/AttributeSet$FontAttribute"
        | "text/AttributeSet$ParagraphAttribute" => &[],
        "text/ViewFactory" => &[(
            "create",
            "(Ljavax/swing/text/Element;)Ljavax/swing/text/View;",
        )],
        "text/TabExpander" => &[("nextTabStop", "(FI)F")],
        "text/TabableView" => &[
            ("getTabbedSpan", "(FLjavax/swing/text/TabExpander;)F"),
            ("getPartialSpan", "(II)F"),
        ],
        "text/MutableAttributeSet" => {
            f.interfaces.push("javax/swing/text/AttributeSet".into());
            &[
                ("addAttribute", "(Ljava/lang/Object;Ljava/lang/Object;)V"),
                ("addAttributes", "(Ljavax/swing/text/AttributeSet;)V"),
                ("removeAttribute", "(Ljava/lang/Object;)V"),
                ("removeAttributes", "(Ljava/util/Enumeration;)V"),
                ("removeAttributes", "(Ljavax/swing/text/AttributeSet;)V"),
                ("setResolveParent", "(Ljavax/swing/text/AttributeSet;)V"),
            ]
        }
        "text/Style" => {
            f.interfaces
                .push("javax/swing/text/MutableAttributeSet".into());
            &[("getName", "()Ljava/lang/String;")]
        }
        "text/StyledDocument" => {
            f.interfaces.push("javax/swing/text/Document".into());
            &[
                (
                    "addStyle",
                    "(Ljava/lang/String;Ljavax/swing/text/Style;)Ljavax/swing/text/Style;",
                ),
                ("removeStyle", "(Ljava/lang/String;)V"),
                ("getStyle", "(Ljava/lang/String;)Ljavax/swing/text/Style;"),
                (
                    "setCharacterAttributes",
                    "(IILjavax/swing/text/AttributeSet;Z)V",
                ),
                (
                    "setParagraphAttributes",
                    "(IILjavax/swing/text/AttributeSet;Z)V",
                ),
                ("setLogicalStyle", "(ILjavax/swing/text/Style;)V"),
                ("getLogicalStyle", "(I)Ljavax/swing/text/Style;"),
                ("getParagraphElement", "(I)Ljavax/swing/text/Element;"),
                ("getCharacterElement", "(I)Ljavax/swing/text/Element;"),
                (
                    "getForeground",
                    "(Ljavax/swing/text/AttributeSet;)Ljava/awt/Color;",
                ),
                (
                    "getBackground",
                    "(Ljavax/swing/text/AttributeSet;)Ljava/awt/Color;",
                ),
                (
                    "getFont",
                    "(Ljavax/swing/text/AttributeSet;)Ljava/awt/Font;",
                ),
            ]
        }
        "text/Caret" => &[
            ("isVisible", "()Z"),
            ("setVisible", "(Z)V"),
            ("isSelectionVisible", "()Z"),
            ("setSelectionVisible", "(Z)V"),
            ("setMagicCaretPosition", "(Ljava/awt/Point;)V"),
            ("getMagicCaretPosition", "()Ljava/awt/Point;"),
            ("setBlinkRate", "(I)V"),
            ("getBlinkRate", "()I"),
            ("getDot", "()I"),
            ("getMark", "()I"),
            ("setDot", "(I)V"),
            ("moveDot", "(I)V"),
        ],
        "text/Highlighter" => &[
            (
                "addHighlight",
                "(IILjavax/swing/text/Highlighter$HighlightPainter;)Ljava/lang/Object;",
            ),
            ("removeHighlight", "(Ljava/lang/Object;)V"),
            ("removeAllHighlights", "()V"),
            ("changeHighlight", "(Ljava/lang/Object;II)V"),
            (
                "getHighlights",
                "()[Ljavax/swing/text/Highlighter$Highlight;",
            ),
        ],
        "text/Highlighter$HighlightPainter" => &[(
            "paint",
            "(Ljava/awt/Graphics;IILjava/awt/Shape;Ljavax/swing/text/JTextComponent;)V",
        )],
        "text/Highlighter$Highlight" => &[
            ("getStartOffset", "()I"),
            ("getEndOffset", "()I"),
            (
                "getPainter",
                "()Ljavax/swing/text/Highlighter$HighlightPainter;",
            ),
        ],
        "text/Keymap" => &[
            ("getName", "()Ljava/lang/String;"),
            ("getDefaultAction", "()Ljavax/swing/Action;"),
            ("setDefaultAction", "(Ljavax/swing/Action;)V"),
            ("getAction", "(Ljavax/swing/KeyStroke;)Ljavax/swing/Action;"),
            ("getBoundKeyStrokes", "()[Ljavax/swing/KeyStroke;"),
            ("getBoundActions", "()[Ljavax/swing/Action;"),
            (
                "getKeyStrokesForAction",
                "(Ljavax/swing/Action;)[Ljavax/swing/KeyStroke;",
            ),
            ("isLocallyDefined", "(Ljavax/swing/KeyStroke;)Z"),
            (
                "addActionForKeyStroke",
                "(Ljavax/swing/KeyStroke;Ljavax/swing/Action;)V",
            ),
            ("removeKeyStrokeBinding", "(Ljavax/swing/KeyStroke;)V"),
            ("removeBindings", "()V"),
            ("getResolveParent", "()Ljavax/swing/text/Keymap;"),
            ("setResolveParent", "(Ljavax/swing/text/Keymap;)V"),
        ],
        _ => return false,
    };
    f.access |= ABSTRACT | INTERFACE;
    for &(method, desc) in methods {
        f.declare_method(PUBLIC | ABSTRACT, method, desc)
    }
    if matches!(key, "text/Caret" | "text/Highlighter") {
        for op in ["install", "deinstall"] {
            f.declare_method(
                PUBLIC | ABSTRACT,
                op,
                "(Ljavax/swing/text/JTextComponent;)V",
            )
        }
        f.declare_method(PUBLIC | ABSTRACT, "paint", "(Ljava/awt/Graphics;)V");
    }
    if matches!(
        key,
        "text/Caret" | "text/Style" | "SpinnerModel" | "colorchooser/ColorSelectionModel"
    ) {
        for op in ["addChangeListener", "removeChangeListener"] {
            f.declare_method(
                PUBLIC | ABSTRACT,
                op,
                "(Ljavax/swing/event/ChangeListener;)V",
            )
        }
    }
    true
}
