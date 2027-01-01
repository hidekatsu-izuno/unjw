import javax.accessibility.*;
import javax.swing.JEditorPane;
import javax.swing.text.html.HTMLEditorKit;

public class SwingHtmlNodes {
    public static void main(String[] args) {
        JEditorPane pane = new JEditorPane();
        HTMLEditorKit kit = new HTMLEditorKit();
        pane.setEditorKit(kit);
        pane.setText("<html><body><p>hello<img alt='sample' width='23' height='17'>world</p></body></html>");
        pane.setSize(220, 100);
        // Lay out the paragraph in this headless pane. The accessible icon
        // looks up its ImageView in the laid-out row to read the alt text.
        pane.getPreferredSize();
        AccessibleContext root = kit.getAccessibleContext();
        boolean hasText = false;
        int iconCount = 0;
        for (int i = 0; i < root.getAccessibleChildrenCount(); i++) {
            AccessibleContext ctx = root.getAccessibleChild(i).getAccessibleContext();
            if (ctx.getAccessibleRole() == AccessibleRole.ICON) {
                iconCount++;
                AccessibleIcon[] icons = ctx.getAccessibleIcon();
                System.out.println(icons.length + " " + icons[0].getAccessibleIconWidth()
                        + " " + icons[0].getAccessibleIconHeight());
                if (!"sample".equals(ctx.getAccessibleName())
                        || !"sample".equals(icons[0].getAccessibleIconDescription())) {
                    throw new AssertionError("missing image alt text");
                }
                icons[0].setAccessibleIconDescription("another");
                System.out.println(ctx.getAccessibleName() + " " + icons[0].getAccessibleIconDescription());
            } else if (ctx.getAccessibleRole() == AccessibleRole.TEXT) {
                AccessibleText text = ctx.getAccessibleText();
                if (!hasText && text.getCharCount() == 5) {
                    hasText = true;
                    System.out.println(text.getAtIndex(AccessibleText.CHARACTER, 1));
                }
            }
        }
        if (iconCount != 1) throw new AssertionError("expected one accessible image");
        System.out.println(hasText);
    }
}
