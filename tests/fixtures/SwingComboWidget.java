import javax.swing.*;
import java.util.Vector;

public class SwingComboWidget {
    static void show(JComboBox<String> box) {
        System.out.println(box.getItemCount() + "/" + box.getSelectedIndex() + "/"
            + box.getSelectedItem() + "/" + box.getSelectedObjects().length);
    }
    public static void main(String[] args) {
        String[] values = {"Apple", "banana", "Apricot"};
        JComboBox<String> box = new JComboBox<>(values);
        System.out.println(box.getUIClassID() + "/" + box.getUI().getClass().getName());
        System.out.println(box.isEditable() + "/" + box.isLightWeightPopupEnabled()
            + "/" + box.getMaximumRowCount() + "/" + box.isPopupVisible());
        show(box);
        box.setSelectedIndex(2);
        show(box);
        box.setSelectedItem("missing");
        show(box);
        box.setEditable(true);
        box.setSelectedItem("new");
        show(box);
        box.setSelectedIndex(-1);
        show(box);
        box.setEditable(false);
        box.insertItemAt("first", 0);
        box.setSelectedItem(new String("banana"));
        System.out.println(box.getSelectedItem() == values[1]);
        show(box);
        box.removeItemAt(2);
        show(box);
        box.removeAllItems();
        show(box);
        box.addItem("single");
        show(box);
        box.removeItem("single");
        show(box);
        try { box.setSelectedIndex(4); }
        catch (IllegalArgumentException ok) { System.out.println("range"); }
        Vector<String> list = new Vector<>();
        list.add("v");
        show(new JComboBox<>(list));
        show(new JComboBox<>());
    }
}
