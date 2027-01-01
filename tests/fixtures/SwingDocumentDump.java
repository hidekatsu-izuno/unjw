import javax.swing.text.*;
public class SwingDocumentDump {
    public static void main(String[] args) throws Exception {
        PlainDocument d = new PlainDocument();
        d.insertString(0,"Test\n0123456789012345678901234567890123456789!",null);
        d.dump(System.out);
        ((AbstractDocument.AbstractElement)d.getParagraphElement(1)).dump(System.out,2);
    }
}
