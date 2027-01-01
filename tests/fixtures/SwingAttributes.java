import java.awt.Color;
import java.util.Collections;
import javax.swing.text.*;

public class SwingAttributes {
    public static void main(String[] args) {
        SimpleAttributeSet a = new SimpleAttributeSet();
        AttributeSet empty = SimpleAttributeSet.EMPTY;
        System.out.println(a.isEmpty() + "/" + a.equals(empty) + "/" + empty.equals(a)
                + "/" + (empty.copyAttributes() == empty) + "/" + empty.getAttributeNames().hasMoreElements());
        System.out.println((StyleConstants.NameAttribute == AttributeSet.NameAttribute)
                + "/" + (StyleConstants.ResolveAttribute == AttributeSet.ResolveAttribute)
                + "/" + (StyleConstants.Family == StyleConstants.FontFamily)
                + "/" + (StyleConstants.Size == StyleConstants.FontSize)
                + "/" + (StyleConstants.Bold instanceof AttributeSet.FontAttribute)
                + "/" + (StyleConstants.Foreground instanceof AttributeSet.CharacterAttribute));
        System.out.println(StyleConstants.getFontFamily(a) + "/" + StyleConstants.getFontSize(a)
                + "/" + StyleConstants.isBold(a) + "/" + StyleConstants.getBackground(a).getRGB()
                + "/" + StyleConstants.getLineSpacing(a));
        StyleConstants.setBold(a, true);
        StyleConstants.setFontFamily(a, "Mono");
        StyleConstants.setFontSize(a, 16);
        StyleConstants.setAlignment(a, StyleConstants.ALIGN_RIGHT);
        StyleConstants.setLeftIndent(a, 2.5f);
        System.out.println(a);
        SimpleAttributeSet b = new SimpleAttributeSet(a);
        System.out.println(a.isEqual(b) + "/" + b.containsAttributes(a) + "/" + (a.hashCode() == b.hashCode()));
        b.removeAttributes(Collections.enumeration(Collections.singleton(StyleConstants.FontFamily)));
        StyleConstants.setFontSize(b, 24);
        a.removeAttributes(b);
        System.out.println(a + "/" + b);
        SimpleAttributeSet c = (SimpleAttributeSet)a.copyAttributes();
        c.setResolveParent(b);
        System.out.println(c + "/" + (c.getResolveParent() == b) + "/" + c.isDefined(StyleConstants.Bold)
                + "/" + StyleConstants.isBold(c) + "/" + StyleConstants.getLeftIndent(c)
                + "/" + StyleConstants.getFontSize(c) + "/" + StyleConstants.getFontFamily(c));
        b.addAttribute("key", null);
        System.out.println(c.containsAttribute("key", null) + "/" + c.containsAttribute("other", null));
        StyleConstants.setForeground(c, Color.red);
        System.out.println(StyleConstants.getForeground(c).getRGB() + "/" + a.getAttributeCount());
        c.removeAttributes(c);
        System.out.println(c.isEmpty() + "/" + (c.getResolveParent() == null) + "/" + a);
    }
}
