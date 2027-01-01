import javax.swing.*;
import javax.swing.plaf.basic.*;
import javax.swing.plaf.metal.*;

public class SwingComboUIState {
    static class Delegate extends BasicComboBoxUI {
        String sequence = "";
        protected void installDefaults() { sequence += "D"; super.installDefaults(); }
        protected void installListeners() { sequence += "L"; super.installListeners(); }
        protected void installComponents() { sequence += "C"; super.installComponents(); }
        protected void installKeyboardActions() { sequence += "K"; super.installKeyboardActions(); }
        protected void uninstallDefaults() { sequence += "d"; super.uninstallDefaults(); }
        protected void uninstallListeners() { sequence += "l"; super.uninstallListeners(); }
        protected void uninstallComponents() { sequence += "c"; super.uninstallComponents(); }
        protected void uninstallKeyboardActions() { sequence += "k"; super.uninstallKeyboardActions(); }
        void check() {
            System.out.println(sequence + "/" + (comboBox != null) + "/" +
                (listBox != null) + "/" + (arrowButton != null) + "/" + (popup != null));
            if (comboBox != null) {
                System.out.println(arrowButton.getName() + "/" + arrowButton.isEnabled()
                    + "/" + (editor != null) + "/" + (currentValuePane.getParent() == comboBox));
            }
        }
        void select() {
            selectNextPossibleValue();
            selectNextPossibleValue();
            System.out.println(comboBox.getSelectedIndex() + "/" + listBox.getSelectedIndex());
            selectPreviousPossibleValue();
            System.out.println(comboBox.getSelectedIndex() + "/" + listBox.getSelectedIndex());
        }
    }
    public static void main(String[] args) {
        JComboBox<Object> box = new JComboBox<>(new Object[]{"a","b","c"});
        Delegate ui = new Delegate();
        box.setUI(ui);
        ui.check();
        ui.select();
        box.setEditable(true);
        box.setEnabled(false);
        ui.check();
        box.setEnabled(true);
        box.setEditable(false);
        System.out.println(box.getInputMap(JComponent.WHEN_ANCESTOR_OF_FOCUSED_COMPONENT)
            .get(KeyStroke.getKeyStroke("ENTER")));
        System.out.println(box.getActionMap().get("togglePopup") != null);
        box.setUI(new MetalComboBoxUI());
        ui.check();
        System.out.println(BasicComboBoxUI.createUI(box).getClass().getName());
        System.out.println(MetalComboBoxUI.createUI(box).getClass().getName());
    }
}
