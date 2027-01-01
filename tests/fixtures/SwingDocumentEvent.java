import javax.swing.event.*;
import javax.swing.text.*;
import javax.swing.undo.*;

public class SwingDocumentEvent {
    public static void main(String[] args) throws Exception {
        PlainDocument d = new PlainDocument();
        Element root = d.getDefaultRootElement();
        AbstractDocument.DefaultDocumentEvent e = d.new DefaultDocumentEvent(0,1,DocumentEvent.EventType.INSERT);
        System.out.println(e.toString() + "/" + e.isInProgress());
        Element[] empty = new Element[0];
        AbstractDocument.ElementEdit first = new AbstractDocument.ElementEdit(root,0,empty,empty);
        System.out.println(e.addEdit(first) + "/" + (e.getChange(root) == first));
        for(int i = 0; i < 11; ++i) e.addEdit(new AbstractUndoableEdit(){});
        AbstractDocument.ElementEdit last = new AbstractDocument.ElementEdit(root,0,empty,empty);
        e.addEdit(last);
        System.out.println(e.getChange(root) == last);
        e.end();
        System.out.println(e.addEdit(first) + "/" + e.isInProgress());
    }
}
