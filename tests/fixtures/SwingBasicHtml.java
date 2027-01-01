import java.awt.Font;
import javax.swing.JLabel;
import javax.swing.plaf.basic.BasicHTML;
import javax.swing.text.View;
import javax.accessibility.AccessibleContext;

public class SwingBasicHtml {
    static void print(JLabel c) {
        View view = (View)c.getClientProperty(BasicHTML.propertyKey);
        System.out.println((view != null) + ":" + c.getClientProperty(AccessibleContext.ACCESSIBLE_NAME_PROPERTY));
    }
    public static void main(String[] args) {
        String html = "<html><b>hello</b> world</html>";
        for (String s : new String[]{null, "", "html", "<hTML>", "<html a>", " <html>", html}) {
            System.out.println(BasicHTML.isHTMLString(s));
        }
        JLabel label = new JLabel("host");
        label.setFont(new Font("Dialog", Font.PLAIN, 12));
        System.out.println(BasicHTML.getHTMLBaseline(null, 40, 20));
        try { BasicHTML.getHTMLBaseline(null, -1, 20); }
        catch (IllegalArgumentException e) { System.out.println("negative"); }
        BasicHTML.updateRenderer(label, html);
        View view = (View)label.getClientProperty(BasicHTML.propertyKey);
        print(label);
        System.out.println(view.getViewCount() + ":" + (view.getContainer() == label) + ":" + (view.getView(0).getParent() == view));
        view.setSize(123, 50);
        System.out.println(view.getPreferredSpan(View.X_AXIS) + ":" + (view.getAttributes() == null));
        BasicHTML.updateRenderer(label, "plain");
        print(label);
        System.out.println(view.getView(0).getParent() == null);
        label.putClientProperty(AccessibleContext.ACCESSIBLE_NAME_PROPERTY, "custom");
        BasicHTML.updateRenderer(label, html);
        print(label);
        label.putClientProperty("html.disable", Boolean.TRUE);
        BasicHTML.updateRenderer(label, html);
        print(label);
    }
}
