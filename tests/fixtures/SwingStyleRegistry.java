import javax.swing.text.*;
import javax.swing.text.html.*;

public class SwingStyleRegistry {
    static class Key {
        public String toString() { return "custom"; }
    }
    static void check(Object key) {
        Object label = StyleContext.getStaticAttributeKey(key);
        System.out.println(label + "/" + (StyleContext.getStaticAttribute(label) == key));
    }
    public static void main(String[] args) {
        check(StyleConstants.Bold);
        check(StyleConstants.FontFamily);
        check(StyleConstants.BidiLevel);
        check(StyleConstants.Alignment);
        System.out.println(StyleContext.getStaticAttribute(null));
        Key key = new Key();
        check(key);
        StyleContext.registerStaticAttributeKey(key);
        check(key);
        HTML.getTag("p");
        check(HTML.Tag.P);
        check(HTML.Attribute.ID);
    }
}
