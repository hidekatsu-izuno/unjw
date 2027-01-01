import javax.swing.text.*;
import javax.swing.text.html.*;

public class SwingHtmlLookup {
    static final class Node implements Element {
        final SimpleAttributeSet attrs = new SimpleAttributeSet();
        final Node[] children;
        Node parent;
        Node(Node... children) {
            this.children = children;
            for (Node child : children) child.parent = this;
        }
        public Element getParentElement() { return parent; }
        public AttributeSet getAttributes() { return attrs; }
        public Document getDocument() { return null; }
        public String getName() { return isLeaf() ? "content" : "paragraph"; }
        public int getStartOffset() { return 0; }
        public int getEndOffset() { return 1; }
        public int getElementIndex(int offset) { return 0; }
        public int getElementCount() { return children.length; }
        public Element getElement(int i) { return children[i]; }
        public boolean isLeaf() { return children.length == 0; }
    }
    static final class Doc extends HTMLDocument {
        Node root;
        public Element getDefaultRootElement() {
            return root == null ? super.getDefaultRootElement() : root;
        }
    }
    public static void main(String[] args) {
        Doc doc = new Doc();
        Node first = new Node(), second = new Node(), branch = new Node(first);
        doc.root = new Node(branch, second);
        branch.attrs.addAttribute(HTML.Attribute.ID, "box");
        second.attrs.addAttribute(HTML.Attribute.ID, "link");
        first.attrs.setResolveParent(branch.attrs);
        SimpleAttributeSet link = new SimpleAttributeSet();
        link.addAttribute(HTML.Attribute.ID, "link");
        link.addAttribute(HTML.Attribute.HREF, "#box");
        first.attrs.addAttribute(HTML.Tag.A, link);
        System.out.println(doc.getElement("box") == branch);
        System.out.println(doc.getElement("link") == first);
        System.out.println(doc.getElement(branch, HTML.Attribute.HREF, "#box") == first);
        System.out.println(doc.getElement(second, HTML.Attribute.ID, "link") == second);
        System.out.println(doc.getElement(first, HTML.Attribute.ID, "box") == null);
        System.out.println(doc.getElement(null) == null && doc.getElement("missing") == null);
        branch.attrs.addAttribute(HTML.Tag.A, link);
        System.out.println(doc.getElement("link") == first);
        StyleSheet sheet = doc.getStyleSheet();
        branch.attrs.addAttribute(StyleConstants.NameAttribute, HTML.Tag.DIV);
        sheet.addRule("div#box a#link { color: #123456 }");
        Style resolved = sheet.getRule(HTML.Tag.A, first);
        System.out.println(sheet.getForeground(resolved).getRGB());
        System.out.println(sheet.getRule(null, first) == null);
        StyleSheet extra = new StyleSheet();
        extra.addRule("a { color: blue; font-weight: bold }");
        sheet.addStyleSheet(extra);
        System.out.println(sheet.getForeground(resolved).getRGB() + "/" + resolved.getAttribute(CSS.Attribute.FONT_WEIGHT));
        sheet.removeStyleSheet(extra);
        System.out.println(resolved.getAttribute(CSS.Attribute.FONT_WEIGHT) == null);
        first.attrs.removeAttribute(HTML.Tag.A);
        first.attrs.addAttribute("not-a-tag", link);
        System.out.println(doc.getElement("link") == second);
    }
}
