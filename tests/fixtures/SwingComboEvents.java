import javax.swing.*;
import javax.swing.event.*;

public class SwingComboEvents {
    public static void main(String[] args) {
        JComboBox<String> box = new JComboBox<>(new String[]{"A", "B", "C"});
        box.addItemListener(e -> System.out.println("item/" + e.getStateChange() + "/" + e.getItem()
                + "/" + (e.getSource() == box) + "/" + e.getID()));
        box.addActionListener(e -> System.out.println("action/" + e.getActionCommand()
                + "/" + box.getSelectedItem()));
        box.setSelectedIndex(1);
        box.setSelectedIndex(1);
        box.setSelectedItem("other");
        ComboBoxModel<String> old = box.getModel();
        old.setSelectedItem("C");
        box.setModel(new DefaultComboBoxModel<>(new String[]{"X", "Y"}));
        old.setSelectedItem("A");
        box.setActionCommand("change");
        box.setEditable(true);
        box.getEditor().setItem("edited");
        box.actionPerformed(null);
        System.out.println(box.getActionCommand());
        box.addPopupMenuListener(new PopupMenuListener() {
            public void popupMenuWillBecomeVisible(PopupMenuEvent e) { System.out.println("show"); }
            public void popupMenuWillBecomeInvisible(PopupMenuEvent e) { System.out.println("hide"); }
            public void popupMenuCanceled(PopupMenuEvent e) { System.out.println(e.getSource() == box); }
        });
        box.firePopupMenuWillBecomeVisible();
        box.firePopupMenuWillBecomeInvisible();
        box.firePopupMenuCanceled();
    }
}
