import javax.swing.text.*;

public class SwingStyledHooks extends DefaultStyledDocument {
    protected void insertUpdate(DefaultDocumentEvent e, AttributeSet attr) {
        System.out.println("insert " + e.getOffset() + "/" + e.getLength() + "/" + getLength());
        super.insertUpdate(e,attr);
        System.out.println(getDefaultRootElement().getElementCount());
    }
    protected void removeUpdate(DefaultDocumentEvent e) {
        System.out.println("remove " + e.getOffset() + "/" + e.getLength() + "/" + getLength());
        super.removeUpdate(e);
    }
    public static void main(String[] args) throws Exception {
        SwingStyledHooks d = new SwingStyledHooks();
        SimpleAttributeSet attr = new SimpleAttributeSet();
        StyleConstants.setItalic(attr,true);
        d.insertString(0,"abc\ndef",attr);
        d.remove(2,3);
        System.out.println(d.getText(0,d.getLength()) + "/" + d.getDefaultRootElement().getElementCount()
            + "/" + StyleConstants.isItalic(d.getCharacterElement(2).getAttributes()));
    }
}
