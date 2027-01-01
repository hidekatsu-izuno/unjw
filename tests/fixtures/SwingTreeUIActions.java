import javax.swing.*;
import javax.swing.plaf.basic.BasicTreeUI;

public class SwingTreeUIActions {
    public static void main(String[] args) {
        BasicTreeUI ui = new BasicTreeUI();
        Action step = ui.new TreeIncrementAction(2, "forward");
        Action first = ui.new TreeHomeAction(-1, "first");
        Action last = ui.new TreeHomeAction(1, "last");
        Action traverse = ui.new TreeTraverseAction(1, "expand");
        Action page = ui.new TreePageAction(-1, "page");
        Action toggle = ui.new TreeToggleAction("toggle");
        Action cancel = ui.new TreeCancelEditingAction("cancel");
        System.out.println(step.isEnabled()+"/"+step.getValue(Action.NAME));
        step.actionPerformed(null);
        JTree tree = new JTree(new String[]{"a","b","c","d"});
        tree.setUI(ui);
        tree.setSize(200,200);
        tree.setRootVisible(true);
        tree.expandRow(0);
        first.actionPerformed(null);
        System.out.println(step.isEnabled()+"/"+cancel.isEnabled()+"/"+tree.getLeadSelectionRow());
        step.actionPerformed(null);
        System.out.println(tree.getLeadSelectionRow());
        last.actionPerformed(null);
        System.out.println(tree.getLeadSelectionRow()==tree.getRowCount()-1);
        first.actionPerformed(null);
        toggle.actionPerformed(null);
        System.out.println(tree.isExpanded(0));
        traverse.actionPerformed(null);
        System.out.println(tree.isExpanded(0));
        tree.setEnabled(false);
        System.out.println(page.isEnabled()+"/"+toggle.isEnabled()+"/"+last.isEnabled());
        tree.setUI(null);
        System.out.println(step.isEnabled());
    }
}
