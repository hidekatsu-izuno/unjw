import java.awt.event.ActionEvent;
import javax.swing.*;

public class SwingButtonAction {
    static class Task extends AbstractAction {
        Task(String name) { super(name); }
        public void actionPerformed(ActionEvent e) {
            System.out.println(getValue(NAME) + "/" + e.getActionCommand());
        }
    }
    static void show(AbstractButton b) {
        System.out.println(b.getText() + "/" + b.getToolTipText() + "/" + b.getActionCommand()
                + "/" + b.isEnabled() + "/" + b.getMnemonic() + "/" + b.getDisplayedMnemonicIndex());
    }
    public static void main(String[] args) {
        Task open = new Task("Open");
        open.putValue(Action.MNEMONIC_KEY, Integer.valueOf('P'));
        open.putValue(Action.SHORT_DESCRIPTION, "Read");
        open.putValue(Action.ACTION_COMMAND_KEY, "file-open");
        JButton b = new JButton(open);
        show(b);
        b.setAction(open);
        b.doClick(0);
        open.putValue(Action.NAME, "Reopen");
        open.setEnabled(false);
        show(b);
        b.setHideActionText(true);
        open.putValue(Action.NAME, "Load");
        show(b);
        b.setHideActionText(false);
        show(b);
        Task save = new Task("Save");
        b.setAction(save);
        open.putValue(Action.NAME, "Old");
        show(b);
        b.doClick(0);
        b.setAction(null);
        show(b);
        System.out.println(open.getPropertyChangeListeners().length + "/" + save.getPropertyChangeListeners().length);
        save.putValue(Action.SELECTED_KEY, Boolean.TRUE);
        JCheckBox check = new JCheckBox(save);
        System.out.println(check.isSelected());
        save.putValue(Action.SELECTED_KEY, Boolean.FALSE);
        System.out.println(check.isSelected());
        check.setSelected(true);
        System.out.println(save.getValue(Action.SELECTED_KEY));
        check.removeActionListener(save);
        System.out.println(check.getAction() == null);
    }
}
