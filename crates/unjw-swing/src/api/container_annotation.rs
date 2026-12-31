//! Runtime annotation attributes for the public Swing container contract.
use super::*;
pub(super) fn declare(f: &mut Definition) {
    f.access |= ANNOTATION | INTERFACE | ABSTRACT;
    f.interfaces.push("java/lang/annotation/Annotation".into());
    // Annotation element values reference constant pool indices.
    let value = text(f, "value");
    let target = text(f, "Ljava/lang/annotation/Target;");
    let element = text(f, "Ljava/lang/annotation/ElementType;");
    let ty = text(f, "TYPE");
    let retention = text(f, "Ljava/lang/annotation/Retention;");
    let policy = text(f, "Ljava/lang/annotation/RetentionPolicy;");
    let runtime = text(f, "RUNTIME");
    let empty = text(f, "");
    let mut attrs = vec![0, 2];
    attrs.extend(target);
    attrs.extend([0, 1]);
    attrs.extend(value);
    attrs.extend([b'[', 0, 1, b'e']);
    attrs.extend(element);
    attrs.extend(ty);
    attrs.extend(retention);
    attrs.extend([0, 1]);
    attrs.extend(value);
    attrs.push(b'e');
    attrs.extend(policy);
    attrs.extend(runtime);
    f.visible_annotations = Some(attrs);
    let yes = f.literal(Literal::Integer(1)).to_be_bytes();
    for (key, desc, tag, [a, b]) in [
        ("value", "()Z", b'Z', yes),
        ("delegate", "()Ljava/lang/String;", b's', empty),
    ] {
        f.declare_method(PUBLIC | ABSTRACT, key, desc);
        f.methods.last_mut().unwrap().annotation_default = Some(vec![tag, a, b]);
    }
}
fn text(f: &mut Definition, s: &str) -> [u8; 2] {
    f.literal(Literal::Text(s.into())).to_be_bytes()
}
pub(super) fn attach(f: &mut Definition, name: &str) {
    let Some(simple) = name.strip_prefix("javax/swing/") else {
        return;
    };
    let delegate = match simple {
        "JApplet" | "JDialog" | "JFrame" | "JInternalFrame" | "JWindow" => Some("getContentPane"),
        "JScrollPane" => Some("getViewport"),
        "JMenu" | "JMenuBar" | "JOptionPane" | "JTabbedPane" | "JTextPane" | "JToolBar" => None,
        "JButton"
        | "JCheckBox"
        | "JCheckBoxMenuItem"
        | "JColorChooser"
        | "JComboBox"
        | "JEditorPane"
        | "JFileChooser"
        | "JLabel"
        | "JList"
        | "JMenuItem"
        | "JPasswordField"
        | "JPopupMenu"
        | "JProgressBar"
        | "JRadioButton"
        | "JRadioButtonMenuItem"
        | "JScrollBar"
        | "JSeparator"
        | "JSlider"
        | "JSpinner"
        | "JTable"
        | "JTextArea"
        | "text/JTextComponent"
        | "JTextField"
        | "JToggleButton"
        | "JTree" => Some(""),
        _ => return,
    };
    let mut attrs = vec![0, 1];
    attrs.extend(text(f, "Ljavax/swing/SwingContainer;"));
    attrs.extend([0, u8::from(delegate.is_some())]);
    match delegate {
        None => (),
        Some("") => {
            attrs.extend(text(f, "value"));
            attrs.push(b'Z');
            attrs.extend(f.literal(Literal::Integer(0)).to_be_bytes());
        }
        Some(method) => {
            attrs.extend(text(f, "delegate"));
            attrs.push(b's');
            attrs.extend(text(f, method));
        }
    }
    f.visible_annotations = Some(attrs);
}
