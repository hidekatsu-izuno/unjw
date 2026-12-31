import javax.swing.event.*;
import javax.swing.tree.TreePath;

public class SwingEventStrings {
    static class Data extends ListDataEvent {
        Data() { super("source", 10, 7, -1); }
    }
    static class Source {
        public String toString() { return "test-source"; }
    }
    static class Tree extends TreeModelEvent {
        Tree(TreePath path, int[] indices, Object[] children) {
            super("source", path, indices, children);
        }
        public int hashCode() { return 2026; }
    }
    public static void main(String[] args) {
        Object data = new Data();
        System.out.println((data instanceof ListDataEvent) + "/" + (data instanceof ListSelectionEvent));
        System.out.println(data);
        System.out.println(new ListSelectionEvent(new Source(), 8, 3, true));
        System.out.println(new Tree(null, null, null));
        System.out.println(new Tree(new TreePath("root"), new int[]{1, 9}, new Object[]{new Source(), null}));
        System.out.println(new Tree(null, new int[0], new Object[0]));
        String chars = new ListSelectionEvent("\uD800", 0, 2, false).toString();
        System.out.println(chars.indexOf(0xd800));
    }
}
