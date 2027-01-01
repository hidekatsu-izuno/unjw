import javax.accessibility.AccessibleRole;
import javax.swing.*;
import javax.swing.plaf.DesktopPaneUI;
import javax.swing.plaf.UIResource;

public class SwingDesktopPane {
    static String title(JInternalFrame f) {
        return f == null ? "-" : f.getTitle();
    }

    static String titles(JInternalFrame[] frames) {
        String result = "";
        for (JInternalFrame frame : frames) result += title(frame);
        return result;
    }

    static void bounds(JInternalFrame f) {
        System.out.println(f.getX() + "," + f.getY() + " " + f.getWidth() + "x" + f.getHeight());
    }

    public static void main(String[] args) throws Exception {
        JDesktopPane desk = new JDesktopPane();
        desk.setSize(500, 400);
        System.out.println(desk.getUIClassID() + " " + desk.isOpaque() + " " + desk.isFocusCycleRoot()
                + " " + (desk.getUI() != null) + " " + (desk.getDesktopManager() instanceof UIResource));
        System.out.println(desk.getDragMode() + " " + title(desk.getSelectedFrame()));
        desk.setDragMode(JDesktopPane.OUTLINE_DRAG_MODE);
        System.out.println(desk.getDragMode());
        desk.setDragMode(JDesktopPane.LIVE_DRAG_MODE);
        JInternalFrame a = new JInternalFrame("A");
        JInternalFrame b = new JInternalFrame("B");
        JInternalFrame c = new JInternalFrame("C");
        JInternalFrame nested = new JInternalFrame("N");
        JPanel holder = new JPanel(null);
        holder.add(nested);
        System.out.println((desk.getAccessibleContext().getAccessibleRole() == AccessibleRole.DESKTOP_PANE)
                + " " + (a.getAccessibleContext().getAccessibleRole() == AccessibleRole.INTERNAL_FRAME)
                + " " + (a.getDesktopIcon().getAccessibleContext().getAccessibleRole() == AccessibleRole.DESKTOP_ICON));
        desk.add(a);
        desk.add(b);
        desk.add(c, JLayeredPane.PALETTE_LAYER);
        desk.add(holder);
        System.out.println(titles(desk.getAllFrames()) + " " + titles(desk.getAllFramesInLayer(0))
                + " " + titles(desk.getAllFramesInLayer(100)));
        System.out.println((nested.getDesktopPane() == desk) + " " + (a.getDesktopIcon().getInternalFrame() == a)
                + " " + (a.getDesktopIcon().getDesktopPane() == desk));
        System.out.println(title(desk.selectFrame(true)));
        desk.setSelectedFrame(a);
        System.out.println(title(desk.selectFrame(false)) + " " + title(desk.selectFrame(true))
                + " " + title(desk.getSelectedFrame()));
        a.moveToFront();
        b.setLayer(200);
        System.out.println(titles(desk.getAllFrames()) + " " + b.getLayer());
        b.setLayer(JLayeredPane.DEFAULT_LAYER);
        desk.setSelectedFrame(null);
        b.setIcon(true);
        System.out.println((b.getDesktopPane() == desk) + " " + (b.getDesktopIcon().getParent() == desk)
                + " " + titles(desk.getAllFrames()));
        b.setIcon(false);
        System.out.println((b.getParent() == desk) + " " + titles(desk.getAllFrames()));
        DefaultDesktopManager manager = new DefaultDesktopManager();
        desk.setDesktopManager(manager);
        desk.updateUI();
        System.out.println(desk.getDesktopManager() == manager);
        manager.activateFrame(a);
        System.out.println(title(desk.getSelectedFrame()));
        manager.deactivateFrame(a);
        System.out.println(title(desk.getSelectedFrame()));
        manager.setBoundsForFrame(a, 11, 12, 170, 130);
        manager.maximizeFrame(a);
        bounds(a);
        manager.minimizeFrame(a);
        bounds(a);
        manager.resizeFrame(a, 1, 2, 180, 140);
        manager.dragFrame(a, 15, 16);
        bounds(a);
        DesktopPaneUI custom = new DesktopPaneUI() {};
        desk.setUI(custom);
        System.out.println((desk.getUI() == custom) + " " + (desk.getDesktopManager() == manager));
        desk.remove(a);
        desk.removeAll();
        System.out.println((a.getDesktopPane() == null) + " " + desk.getAllFrames().length);
    }
}
