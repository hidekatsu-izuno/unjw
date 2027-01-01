import java.awt.HeadlessException;
import javax.swing.*;

public class SwingDropModes {
    public static void main(String[] args) {
        JTree tree = new JTree();
        JList<String> list = new JList<>();
        System.out.println(tree.getDropMode() == DropMode.USE_SELECTION);
        System.out.println(tree.getDropLocation() == null && list.getDropLocation() == null);
        for (DropMode mode : DropMode.values()) {
            try {
                tree.setDropMode(mode);
                System.out.println(mode.ordinal() + "/" + (tree.getDropMode() == mode));
            } catch (IllegalArgumentException ex) { System.out.println("rejected"); }
        }
        try { tree.setDropMode(null); } catch (IllegalArgumentException e) { System.out.println("null"); }
        tree.setDragEnabled(false);
        try { tree.setDragEnabled(true); } catch (HeadlessException e) { System.out.println("headless"); }
        System.out.println(tree.getDragEnabled());
    }
}
