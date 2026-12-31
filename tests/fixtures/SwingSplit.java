import java.awt.*;
import javax.swing.*;
import javax.accessibility.*;
import javax.swing.plaf.basic.*;

public class SwingSplit {
    static JPanel panel(int w, int h) {
        JPanel p = new JPanel();
        p.setPreferredSize(new Dimension(w,h));
        p.setMinimumSize(new Dimension(w/2,h/2));
        return p;
    }
    static void show(JSplitPane p) {
        p.doLayout();
        BasicSplitPaneUI ui = (BasicSplitPaneUI)p.getUI();
        System.out.println(p.getComponentCount() + "/" + p.getOrientation() + "/"
            + p.getMinimumDividerLocation() + "/" + p.getMaximumDividerLocation() + "/"
            + p.getDividerLocation() + "/" + p.getLastDividerLocation());
        for (Component c : new Component[]{p.getLeftComponent(),ui.getDivider(),p.getRightComponent()}) {
            if (c != null)
                System.out.println(c.getX() + "," + c.getY() + " " + c.getWidth() + "x" + c.getHeight());
        }
    }
    public static void main(String[] args) {
        JPanel a = panel(34,20), b = panel(60,22);
        JSplitPane p = new JSplitPane(JSplitPane.HORIZONTAL_SPLIT, true, a, b);
        System.out.println(p.getUIClassID() + "/" + p.getUI().getClass().getName() + "/"
            + p.getDividerSize() + "/" + p.isContinuousLayout() + "/" + p.isValidateRoot());
        p.setBorder(BorderFactory.createEmptyBorder(2,3,4,5));
        p.setSize(160,90);
        p.setResizeWeight(0.25);
        show(p);
        p.setDividerLocation(0.5);
        show(p);
        p.setDividerSize(8);
        p.setDividerSize(-3);
        p.setOrientation(JSplitPane.VERTICAL_SPLIT);
        p.setDividerLocation(25);
        show(p);
        p.setTopComponent(panel(15,10));
        System.out.println((a.getParent()==null) + "/" + (p.getBottomComponent()==b));
        p.remove(b);
        System.out.println(p.getRightComponent()==null);
        p.add(b, JSplitPane.BOTTOM);
        p.setOrientation(JSplitPane.HORIZONTAL_SPLIT);
        p.setComponentOrientation(ComponentOrientation.RIGHT_TO_LEFT);
        System.out.println((p.getLeftComponent()==b) + "/" + (p.getRightComponent()!=null));
        AccessibleContext context = p.getAccessibleContext();
        System.out.println((context.getAccessibleRole() == AccessibleRole.SPLIT_PANE)
            + "/" + context.getAccessibleStateSet().contains(AccessibleState.HORIZONTAL));
        AccessibleValue v = context.getAccessibleValue();
        System.out.println(v.getMinimumAccessibleValue() + "/" + v.getMaximumAccessibleValue());
        System.out.println(v.setCurrentAccessibleValue(32) + "/" + v.getCurrentAccessibleValue());
        try { p.setOrientation(3); } catch (IllegalArgumentException e) {System.out.println("axis");}
        try { p.setResizeWeight(-0.25); } catch (IllegalArgumentException e) {System.out.println("weight");}
        try { p.setDividerLocation(1.5); } catch (IllegalArgumentException e) {System.out.println("position");}
    }
}
