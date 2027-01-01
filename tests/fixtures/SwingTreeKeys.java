import java.awt.ComponentOrientation;
import java.awt.event.ActionEvent;
import java.util.Arrays;
import javax.swing.*;
import javax.swing.tree.TreeSelectionModel;

public class SwingTreeKeys {
    static void invoke(JTree tree, String name) {
        Action action = tree.getActionMap().get(name);
        action.actionPerformed(new ActionEvent(tree, ActionEvent.ACTION_PERFORMED, name));
        System.out.println(name + "/" + tree.getRowCount() + "/" + Arrays.toString(tree.getSelectionRows())
                + "/" + tree.getLeadSelectionRow() + "/" + tree.getRowForPath(tree.getAnchorSelectionPath())
                + "/" + tree.isEditing());
    }
    static void key(JTree t, String text) {
        Object name = t.getInputMap().get(KeyStroke.getKeyStroke(text));
        System.out.println(text + "/" + name);
        invoke(t, (String)name);
    }
    public static void main(String[] args) {
        JTree t = new JTree();
        t.setRowHeight(16);
        t.setSize(120, 64);
        System.out.println(t.getInputMap(JComponent.WHEN_ANCESTOR_OF_FOCUSED_COMPONENT)
                .get(KeyStroke.getKeyStroke("ESCAPE")));
        key(t,"DOWN");
        key(t,"DOWN");
        key(t,"RIGHT");
        key(t,"RIGHT");
        key(t,"shift DOWN");
        key(t,"ctrl DOWN");
        key(t,"SPACE");
        key(t,"ctrl shift SPACE");
        key(t,"ctrl SPACE");
        key(t,"ctrl SPACE");
        invoke(t,"moveSelectionToParent");
        key(t,"LEFT");
        invoke(t,"toggle");
        invoke(t,"collapse");
        key(t,"HOME");
        key(t,"shift END");
        invoke(t,"clearSelection");
        invoke(t,"selectAll");
        key(t,"ctrl HOME");
        key(t,"shift SPACE");
        t.getSelectionModel().setSelectionMode(TreeSelectionModel.SINGLE_TREE_SELECTION);
        key(t,"END");
        key(t,"ctrl UP");
        key(t,"shift UP");
        key(t,"PAGE_DOWN");
        key(t,"PAGE_UP");
        t.setEditable(true);
        key(t,"F2");
        invoke(t,"cancel");
        t.setComponentOrientation(ComponentOrientation.RIGHT_TO_LEFT);
        t.updateUI();
        System.out.println(t.getInputMap().get(KeyStroke.getKeyStroke("LEFT")) + "/" +
                t.getInputMap().get(KeyStroke.getKeyStroke("RIGHT")));
        t.getInputMap().put(KeyStroke.getKeyStroke("F5"), "custom");
        t.setUI(null);
        System.out.println(t.getInputMap().get(KeyStroke.getKeyStroke("F5")) + "/"
                + t.getInputMap().get(KeyStroke.getKeyStroke("DOWN")) + "/"
                + t.getActionMap().get("selectChild"));
    }
}
