import java.beans.PropertyChangeEvent;
import javax.swing.JTextArea;
import javax.swing.plaf.basic.BasicTextAreaUI;
import javax.swing.text.*;

public class SwingTextUIUpdates extends BasicTextAreaUI {
    int changes;
    protected void propertyChange(PropertyChangeEvent event) {
        String key = event.getPropertyName();
        if ("lineWrap".equals(key) || "wrapStyleWord".equals(key) || "tabSize".equals(key)) {
            System.out.println(key + "/" + event.getOldValue() + "/" + event.getNewValue());
            changes++;
        }
        super.propertyChange(event);
    }
    public static void main(String[] args) throws Exception {
        JTextArea area = new JTextArea("one\ntwo");
        SwingTextUIUpdates ui = new SwingTextUIUpdates();
        area.setUI(ui);
        View root = ui.getRootView(area);
        View before = root.getView(0);
        System.out.println(before instanceof PlainView);
        area.setLineWrap(true);
        area.setLineWrap(true);
        View wrapped = root.getView(0);
        System.out.println((wrapped instanceof WrappedPlainView) + "/" + (before.getParent() == null));
        area.setWrapStyleWord(true);
        System.out.println(root.getView(0) != wrapped);
        area.setTabSize(3);
        System.out.println(ui.changes);
        PlainDocument next = new PlainDocument();
        next.insertString(0, "alpha", null);
        area.setDocument(next);
        System.out.println((root == ui.getRootView(area)) + "/" + (root.getView(0).getDocument() == next));
        area.setUI(new BasicTextAreaUI());
        area.setLineWrap(false);
        System.out.println((root.getView(0) == null) + "/" + ui.changes);
    }
}
