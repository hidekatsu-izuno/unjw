import javax.accessibility.*;
import javax.swing.JEditorPane;
import javax.swing.text.html.HTMLEditorKit;
import javax.swing.event.HyperlinkEvent;

public class SwingEditorAccessible {
    public static void main(String[] args) throws Exception {
        JEditorPane pane = new JEditorPane();
        AccessibleContext plain = pane.getAccessibleContext();
        System.out.println(plain.getAccessibleDescription() + "/" + plain.getAccessibleStateSet().contains(AccessibleState.MULTI_LINE));
        pane.putClientProperty(AccessibleContext.ACCESSIBLE_DESCRIPTION_PROPERTY, "plain");
        System.out.println(plain.getAccessibleDescription());
        plain.setAccessibleDescription("other");
        System.out.println(plain.getAccessibleDescription());
        pane.putClientProperty(AccessibleContext.ACCESSIBLE_DESCRIPTION_PROPERTY, null);
        HTMLEditorKit kit = new HTMLEditorKit();
        pane.setEditorKit(kit);
        pane.setText("<p>see <a href='https://example.invalid/nav'>first</a> and <a href='relative'>next</a></p>");
        AccessibleContext html = pane.getAccessibleContext();
        System.out.println((html != plain) + "/" + html.getAccessibleDescription() + "/" + (html == pane.getAccessibleContext()));
        AccessibleContext root = kit.getAccessibleContext();
        System.out.println(root.getAccessibleRole() == AccessibleRole.TEXT);
        System.out.println(root.getAccessibleDescription() + "/" + (root.getAccessibleChildrenCount() > 0));
        System.out.println(html.getAccessibleChildrenCount() == root.getAccessibleChildrenCount());
        System.out.println(root.getAccessibleChild(0).getAccessibleContext().getAccessibleRole() == AccessibleRole.TEXT);
        AccessibleHypertext text = (AccessibleHypertext)html.getAccessibleText();
        System.out.println(text.getLinkCount() + "/" + (text.getLink(-1) == null) + "/" + (text.getLink(2) == null));
        AccessibleHyperlink a = text.getLink(0);
        System.out.println(a.getStartIndex() + "/" + a.getEndIndex() + "/" + a.getAccessibleActionCount());
        System.out.println(text.getLinkIndex(a.getStartIndex()) + "/" + text.getLinkIndex(a.getEndIndex()));
        System.out.println(a.getAccessibleActionAnchor(0) + "/" + a.getAccessibleActionObject(0));
        System.out.println(a.getAccessibleActionDescription(1) + "/" + text.getLink(1).getAccessibleActionObject(0));
        pane.addHyperlinkListener(e -> System.out.println((e.getEventType() == HyperlinkEvent.EventType.ACTIVATED) + "/" + e.getURL()));
        System.out.println(a.doAccessibleAction(1) + "/" + a.doAccessibleAction(0));
        pane.getDocument().insertString(1, "x", null);
        System.out.println(a.isValid() + "/" + a.doAccessibleAction(0));
        pane.setContentType("text/plain");
        System.out.println(pane.getAccessibleContext().getAccessibleDescription());
    }
}
