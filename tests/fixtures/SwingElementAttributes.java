import javax.swing.text.*;
import javax.swing.tree.TreeNode;

public class SwingElementAttributes extends PlainDocument {
    void change(MutableAttributeSet attrs) {
        writeLock();
        try {
            writeLock();
            try { attrs.addAttribute("key", "value"); }
            finally { writeUnlock(); }
            System.out.println(getCurrentWriter() == Thread.currentThread());
        } finally { writeUnlock(); }
    }
    boolean free() { return getCurrentWriter() == null; }
    public static void main(String[] args) throws Exception {
        SwingElementAttributes doc = new SwingElementAttributes();
        doc.insertString(0, "abc\ndef", null);
        Element root = doc.getDefaultRootElement(), line = root.getElement(1);
        TreeNode branch = (TreeNode)root, leaf = (TreeNode)line;
        System.out.println(branch.getChildCount() + "/" + branch.getIndex(leaf) + "/"
            + (leaf.getParent() == branch) + "/" + branch.getAllowsChildren() + "/" + leaf.getAllowsChildren());
        System.out.println((branch.children().nextElement() == branch.getChildAt(0)) + "/" + (leaf.children() == null));
        MutableAttributeSet attrs = (MutableAttributeSet)root.getAttributes();
        System.out.println((attrs == root) + "/" + (line.getAttributes().getResolveParent() == attrs));
        try { attrs.addAttribute("key", "value"); } catch (Error e) { System.out.println(e.getMessage()); }
        doc.change(attrs);
        System.out.println(doc.free() + "/" + line.getAttributes().getAttribute("key")
            + "/" + line.getAttributes().isDefined("key"));
        doc.addDocumentListener(new javax.swing.event.DocumentListener() {
            public void insertUpdate(javax.swing.event.DocumentEvent event) {
                try { doc.remove(0,1); }
                catch (IllegalStateException e) { System.out.println(e.getMessage()); }
                catch (BadLocationException e) { throw new AssertionError(e); }
            }
            public void removeUpdate(javax.swing.event.DocumentEvent event) {}
            public void changedUpdate(javax.swing.event.DocumentEvent event) {}
        });
        doc.insertString(1, "!", null);
        doc.setDocumentFilter(new DocumentFilter() {
            public void remove(FilterBypass bypass, int off, int len) throws BadLocationException {
                System.out.println("filter/" + doc.free());
                throw new BadLocationException("stop", off);
            }
        });
        try { doc.remove(0,1); } catch (BadLocationException e) { System.out.println(e.getMessage() + "/" + doc.free()); }
        try { doc.render(() -> { throw new IllegalStateException("render"); }); }
        catch (IllegalStateException e) { System.out.println(e.getMessage()); }
        try { doc.readUnlock(); } catch (Error e) { System.out.println(e.getMessage()); }
    }
}
