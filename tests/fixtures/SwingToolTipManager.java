import javax.swing.*;
import java.awt.event.*;

public class SwingToolTipManager {
    static void count(JComponent c) {
        int found = 0;
        for (MouseListener listener : c.getMouseListeners()) {
            if (listener == ToolTipManager.sharedInstance()) found++;
        }
        System.out.println(found);
    }
    public static void main(String[] args) {
        ToolTipManager m = ToolTipManager.sharedInstance();
        System.out.println(m == ToolTipManager.sharedInstance());
        System.out.println(m.isEnabled() + "/" + m.isLightWeightPopupEnabled());
        System.out.println(m.getInitialDelay() + "/" + m.getDismissDelay() + "/" + m.getReshowDelay());
        m.setEnabled(false);
        m.setLightWeightPopupEnabled(false);
        m.setInitialDelay(0);
        m.setDismissDelay(280);
        m.setReshowDelay(15);
        try { m.setReshowDelay(-1); } catch (IllegalArgumentException ex) { System.out.println("negative"); }
        System.out.println(m.isEnabled() + "/" + m.isLightWeightPopupEnabled());
        System.out.println(m.getInitialDelay() + "/" + m.getDismissDelay() + "/" + m.getReshowDelay());
        JLabel label = new JLabel();
        count(label);
        int keys = label.getKeyListeners().length;
        int moves = label.getMouseMotionListeners().length;
        label.setToolTipText("one");
        label.setToolTipText("two");
        m.registerComponent(label);
        count(label);
        System.out.println((label.getKeyListeners().length - keys) + "/" + (label.getMouseMotionListeners().length - moves));
        System.out.println(label.getClientProperty(JComponent.TOOL_TIP_TEXT_KEY));
        label.putClientProperty(JComponent.TOOL_TIP_TEXT_KEY, "three");
        System.out.println(label.getToolTipText());
        label.setToolTipText(null);
        count(label);
        System.out.println((label.getKeyListeners().length - keys) + "/" + (label.getMouseMotionListeners().length - moves));
        count(new JList<String>());
        JTable table = new JTable();
        count(table);
        count(table.getTableHeader());
    }
}
