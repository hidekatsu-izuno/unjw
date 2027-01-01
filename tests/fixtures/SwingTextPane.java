import javax.swing.*;
import javax.swing.text.*;
public class SwingTextPane {
    public static void main(String[] args) throws Exception {
        JEditorPane p = new JEditorPane("text/plain","a\r\nb");
        System.out.println(p.getUIClassID() + "/" + p.getContentType() + "/" + p.getDocument().getLength());
        System.out.println(p.getText().replace("\r","R").replace("\n","N"));
        JTextPane t = new JTextPane();
        System.out.println(t.getUIClassID()+"/"+t.getContentType()+"/"+t.getEditorKit().getClass().getName());
        try { t.setDocument(new PlainDocument()); } catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
        try { t.setEditorKit(new DefaultEditorKit()); } catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
        StyledDocument doc=new DefaultStyledDocument();
        t.setStyledDocument(doc);
        t.setText("abc\ndef");
        System.out.println((doc==t.getDocument())+"/"+t.getText());
        SimpleAttributeSet attrs=new SimpleAttributeSet();
        StyleConstants.setBold(attrs,true);
        t.select(1,3);
        t.setCharacterAttributes(attrs,true);
        System.out.println(StyleConstants.isBold(doc.getCharacterElement(1).getAttributes()));
        t.setCaretPosition(5);
        attrs.removeAttributes(attrs);
        StyleConstants.setItalic(attrs,true);
        t.setCharacterAttributes(attrs,true);
        System.out.println(StyleConstants.isItalic(t.getInputAttributes()));
        t.replaceSelection("X");
        System.out.println(t.getText()+"/"+StyleConstants.isItalic(doc.getCharacterElement(5).getAttributes()));
        Style s=t.addStyle("body",t.getStyle("default"));
        t.setLogicalStyle(s);
        System.out.println(t.getLogicalStyle().getName());
        t.removeStyle("body");
        System.out.println(t.getStyle("body"));
    }
}
