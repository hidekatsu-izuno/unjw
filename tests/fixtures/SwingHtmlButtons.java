import java.awt.*;
import java.awt.image.BufferedImage;
import javax.swing.*;
import javax.swing.plaf.basic.*;
import javax.swing.text.*;

public class SwingHtmlButtons {
    static class Caption extends View {
        int paints;
        Caption() { super(new PlainDocument().getDefaultRootElement()); }
        public float getPreferredSpan(int axis) { return axis == X_AXIS ? 60 : 18; }
        public float getMinimumSpan(int axis) { return axis == X_AXIS ? 40 : 18; }
        public float getMaximumSpan(int axis) { return axis == X_AXIS ? 90 : 18; }
        public void paint(Graphics g, Shape alloc) { paints++; }
        public Shape modelToView(int pos, Shape a, Position.Bias bias) { return a; }
        public int viewToModel(float x, float y, Shape a, Position.Bias[] bias) { return 0; }
    }
    static void check(AbstractButton b, BasicButtonUI ui, Graphics graphics) {
        b.setText("<html>initial</html>");
        b.setUI(ui);
        System.out.println(b.getClientProperty(BasicHTML.propertyKey) instanceof View);
        b.setText("plain");
        System.out.println(b.getClientProperty(BasicHTML.propertyKey) == null);
        Caption caption = new Caption();
        b.setSize(180, 40);
        b.putClientProperty(BasicHTML.propertyKey, caption);
        int preferred = ui.getPreferredSize(b).width;
        System.out.println((preferred - ui.getMinimumSize(b).width) + "/" +
                (ui.getMaximumSize(b).width - preferred));
        ui.paint(graphics, b);
        System.out.println(caption.paints);
        b.setText("updated");
        System.out.println(b.getClientProperty(BasicHTML.propertyKey) == null);
        b.setText("<html>caption</html>");
        System.out.println(b.getClientProperty(BasicHTML.propertyKey) instanceof View);
        b.setUI(null);
        System.out.println(b.getClientProperty(BasicHTML.propertyKey) == null);
    }
    public static void main(String[] args) {
        Graphics graphics = new BufferedImage(180, 40, BufferedImage.TYPE_INT_RGB).getGraphics();
        JButton b = new JButton();
        check(b, new BasicButtonUI(), graphics);
        check(new JToggleButton(), new BasicToggleButtonUI(), graphics);
        check(new JCheckBox(), new BasicCheckBoxUI(), graphics);
        JMenuItem item = new JMenuItem("plain");
        BasicMenuItemUI ui = new BasicMenuItemUI();
        item.setUI(ui);
        Caption caption = new Caption();
        item.putClientProperty(BasicHTML.propertyKey, caption);
        item.setSize(180, 40);
        int w = ui.getPreferredSize(item).width;
        System.out.println((w - ui.getMinimumSize(item).width) + "/" +
                (ui.getMaximumSize(item).width - w));
        ui.paint(graphics, item);
        System.out.println(caption.paints);
        item.setText("<html>item</html>");
        System.out.println(item.getClientProperty(BasicHTML.propertyKey) != caption);
        item.setUI(null);
        System.out.println(item.getClientProperty(BasicHTML.propertyKey) == null);
        graphics.dispose();
    }
}
