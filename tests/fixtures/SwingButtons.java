import javax.swing.*;
import java.awt.event.*;
public class SwingButtons {
    static void click(ButtonModel m) {
        m.setArmed(true);
        m.setPressed(true);
        m.setPressed(false);
        m.setArmed(false);
    }
    static void exercise(DefaultButtonModel m) {
        m.addChangeListener(e -> System.out.println("state " + (e.getSource() == m) + " " +
            m.isEnabled() + " " + m.isArmed() + " " + m.isPressed() + " " +
            m.isSelected() + " " + m.isRollover() + " " + m.getMnemonic()));
        ActionListener action = e -> System.out.println("action " + e.getActionCommand() + " " +
            e.getID() + " " + (e.getSource() == m) + " " + e.getModifiers());
        m.addActionListener(action);
        m.addItemListener(e -> System.out.println("item " + e.getStateChange() + " " +
            (e.getItem() == m) + " " + e.getID()));
        System.out.println(m.getListeners(ActionListener.class).length + " " +
            m.getItemListeners().length + " " + m.getChangeListeners().length);
        m.setActionCommand("go");
        m.setMnemonic(88);
        m.setMnemonic(88);
        m.setRollover(true);
        click(m);
        m.setSelected(true);
        m.setArmed(true);
        m.setPressed(true);
        m.setEnabled(false);
        click(m);
        m.setEnabled(true);
        m.removeActionListener(action);
        click(m);
    }
    public static void main(String[] args) {
        exercise(new DefaultButtonModel());
        exercise(new JToggleButton.ToggleButtonModel());
        ButtonGroup group = new ButtonGroup();
        ButtonModel a = new JToggleButton.ToggleButtonModel();
        ButtonModel b = new JToggleButton.ToggleButtonModel();
        a.setGroup(group);
        b.setGroup(group);
        click(a);
        click(a);
        System.out.println(a.isSelected() + " " + group.isSelected(a));
        click(b);
        System.out.println(a.isSelected() + " " + b.isSelected() + " " + (group.getSelection() == b));
        group.clearSelection();
        System.out.println(b.isSelected());
    }
}
