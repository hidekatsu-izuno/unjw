import java.awt.Font;
import javax.swing.text.*;

public class SwingStyleContext {
    public static void main(String[] args) {
        StyleContext context = new StyleContext();
        Style root = context.getStyle(StyleContext.DEFAULT_STYLE);
        System.out.println(root.getName() + "/" + context.getStyleNames().nextElement()
                + "/" + (context.getEmptySet() == SimpleAttributeSet.EMPTY));
        context.addChangeListener(e -> System.out.println("styles"));
        StyleConstants.setBold(root, true);
        Style local = context.addStyle("local", root);
        local.addChangeListener(e -> System.out.println("local/" + (e.getSource() == local)));
        StyleConstants.setItalic(local, true);
        StyleConstants.setFontSize(local, 15);
        System.out.println((local == context.getStyle("local")) + "/" + local.getName() + "/"
                + local.getAttributeCount() + "/" + StyleConstants.isBold(local));
        Font font = context.getFont(local);
        System.out.println(font.getStyle() + "/" + font.getSize() + "/" + (font == context.getFont(local)));
        AttributeSet snapshot = local.copyAttributes();
        local.setResolveParent(null);
        System.out.println(StyleConstants.isBold(local) + "/" + StyleConstants.isBold(snapshot));
        context.removeStyle("local");
        System.out.println(context.getStyle("local") == null);
        AttributeSet a = context.addAttribute(context.getEmptySet(), "a", "first");
        AttributeSet b = context.addAttribute(context.getEmptySet(), "a", "first");
        System.out.println(a + "/" + (a == b) + "/" + (a == a.copyAttributes()));
        for (int i = 0; i < 9; i++) a = context.addAttribute(a, i, i);
        System.out.println(a.getAttributeCount() + "/" + (a instanceof MutableAttributeSet));
    }
}
