import javax.swing.*;
public class SwingComboUI {
    static class Combo extends JComboBox<String> {
        Combo() { super(new String[]{"Alpha","Able","Beta"}); }
        void keys() { setKeySelectionManager(createDefaultKeySelectionManager()); }
    }
    public static void main(String[] args) throws Exception {
        Combo box = new Combo();
        box.keys();
        for (char ch : new char[]{'a','A','b','x'}) {
            System.out.println(box.selectWithKeyChar(ch) + "/" + box.getSelectedItem());
        }
        box.setKeySelectionManager((key,model) -> model.getSize() - 1);
        System.out.println(box.selectWithKeyChar('w') + "/" + box.getSelectedIndex());
        box.setMaximumRowCount(5);
        box.setPrototypeDisplayValue("wide");
        box.setLightWeightPopupEnabled(false);
        for (String laf : new String[]{"javax.swing.plaf.metal.MetalLookAndFeel",
                                      "javax.swing.plaf.nimbus.NimbusLookAndFeel"}) {
            UIManager.setLookAndFeel(laf);
            box.updateUI();
            System.out.println(box.getUI().getClass().getName() + "/" + box.getMaximumRowCount()
                + "/" + box.getPrototypeDisplayValue() + "/" + box.isLightWeightPopupEnabled());
            box.configureEditor(box.getEditor(), "text");
            System.out.println(box.getEditor().getItem() + "/" + (box.getEditor().getEditorComponent() instanceof JTextField));
            System.out.println(box.getRenderer() != null);
        }
    }
}
