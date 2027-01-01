import javax.swing.text.*;

public class SwingPlainHooks extends PlainDocument {
    int branches, leaves;
    protected AbstractElement createDefaultRoot() {
        AbstractElement r = super.createDefaultRoot();
        System.out.println("root " + r.getElementCount() + "/" + r.getEndOffset());
        return r;
    }
    protected Element createBranchElement(Element parent, AttributeSet a) {
        branches++;
        return super.createBranchElement(parent,a);
    }
    protected Element createLeafElement(Element parent, AttributeSet a, int start, int end) {
        leaves++;
        return super.createLeafElement(parent,a,start,end);
    }
    void report(DefaultDocumentEvent e) {
        Element r = getDefaultRootElement();
        System.out.println(getLength() + ":" + r.getElementCount() + ":" + (e.getChange(r) != null));
    }
    protected void insertUpdate(DefaultDocumentEvent e, AttributeSet a) {
        report(e);
        super.insertUpdate(e,a);
        report(e);
    }
    protected void removeUpdate(DefaultDocumentEvent e) {
        report(e);
        super.removeUpdate(e);
        report(e);
    }
    protected void postRemoveUpdate(DefaultDocumentEvent e) {
        super.postRemoveUpdate(e);
        report(e);
    }
    public static void main(String[] args) throws Exception {
        SwingPlainHooks d = new SwingPlainHooks();
        d.insertString(0,"a\nb\nc",null);
        System.out.println(d.branches + "/" + d.leaves);
        d.remove(1,3);
        System.out.println(d.getText(0,d.getLength()) + "/" + d.getParagraphElement(1).getEndOffset());
        d.insertString(1,"あ",null);
        System.out.println(d.getProperty("multiByte"));
    }
}
