import java.awt.*;
import java.awt.event.*;
import java.awt.image.BufferedImage;
import java.beans.PropertyChangeEvent;
import javax.swing.*;
import javax.swing.border.Border;
import javax.swing.plaf.LayerUI;

public class SwingLayer {
    static class Overlay extends LayerUI<JPanel> {
        public void paint(Graphics g, JComponent c) {
            super.paint(g, c);
            g.setColor(Color.RED);
            g.fillRect(0, 0, 4, 4);
        }

        public void applyPropertyChange(PropertyChangeEvent e, JLayer<? extends JPanel> layer) {
            System.out.println(e.getPropertyName() + "/" + e.getNewValue());
        }

        void change() {
            firePropertyChange("mode", "old", "new");
        }

        protected void processMouseEvent(MouseEvent e, JLayer<? extends JPanel> layer) {
            System.out.println("mouse " + e.getID());
        }

        protected void processMouseMotionEvent(MouseEvent e, JLayer<? extends JPanel> layer) {
            System.out.println("motion " + e.getID());
        }

        protected void processComponentEvent(ComponentEvent e, JLayer<? extends JPanel> layer) {
            System.out.println("component " + e.getID());
        }
    }

    static class Scrolling extends JPanel implements Scrollable {
        public Dimension getPreferredScrollableViewportSize() { return new Dimension(80, 40); }
        public boolean getScrollableTracksViewportHeight() { return true; }
        public boolean getScrollableTracksViewportWidth() { return false; }
        public int getScrollableUnitIncrement(Rectangle r, int o, int d) { return 7; }
        public int getScrollableBlockIncrement(Rectangle r, int o, int d) { return 14; }
    }

    static void scroll(JLayer<JPanel> layer) {
        Rectangle area = new Rectangle(1, 2, 20, 12);
        Dimension size = layer.getPreferredScrollableViewportSize();
        System.out.println(size.width + "x" + size.height + " "
                + layer.getScrollableTracksViewportHeight() + "/" + layer.getScrollableTracksViewportWidth()
                + " " + layer.getScrollableUnitIncrement(area, SwingConstants.HORIZONTAL, 1)
                + " " + layer.getScrollableBlockIncrement(area, SwingConstants.VERTICAL, -1)
                + " " + layer.getScrollableBlockIncrement(area, SwingConstants.HORIZONTAL, 1));
    }

    public static void main(String[] args) {
        JPanel view = new JPanel();
        view.setPreferredSize(new Dimension(32, 25));
        Overlay ui = new Overlay();
        JLayer<JPanel> layer = new JLayer<>(view, ui);
        JPanel glass = layer.getGlassPane();
        System.out.println(layer.getAccessibleContext().getAccessibleRole() == javax.accessibility.AccessibleRole.PANEL);
        System.out.println((layer.getView() == view) + " " + (layer.getUI() == ui)
                + " " + layer.getComponentCount() + " " + (layer.getComponent(0) == glass)
                + " " + glass.isOpaque() + " " + glass.isVisible() + " " + layer.isOptimizedDrawingEnabled());
        layer.setSize(60, 50);
        layer.doLayout();
        System.out.println(view.getWidth() + "/" + view.getHeight() + " "
                + glass.getWidth() + "/" + glass.getHeight() + " " + glass.contains(2, 3));
        scroll(layer);
        Border border = BorderFactory.createEmptyBorder(1, 2, 3, 4);
        layer.setBorder(border);
        System.out.println((layer.getBorder() == border) + " " + (view.getBorder() == border));
        layer.setLayerEventMask(AWTEvent.MOUSE_EVENT_MASK | AWTEvent.MOUSE_MOTION_EVENT_MASK);
        System.out.println(layer.getLayerEventMask() + " " + ui.getPropertyChangeListeners().length);
        ui.change();
        ui.eventDispatched(new MouseEvent(view, MouseEvent.MOUSE_PRESSED, 100, 0, 1, 1, 1, false), layer);
        ui.eventDispatched(new MouseEvent(view, MouseEvent.MOUSE_DRAGGED, 101, 0, 3, 4, 0, false), layer);
        ui.eventDispatched(new ComponentEvent(view, ComponentEvent.COMPONENT_MOVED), layer);
        BufferedImage image = new BufferedImage(60, 50, BufferedImage.TYPE_INT_RGB);
        Graphics g = image.getGraphics();
        layer.paint(g);
        g.dispose();
        System.out.println(image.getRGB(2, 2) == Color.RED.getRGB());
        glass.setVisible(true);
        layer.setGlassPane(new JPanel());
        System.out.println(layer.getGlassPane().isVisible() + " " + (glass.getParent() == null));
        layer.setView(new Scrolling());
        scroll(layer);
        System.out.println((view.getParent() == null) + " " + (layer.getComponent(1) == layer.getView()));
        try { layer.add(view); } catch (UnsupportedOperationException e) { System.out.println("add rejected"); }
        try { layer.setLayout(new FlowLayout()); } catch (IllegalArgumentException e) { System.out.println("layout rejected"); }
        layer.setUI(null);
        ui.change();
        System.out.println(ui.getPropertyChangeListeners().length);
        layer.remove(layer.getView());
        System.out.println(layer.getComponentCount() + " " + (layer.getView() == null));
        layer.removeAll();
        System.out.println(layer.getComponentCount() + " " + (layer.getGlassPane() == null));
        System.out.println(new JLayer<JPanel>().getUI() != null);
    }
}
