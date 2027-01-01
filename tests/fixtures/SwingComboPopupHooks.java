import java.awt.*;
import javax.swing.*;
import javax.swing.plaf.basic.BasicComboPopup;

public class SwingComboPopupHooks {
    static class Popup extends BasicComboPopup {
        Popup(JComboBox<Object> b) { super(b); }
        protected void installKeyboardActions() { System.out.println("keys+"); }
        protected void uninstallKeyboardActions() { System.out.println("keys-"); }
        protected void installComboBoxModelListeners(ComboBoxModel model) {
            System.out.println("model+" + model.getSize());
            super.installComboBoxModelListeners(model);
        }
        protected void uninstallComboBoxModelListeners(ComboBoxModel model) {
            System.out.println("model-" + model.getSize());
            super.uninstallComboBoxModelListeners(model);
        }
        void check() {
            System.out.println((listMouseListener != null) + "/" + (listMouseMotionListener != null)
                + "/" + (itemListener != null) + "/" + (propertyChangeListener != null)
                + "/" + (listSelectionListener != null) + "/" + (listDataListener != null));
            System.out.println(getPopupHeightForRowCount(2) + "/" + getPopupHeightForRowCount(10));
            list.setSelectedIndex(0);
            autoScrollDown();
            autoScrollDown();
            autoScrollUp();
            System.out.println(list.getSelectedIndex());
        }
    }
    public static void main(String[] args) {
        JComboBox<Object> box = new JComboBox<>(new Object[]{"x","y","z"});
        box.setRenderer((list,value,index,selected,focus) -> {
            JLabel label = new JLabel();
            label.setPreferredSize(new Dimension(30, 10 + index));
            return label;
        });
        Popup popup = new Popup(box);
        popup.check();
        box.setModel(new DefaultComboBoxModel<>(new Object[]{"k","j"}));
        popup.check();
        popup.uninstallingUI();
    }
}
