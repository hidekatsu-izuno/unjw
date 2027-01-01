import javax.swing.text.*;
import javax.swing.text.html.*;

public class SwingHtmlTable {
    static class Node extends SimpleAttributeSet implements Element {
        final HTMLDocument document;
        final Element parent;
        Node(HTMLDocument document, HTML.Tag tag, Element parent) {
            this.document = document;
            this.parent = parent;
            addAttribute(StyleConstants.NameAttribute, tag);
        }
        public Document getDocument() { return document; }
        public Element getParentElement() { return parent; }
        public String getName() { return getAttribute(StyleConstants.NameAttribute).toString(); }
        public AttributeSet getAttributes() { return this; }
        public int getStartOffset() { return 0; }
        public int getEndOffset() { return 1; }
        public int getElementIndex(int offset) { return -1; }
        public int getElementCount() { return 0; }
        public Element getElement(int i) { return null; }
        public boolean isLeaf() { return false; }
    }

    public static void main(String[] args) {
        HTMLEditorKit kit = new HTMLEditorKit();
        HTMLDocument doc = (HTMLDocument)kit.createDefaultDocument();
        Node table = new Node(doc, HTML.Tag.TABLE, null);
        Node row = new Node(doc, HTML.Tag.TR, table);
        View outer = kit.getViewFactory().create(table);
        ViewFactory factory = outer.getViewFactory();
        System.out.println((factory == outer) + "/" + ((BoxView)outer).getAxis());
        View rv = factory.create(row);
        System.out.println(rv.getClass().getName() + "/" + ((BoxView)rv).getAxis()
                + "/" + rv.getResizeWeight(View.Y_AXIS));
        for (HTML.Tag kind : new HTML.Tag[]{HTML.Tag.TD, HTML.Tag.TH, HTML.Tag.CAPTION}) {
            Node node = new Node(doc, kind, kind == HTML.Tag.CAPTION ? table : row);
            View cell = factory.create(node);
            System.out.println(kind + "/" + cell.getClass().getName() + "/"
                + (cell.getElement() == node) + "/" + ((BoxView)cell).getAxis());
        }
        System.out.println(factory.create(new Node(doc, HTML.Tag.P, table)) == null);
    }
}
