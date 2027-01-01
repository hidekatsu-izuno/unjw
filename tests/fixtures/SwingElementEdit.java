import javax.swing.text.*;
import javax.swing.text.AbstractDocument.*;

public class SwingElementEdit {
    public static void main(String[] args) throws Exception {
        PlainDocument doc = new PlainDocument();
        doc.insertString(0, "abcdef", null);
        BranchElement root = doc.new BranchElement(null, null);
        Element[] before = { doc.new LeafElement(root, null, 1, 5) };
        Element[] after = { doc.new LeafElement(root, null, 1, 3), doc.new LeafElement(root, null, 3, 5) };
        root.replace(0, 0, after);
        ElementEdit edit = new ElementEdit(root, 0, before, after);
        System.out.print(root);
        System.out.print(after[0]);
        System.out.println(root.getElementCount() + "/" + (root.positionToElement(3) == after[1])
            + "/" + root.positionToElement(5));
        edit.undo();
        System.out.println(root.getElementCount() + "/" + (root.getElement(0) == before[0])
            + "/" + (edit.getChildrenAdded() == before) + "/" + edit.canRedo());
        edit.redo();
        System.out.println(root.getElementCount() + "/" + (root.getElement(1) == after[1])
            + "/" + (edit.getChildrenRemoved() == before) + "/" + edit.canUndo());
    }
}
