import javax.swing.*;
public class SwingComponents {
    public static void main(String[] args) {
        JLabel label = new JLabel("caption", SwingConstants.RIGHT);
        label.setToolTipText("help");
        label.setIconTextGap(6);
        label.setOpaque(true);
        label.putClientProperty("key", "value");
        System.out.println(label.getText() + " " + label.getUIClassID() + " " +
            label.getToolTipText() + " " + label.getIconTextGap() + " " +
            label.getHorizontalAlignment() + " " + label.isOpaque() + " " +
            label.getClientProperty("key"));
        label.putClientProperty("key", null);
        System.out.println(label.getClientProperty("key"));
        JButton push = new JButton("Run");
        Icon icon = new Icon() {
            public int getIconWidth() { return 4; }
            public int getIconHeight() { return 4; }
            public void paintIcon(java.awt.Component c, java.awt.Graphics g, int x, int y) { }
        };
        push.setRolloverEnabled(false);
        push.setRolloverSelectedIcon(icon);
        push.setDisabledIcon(icon);
        push.setSelectedIcon(icon);
        push.setPressedIcon(icon);
        push.setDisabledSelectedIcon(icon);
        System.out.println(push.isRolloverEnabled() && push.getRolloverSelectedIcon() == icon
            && push.getDisabledIcon() == icon && push.getSelectedIcon() == icon
            && push.getPressedIcon() == icon && push.getDisabledSelectedIcon() == icon);
        System.out.println(push.isFocusPainted() + " " + push.isContentAreaFilled() + " " + push.isBorderPainted());
        push.setFocusPainted(false);
        push.setContentAreaFilled(false);
        push.setBorderPainted(false);
        System.out.println(push.isFocusPainted() + " " + push.isContentAreaFilled() + " " + push.isBorderPainted());
        push.addActionListener(e -> System.out.println(e.getActionCommand() + " " + (e.getSource() == push)));
        push.doClick(0);
        push.setActionCommand("custom");
        push.doClick(0);
        push.setEnabled(false);
        push.doClick(0);
        System.out.println(push.isEnabled() + " " + push.getUIClassID());
        JCheckBox check = new JCheckBox("test");
        System.out.println(check.isBorderPainted() + " " + check.isBorderPaintedFlat());
        check.setBorderPaintedFlat(true);
        System.out.println(check.isBorderPaintedFlat());
        check.addItemListener(e -> System.out.println(e.getStateChange() + " " + (e.getItem() == check)));
        check.addActionListener(e -> System.out.println(e.getActionCommand()));
        check.doClick(0);
        System.out.println(check.getSelectedObjects()[0]);
        ButtonModel before = check.getModel();
        check.setModel(new JToggleButton.ToggleButtonModel());
        before.setSelected(false);
        check.getModel().setSelected(true);
        check.doClick(0);
        JRadioButton a = new JRadioButton("A", true);
        JRadioButton b = new JRadioButton("B", true);
        ButtonGroup group = new ButtonGroup();
        group.add(a);
        group.add(b);
        System.out.println(group.getButtonCount() + " " + a.isSelected() + " " + b.isSelected());
        b.doClick(0);
        b.doClick(0);
        System.out.println(a.isSelected() + " " + b.isSelected() + " " + (group.getSelection() == b.getModel()));
        group.remove(b);
        System.out.println(group.getButtonCount() + " " + (group.getSelection() == null));
    }
}
