import java.awt.event.*;
import javax.swing.*;
import javax.swing.plaf.basic.BasicTreeUI;
import javax.swing.text.Position;
import javax.swing.tree.TreePath;

public class SwingTreeSearch {
    static class UI extends BasicTreeUI {
        KeyListener keys() { return new KeyHandler(); }
    }
    static class Tree extends JTree {
        public String convertValueToText(Object value, boolean selected, boolean expanded,
                boolean leaf, int row, boolean focus) {
            if (row == 3) return "blueberry";
            return String.valueOf(value);
        }
    }
    static void find(JTree t, String s, int row, Position.Bias bias) {
        try {
            TreePath result = t.getNextMatch(s, row, bias);
            System.out.println(t.getRowForPath(result) + "/" + result);
        } catch (IllegalArgumentException expected) {
            System.out.println("invalid");
        }
    }
    public static void main(String[] args) {
        Tree tree = new Tree();
        UI ui = new UI();
        tree.setUI(ui);
        tree.expandRow(1);
        find(tree, "B", 0, Position.Bias.Forward);
        find(tree, "blu", 4, Position.Bias.Backward);
        find(tree, "BLUEBER", 4, Position.Bias.Forward);
        find(tree, "J", 1, Position.Bias.Backward);
        find(tree, "not found", 2, Position.Bias.Forward);
        find(tree, "colors", 1, Position.Bias.Forward);
        find(tree, "", 2, Position.Bias.Forward);
        find(tree, null, 0, Position.Bias.Forward);
        find(tree, "", -1, Position.Bias.Forward);
        find(tree, "", tree.getRowCount(), Position.Bias.Forward);
        KeyListener keys = ui.keys();
        keys.keyPressed(new KeyEvent(tree, KeyEvent.KEY_PRESSED, 2000L, 0, KeyEvent.VK_ESCAPE, KeyEvent.CHAR_UNDEFINED));
        keys.keyTyped(new KeyEvent(tree, KeyEvent.KEY_TYPED, 2050L, 0, KeyEvent.VK_UNDEFINED, 'b'));
        System.out.println(tree.isSelectionEmpty() + "/" + tree.getKeyListeners().length);
        tree.setUI(null);
        System.out.println(tree.getKeyListeners().length);
    }
}
