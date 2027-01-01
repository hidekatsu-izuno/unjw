import javax.swing.event.*;
import javax.swing.text.*;
import javax.swing.text.html.*;
import javax.swing.undo.UndoManager;

public class SwingHtmlHooks {
    static class Doc extends HTMLDocument {
        Element make(HTML.Tag tag) {
            SimpleAttributeSet attrs = new SimpleAttributeSet();
            attrs.addAttribute(StyleConstants.NameAttribute, tag);
            attrs.addAttribute(HTML.Attribute.SRC, "abc");
            attrs.addAttribute(HTML.Attribute.ENDTAG, "true");
            attrs.addAttribute(HTML.Attribute.COMMENT, "text");
            writeLock();
            try {
                return createLeafElement(createBranchElement(null, attrs), attrs, 0, 1);
            } finally {
                writeUnlock();
            }
        }
        Element root() { return createDefaultRoot(); }
    }

    static class Kit extends HTMLEditorKit {
        void inspect(Element element) {
            MutableAttributeSet set = getInputAttributes();
            set.addAttribute("old", "discard");
            createInputAttributes(element, set);
            System.out.println(element.getName() + "/" + element.getParentElement().getName()
                    + " " + set.getAttribute(StyleConstants.NameAttribute)
                    + " " + set.isDefined(HTML.Attribute.SRC)
                    + " " + set.isDefined(HTML.Attribute.ENDTAG)
                    + " " + set.isDefined(HTML.Attribute.COMMENT)
                    + " " + set.isDefined("old"));
        }
    }

    public static void main(String[] args) {
        Doc doc = new Doc();
        Kit kit = new Kit();
        for (HTML.Tag tag : new HTML.Tag[]{HTML.Tag.IMG, HTML.Tag.HR, HTML.Tag.BR,
                HTML.Tag.COMMENT, HTML.Tag.INPUT, new HTML.UnknownTag("extra"), HTML.Tag.B}) {
            kit.inspect(doc.make(tag));
        }
        Kit clone = (Kit)kit.clone();
        System.out.println(kit.getInputAttributes() == clone.getInputAttributes());
        for (Element e = doc.root(); e != null; e = e.isLeaf() ? null : e.getElement(0)) {
            System.out.println(e.getName() + " " + e.getStartOffset() + " " + e.getEndOffset());
        }
        UndoManager undo = new UndoManager();
        doc.addUndoableEditListener(undo);
        doc.addDocumentListener(new DocumentListener() {
            public void insertUpdate(DocumentEvent e) {}
            public void removeUpdate(DocumentEvent e) {}
            public void changedUpdate(DocumentEvent e) {
                System.out.println("change " + e.getOffset() + " " + e.getLength());
            }
        });
        SimpleAttributeSet attr = new SimpleAttributeSet();
        attr.addAttribute("custom", "abc");
        doc.setParagraphAttributes(0, 0, attr, false);
        System.out.println(doc.getParagraphElement(0).getAttributes().getAttribute("custom"));
        undo.undo();
        System.out.println(doc.getParagraphElement(0).getAttributes().getAttribute("custom"));
    }
}
