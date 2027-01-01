import java.awt.ComponentOrientation;
import javax.swing.*;
import javax.swing.plaf.synth.SynthComboBoxUI;

public class SwingSynthCombo {
    private static class Delegate extends SynthComboBoxUI {
        void describe(JComboBox<Object> box) {
            System.out.println(popup.getClass().getName());
            System.out.println(arrowButton.getName() + "/" + arrowButton.getModel().getClass().getName());
            System.out.println((listBox == popup.getList()) + "/" + getContext(box).getComponentState());
        }
    }

    public static void main(String[] args) throws Exception {
        UIManager.setLookAndFeel("javax.swing.plaf.nimbus.NimbusLookAndFeel");
        JComboBox<Object> box = new JComboBox<>(new Object[] {"one", "two"});
        System.out.println(box.getUI().getClass().getName());
        Delegate delegate = new Delegate();
        box.setUI(delegate);
        delegate.describe(box);
        System.out.println(box.getRenderer().getClass().getName());
        System.out.println(box.getEditor().getClass().getName());
        JTextField input = (JTextField)box.getEditor().getEditorComponent();
        System.out.println(input.getName() + "/" + input.getColumns());
        box.setEnabled(false);
        box.setComponentOrientation(ComponentOrientation.RIGHT_TO_LEFT);
        JList<Object> values = new JList<>();
        for (Object value : new Object[]{ null, "", "two" }) {
            JLabel cell = (JLabel)box.getRenderer().getListCellRendererComponent(values, value, 0, true, false);
            System.out.println(cell.getName() + "/[" + cell.getText() + "]/"
                    + cell.isEnabled() + "/" + cell.getComponentOrientation().isLeftToRight());
        }
        delegate.describe(box);
        box.setEnabled(true);
        box.setEditable(true);
        box.setSelectedIndex(1);
        System.out.println(input.getText());
        delegate.describe(box);
        box.updateUI();
        System.out.println(box.getSelectedItem() + "/" + box.getEditor().getEditorComponent().getName());
    }
}
