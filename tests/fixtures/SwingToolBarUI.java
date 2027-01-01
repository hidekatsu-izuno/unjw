import java.awt.*;
import java.awt.event.*;
import javax.swing.*;
import javax.swing.plaf.basic.*;

public class SwingToolBarUI extends BasicToolBarUI {
    int direction;
    protected void navigateFocusedComp(int direction) { this.direction = direction; }
    void run() {
        JToolBar bar = new JToolBar();
        bar.setRollover(false);
        bar.setUI(this);
        System.out.println((bar == toolBar) + "/" + focusedCompIndex + "/" + constraintBeforeFloating + "/" + isFloating());
        System.out.println((toolBarContListener != null) + "/" + (toolBarFocusListener != null) + "/" +
                (dockingListener != null) + "/" + (propertyListener != null));
        JButton b = new JButton();
        b.setRolloverEnabled(true);
        bar.add(b);
        System.out.println(isRolloverBorders() + "/" + b.isRolloverEnabled());
        bar.setRollover(true);
        System.out.println(isRolloverBorders() + "/" + b.isRolloverEnabled());
        toolBarFocusListener.focusGained(new FocusEvent(b, FocusEvent.FOCUS_GAINED));
        System.out.println(focusedCompIndex);
        bar.getActionMap().get("navigateDown").actionPerformed(new ActionEvent(bar, 1, ""));
        System.out.println(direction + "/" + bar.getInputMap(JComponent.WHEN_ANCESTOR_OF_FOCUSED_COMPONENT).get(KeyStroke.getKeyStroke("RIGHT")));
        setDockingColor(Color.ORANGE);
        setFloatingColor(Color.MAGENTA);
        System.out.println((getDockingColor() == Color.ORANGE) + "/" + (getFloatingColor() == Color.MAGENTA));
        JPanel panel = new JPanel(new BorderLayout());
        panel.setSize(120,100);
        bar.setSize(110,15);
        System.out.println(canDock(panel,new Point(45,4)) + "/" + canDock(panel,new Point(45,35)) + "/" + canDock(panel,null));
        panel.add(new JPanel(), BorderLayout.NORTH);
        System.out.println(canDock(panel,new Point(45,4)));
        bar.remove(b);
        System.out.println(b.isRolloverEnabled());
        bar.setUI(null);
        System.out.println((dockingListener == null) + "/" + (propertyListener == null) + "/" +
                (bar.getActionMap().get("navigateDown") == null) + "/" + bar.getClientProperty("JToolBar.focusedCompIndex"));
    }
    public static void main(String[] args) { new SwingToolBarUI().run(); }
}
