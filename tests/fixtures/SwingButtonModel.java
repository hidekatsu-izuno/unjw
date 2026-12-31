import java.awt.event.*;
import javax.swing.*;
import javax.swing.event.*;

public class SwingButtonModel extends JButton {
    String order = "";
    int clicks;
    protected ChangeListener createChangeListener() {
        order += "C";
        return super.createChangeListener();
    }
    protected ActionListener createActionListener() {
        order += "A";
        ActionListener forward = super.createActionListener();
        return e -> { clicks++; forward.actionPerformed(e); };
    }
    protected ItemListener createItemListener() {
        order += "I";
        return super.createItemListener();
    }
    void report() {
        System.out.println(order + "/" + clicks + "/" + (actionListener != null)
                + "/" + (changeListener != null) + "/" + (itemListener != null));
    }
    static void click(ButtonModel m) {
        m.setArmed(true);
        m.setPressed(true);
        m.setPressed(false);
        m.setArmed(false);
    }
    public static void main(String[] args) {
        SwingButtonModel b = new SwingButtonModel();
        ButtonModel a = b.getModel();
        DefaultButtonModel replacement = new DefaultButtonModel();
        b.addPropertyChangeListener("model", e -> System.out.println(e.getNewValue() == b.getModel()));
        b.setModel(replacement);
        b.report();
        click(a);
        b.report();
        click(replacement);
        b.report();
        b.setModel(null);
        click(replacement);
        b.report();
    }
}
