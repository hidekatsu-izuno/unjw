import javax.swing.text.*;
import javax.swing.text.html.*;

public class SwingHtmlViews {
    static class Node extends SimpleAttributeSet implements Element {
        final HTMLDocument doc;
        Node(HTMLDocument doc, HTML.Tag tag) {
            this.doc = doc;
            addAttribute(StyleConstants.NameAttribute, tag);
        }
        public Document getDocument() { return doc; }
        public Element getParentElement() { return null; }
        public String getName() { return getAttribute(StyleConstants.NameAttribute).toString(); }
        public AttributeSet getAttributes() { return this; }
        public int getStartOffset() { return 0; }
        public int getEndOffset() { return 1; }
        public int getElementIndex(int p) { return -1; }
        public int getElementCount() { return 0; }
        public Element getElement(int i) { return null; }
        public boolean isLeaf() { return true; }
    }
    public static void main(String[] args) throws Exception {
        HTMLEditorKit kit = new HTMLEditorKit();
        ViewFactory factory = kit.getViewFactory();
        HTMLDocument doc = (HTMLDocument)kit.createDefaultDocument();
        System.out.println((factory instanceof HTMLEditorKit.HTMLFactory) + "/" + (factory == kit.getViewFactory()));
        for (HTML.Tag tag : new HTML.Tag[]{HTML.Tag.HTML,HTML.Tag.BODY,HTML.Tag.HEAD,HTML.Tag.P,
                HTML.Tag.UL,HTML.Tag.DIV,HTML.Tag.CONTENT,HTML.Tag.BR,HTML.Tag.HR,
                HTML.Tag.COMMENT,HTML.Tag.TITLE,new HTML.UnknownTag("custom"),
                HTML.Tag.TABLE,HTML.Tag.INPUT,HTML.Tag.OBJECT,HTML.Tag.IMG}) {
            Node node = new Node(doc, tag);
            node.addAttribute(HTML.Attribute.ALT, "sample");
            View v = factory.create(node);
            System.out.println(tag + " " + v.getClass().getName() + " " + (v.getElement() == node));
            if (v instanceof BoxView) System.out.println(((BoxView)v).getAxis());
            if (tag == HTML.Tag.BR || tag == HTML.Tag.HR)
                System.out.println(v.getBreakWeight(View.X_AXIS,0,50));
            if (tag == HTML.Tag.COMMENT || tag == HTML.Tag.TITLE || tag instanceof HTML.UnknownTag)
                System.out.println(v.isVisible() + "/" + v.getPreferredSpan(View.X_AXIS) + "/" + v.getAlignment(View.Y_AXIS));
            if (v instanceof ImageView) {
                ImageView image = (ImageView)v;
                System.out.println(image.getAltText() + "/" + image.getLoadsSynchronously() + "/" + image.getImageURL());
                image.setLoadsSynchronously(true);
                System.out.println(image.getLoadsSynchronously());
            }
        }
    }
}
