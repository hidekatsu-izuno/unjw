import javax.accessibility.*;
import javax.swing.JEditorPane;
import javax.swing.text.html.HTMLEditorKit;
import java.util.Arrays;

public class SwingHtmlTableAccess {
    public static void main(String[] args) {
        JEditorPane pane = new JEditorPane();
        HTMLEditorKit kit = new HTMLEditorKit();
        pane.setEditorKit(kit);
        pane.setText("<html><body><table><tr><th colspan='2'>heading</th></tr>"
                + "<tr><td rowspan='2'>a</td><td>b</td></tr>"
                + "<tr><td>c</td></tr></table></body></html>");
        AccessibleContext root = kit.getAccessibleContext();
        for (int i = 0; i < root.getAccessibleChildrenCount(); i++) {
            AccessibleContext ctx = root.getAccessibleChild(i).getAccessibleContext();
            if (ctx.getAccessibleRole() != AccessibleRole.TABLE) continue;
            AccessibleTable t = ctx.getAccessibleTable();
            System.out.println(t.getAccessibleRowCount() + "x" + t.getAccessibleColumnCount()
                    + " children=" + ctx.getAccessibleChildrenCount());
            System.out.println(t.getAccessibleRowHeader() != null);
            System.out.println(t.getAccessibleColumnHeader() == null);
            for (int r = 0; r < t.getAccessibleRowCount(); r++) {
                for (int c = 0; c < t.getAccessibleColumnCount(); c++) {
                    Accessible cell = t.getAccessibleAt(r, c);
                    System.out.println(t.getAccessibleRowExtentAt(r, c) + " "
                            + t.getAccessibleColumnExtentAt(r, c) + " "
                            + (cell.getAccessibleContext().getAccessibleRole() == AccessibleRole.TEXT));
                }
            }
            System.out.println(t.isAccessibleSelected(0, 0));
            pane.selectAll();
            System.out.println(t.isAccessibleSelected(0, 0));
            System.out.println(Arrays.toString(t.getSelectedAccessibleRows()));
            System.out.println(Arrays.toString(t.getSelectedAccessibleColumns()));
        }
    }
}
