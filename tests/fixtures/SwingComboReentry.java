import java.awt.event.ActionListener;
import javax.swing.JComboBox;

public class SwingComboReentry extends JComboBox<String> {
    int commands;
    public String getActionCommand() {
        commands++;
        return super.getActionCommand();
    }
    public static void main(String[] args) {
        SwingComboReentry box = new SwingComboReentry();
        box.commands = 0;
        box.fireActionEvent();
        System.out.println(box.commands);
        ActionListener throwing = e -> { throw new IllegalStateException("stop"); };
        box.addActionListener(e -> {
            System.out.println("first/" + e.getActionCommand());
            box.fireActionEvent();
        });
        box.addActionListener(throwing);
        try { box.fireActionEvent(); }
        catch (IllegalStateException expected) { System.out.println(expected.getMessage()); }
        box.removeActionListener(throwing);
        box.addActionListener(e -> System.out.println("last/" + (e.getWhen() > 0)));
        box.fireActionEvent();
        System.out.println(box.commands);
    }
}
