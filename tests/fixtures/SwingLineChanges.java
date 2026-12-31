import javax.swing.event.*;
import javax.swing.text.*;
import javax.swing.undo.UndoManager;

public class SwingLineChanges implements DocumentListener {
    DocumentEvent.ElementChange first;
    public void changedUpdate(DocumentEvent e) { throw new AssertionError(); }
    public void insertUpdate(DocumentEvent e) { show(e); }
    public void removeUpdate(DocumentEvent e) { show(e); }
    void show(DocumentEvent e) {
        Element root=e.getDocument().getDefaultRootElement();
        DocumentEvent.ElementChange change=e.getChange(root);
        System.out.print(e.getType()+" "+root.getElementCount()+" ");
        if (change==null) {
            System.out.println("no change");
            return;
        }
        if(first==null)first=change;
        System.out.println(change.getIndex()+"/"+change.getChildrenRemoved().length+"/"+
            change.getChildrenAdded().length+" "+(change.getElement()==root)+" "+
            (change==e.getChange(root))+" "+(e.getChange(root.getElement(0))==null));
        int i=change.getIndex();
        for(Element leaf:change.getChildrenAdded()) {
            System.out.println((root.getElement(i++)==leaf)+" "+leaf.getStartOffset()+"/"+leaf.getEndOffset());
        }
        for(Element leaf:change.getChildrenRemoved())
            System.out.println("removed "+(leaf.getParentElement()==root));
    }
    public static void main(String[] args) throws Exception {
        PlainDocument doc = new PlainDocument();
        SwingLineChanges changes = new SwingLineChanges();
        UndoManager undo = new UndoManager();
        doc.addDocumentListener(changes);
        doc.addUndoableEditListener(undo);
        doc.insertString(0,"a\nb\nc",null);
        doc.insertString(1,"xyz",null);
        doc.insertString(5,"z",null);
        doc.remove(2,5);
        undo.undo();
        undo.redo();
        doc.insertString(1,"\n\n",null);
        doc.remove(0,doc.getLength());
        System.out.println(changes.first.getChildrenAdded().length);
    }
}
