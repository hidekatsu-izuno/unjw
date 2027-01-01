import javax.swing.text.*;

public class SwingStyledDocument {
    static void show(StyledDocument d) throws Exception {
        Element root = d.getDefaultRootElement();
        System.out.println(root.getName() + "/" + root.getElementCount() + "/" + root.getEndOffset());
        for (int i = 0; i < root.getElementCount(); i++) {
            Element p = root.getElement(i);
            System.out.println(p.getName() + "/" + p.getStartOffset() + "/" + p.getEndOffset()
                    + "/" + StyleConstants.getAlignment(p.getAttributes()));
            for (int j = 0; j < p.getElementCount(); j++) {
                Element r = p.getElement(j);
                System.out.println(r.getName() + "/" + r.getStartOffset() + "/" + r.getEndOffset()
                    + "/" + StyleConstants.isBold(r.getAttributes()) + "/" + StyleConstants.isItalic(r.getAttributes()));
            }
        }
    }
    public static void main(String[] args) throws Exception {
        StyleContext context = new StyleContext();
        DefaultStyledDocument d = new DefaultStyledDocument(context);
        System.out.println(d.getLogicalStyle(0) == context.getStyle("default"));
        show(d);
        d.insertString(0, "one\ntwo", null);
        show(d);
        SimpleAttributeSet a = new SimpleAttributeSet();
        StyleConstants.setBold(a, true);
        d.setCharacterAttributes(1, 4, a, false);
        a.removeAttributes(a);
        StyleConstants.setAlignment(a, StyleConstants.ALIGN_CENTER);
        d.setParagraphAttributes(4, 0, a, false);
        Style s = d.addStyle("body", d.getStyle("default"));
        StyleConstants.setItalic(s, true);
        d.setLogicalStyle(4, s);
        System.out.println(d.getLogicalStyle(6).getName());
        show(d);
        System.out.println(d.getCharacterElement(2).getStartOffset());
        d.remove(2, 3);
        show(d);
    }
}
