import java.awt.Component;
import java.awt.Container;
import java.awt.event.ActionEvent;
import javax.swing.*;

public class SwingChooserViews {
    private static Component find(Component current, Class<?> type) {
        if (type.isInstance(current)) return current;
        if (current instanceof Container) {
            for (Component child : ((Container)current).getComponents()) {
                Component match = find(child, type);
                if (match != null) return match;
            }
        }
        return null;
    }

    private static void select(JFileChooser box, String key) {
        Action action = box.getActionMap().get(key);
        action.actionPerformed(new ActionEvent(box, ActionEvent.ACTION_PERFORMED, key));
    }

    public static void main(String[] args) {
        JFileChooser box = new JFileChooser();
        box.setControlButtonsAreShown(false);
        JList<?> list = (JList<?>)find(box, JList.class);
        System.out.println(list.getLayoutOrientation());
        select(box, "viewTypeDetails");
        JTable details = (JTable)find(box, JTable.class);
        System.out.println((list.getSelectionModel() == details.getSelectionModel())
                + "/" + (details.getColumnCount() > 0));
        select(box, "viewTypeList");
        System.out.println(list == find(box, JList.class));
        select(box, "viewTypeDetails");
        System.out.println(details == find(box, JTable.class));
        System.out.println(box.getActionMap().get("editFileName") != null);
    }
}
