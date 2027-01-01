import java.awt.Component;
import java.awt.Container;
import javax.swing.*;
import javax.swing.plaf.OptionPaneUI;
import javax.swing.plaf.basic.BasicOptionPaneUI;

public class SwingOptionPaneUI {
    static class Wrapped extends JOptionPane {
        Wrapped() { super("short\n\none two three"); }
        public int getMaxCharactersPerLineCount() { return 4; }
    }
    static class AppUI extends OptionPaneUI {
        public void selectInitialValue(JOptionPane p) { p.setValue("focused"); }
        public boolean containsCustomComponents(JOptionPane p) { return true; }
    }
    static Component find(Container parent, String name) {
        for (int i = 0; i < parent.getComponentCount(); i++) {
            Component child = parent.getComponent(i);
            if (name.equals(child.getName())) return child;
            if (child instanceof Container) {
                Component result = find((Container)child, name);
                if (result != null) return result;
            }
        }
        return null;
    }
    static void click(JOptionPane pane, int index) {
        Container buttons = (Container)find(pane, "OptionPane.buttonArea");
        ((JButton)buttons.getComponent(index)).doClick(0);
        System.out.println(pane.getValue() + "/" + pane.getInputValue());
    }
    public static void main(String[] args) {
        JOptionPane pane = new JOptionPane("edit", JOptionPane.PLAIN_MESSAGE, JOptionPane.OK_CANCEL_OPTION);
        pane.setUI(new BasicOptionPaneUI());
        System.out.println(pane.isOpaque() + "/" + pane.getUI().containsCustomComponents(pane));
        pane.setWantsInput(true);
        JTextField field = (JTextField)find(pane,"OptionPane.textField");
        field.setText("entry");
        click(pane, 1);
        click(pane, 0);
        field.setText("pressed");
        field.postActionEvent();
        System.out.println(pane.getInputValue());
        pane.setInitialSelectionValue("second");
        pane.setSelectionValues(new String[]{"first", "second"});
        pane.setOptions(new Object[]{"choose", "other"});
        click(pane, 1);
        pane.setSelectionValues(new Object[20]);
        System.out.println(find(pane,"OptionPane.list") instanceof JList);
        pane.setWantsInput(false);
        pane.setMessage(new Object[]{"help", new JLabel("custom")});
        System.out.println(pane.getUI().containsCustomComponents(pane));
        Object name = pane.getInputMap(JComponent.WHEN_IN_FOCUSED_WINDOW).get(KeyStroke.getKeyStroke("ESCAPE"));
        pane.getActionMap().get(name).actionPerformed(new java.awt.event.ActionEvent(pane, 0, "close"));
        System.out.println(name + "/" + pane.getValue());
        pane.setUI(new AppUI());
        pane.selectInitialValue();
        System.out.println(pane.getValue() + "/" + pane.getComponentCount());
        pane.setUI(null);
        pane.selectInitialValue();
        pane.updateUI();
        System.out.println(pane.getUI() instanceof BasicOptionPaneUI);
        JOptionPane wrapped = new Wrapped();
        System.out.println(find(wrapped, "OptionPane.break") != null);
        System.out.println(((JLabel)find(wrapped, "OptionPane.label")).getText());
    }
}
