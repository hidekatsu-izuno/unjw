import javax.swing.*;
import java.awt.event.*;
public class SwingCommandBinding {
    static class Save extends AbstractAction {
        Save() {
            super("save");
            putValue(SHORT_DESCRIPTION, "write file");
            putValue(ACTION_COMMAND_KEY, "write");
        }
        public void actionPerformed(ActionEvent e) {
            System.out.println(e.getActionCommand());
        }
    }
    static void show(JTextField field, Save save) {
        System.out.println((field.getAction() == save) + "/" + field.getActionListeners().length
            + "/" + field.isEnabled() + "/" + field.getToolTipText() + "/" + field.getText());
        field.postActionEvent();
    }
    public static void main(String[] args) {
        JTextField field = new JTextField("content");
        Save save = new Save();
        field.addActionListener(save);
        field.setAction(save);
        field.setAction(save);
        show(field,save);
        save.setEnabled(false);
        save.putValue(Action.SHORT_DESCRIPTION,"new tip");
        save.putValue(Action.ACTION_COMMAND_KEY,"new command");
        show(field,save);
        field.removeActionListener(save);
        save.putValue(Action.SHORT_DESCRIPTION,"detached");
        show(field,save);
        field.setAction(save);
        field.setAction(new Save());
        save.setEnabled(true);
        show(field,save);
        field.setAction(null);
        show(field,save);
    }
}
