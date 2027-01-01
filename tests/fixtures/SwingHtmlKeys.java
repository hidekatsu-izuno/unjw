import javax.swing.text.SimpleAttributeSet;
import javax.swing.text.html.HTML;
import javax.swing.text.html.HTML.Attribute;
import javax.swing.text.html.HTML.Tag;
import javax.swing.text.html.HTML.UnknownTag;

public class SwingHtmlKeys {
    static class CustomTag extends Tag {
        CustomTag(String name) { super(name, true, false); }
    }
    public static void main(String[] args) {
        Tag[] tags = HTML.getAllTags();
        Attribute[] attributes = HTML.getAllAttributeKeys();
        System.out.println(tags.length + "/" + attributes.length + "/" + HTML.NULL_ATTRIBUTE_VALUE);
        for (Tag tag : tags) {
            if (HTML.getTag(tag.toString()) != tag) throw new AssertionError(tag);
            System.out.print(tag + ":" + (tag.isBlock() ? "B" : "-")
                + (tag.breaksFlow() ? "F" : "-") + (tag.isPreformatted() ? "P" : "-") + " ");
        }
        System.out.println();
        for (Attribute attr : attributes) {
            if (HTML.getAttributeKey(attr.toString()) != attr) throw new AssertionError(attr);
            System.out.print(attr + " ");
        }
        System.out.println();
        tags[0] = null;
        attributes[0] = null;
        System.out.println((HTML.getAllTags()[0] == Tag.A) + "/" + (HTML.getAllAttributeKeys()[0] == Attribute.FACE));
        System.out.println(HTML.getTag("PRE") + "/" + HTML.getTag("content") + "/"
            + HTML.getAttributeKey("http-equiv") + "/" + HTML.getAttributeKey("HTTPEQUIV"));
        System.out.println(Tag.IMPLIED + "/" + Tag.COMMENT + "/" + Tag.CONTENT);
        UnknownTag x = new UnknownTag("pre");
        System.out.println(x.equals(new UnknownTag("pre")) + "/" + x.equals(Tag.PRE)
            + "/" + (x.hashCode() == "pre".hashCode()) + "/" + x.isPreformatted());
        Tag custom = new CustomTag("pre");
        System.out.println(custom.breaksFlow() + "/" + custom.isPreformatted() + "/" + custom.isBlock());
        SimpleAttributeSet s = new SimpleAttributeSet();
        for (String value : new String[]{"-12", "oops", "88%"}) {
            s.addAttribute(Attribute.WIDTH, value);
            System.out.println(HTML.getIntegerAttributeValue(s,Attribute.WIDTH,75));
        }
        System.out.println(HTML.getIntegerAttributeValue(s,Attribute.HEIGHT,-3));
        try { HTML.getTag(null); } catch (NullPointerException ex) { System.out.println("null"); }
    }
}
