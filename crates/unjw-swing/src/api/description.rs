//! Components that override the protected diagnostic string.
use super::*;
pub fn binding(n: &str) -> bool {
    matches!(
        n.strip_prefix("javax/swing/"),
        Some(
            "AbstractButton"
                | "JButton"
                | "JCheckBox"
                | "JCheckBoxMenuItem"
                | "JComboBox"
                | "JLabel"
                | "JLayeredPane"
                | "JList"
                | "JMenu"
                | "JMenuBar"
                | "JMenuItem"
                | "JPanel"
                | "JPopupMenu"
                | "JProgressBar"
                | "JRadioButton"
                | "JRadioButtonMenuItem"
                | "JRootPane"
                | "JScrollBar"
                | "JScrollPane"
                | "JSeparator"
                | "JSlider"
                | "JSplitPane"
                | "JTabbedPane"
                | "JToggleButton"
                | "JToolBar"
                | "JToolTip"
        )
    )
}
pub(super) fn extend(f: &mut Definition, n: &str) {
    if binding(n) {
        f.declare_method(PROTECTED | NATIVE, "paramString", "()Ljava/lang/String;");
    }
}
