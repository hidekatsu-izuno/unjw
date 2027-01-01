import java.awt.*;
import java.awt.image.BufferedImage;
import javax.swing.*;
import javax.swing.plaf.basic.*;
import javax.swing.text.*;

public class SwingHtmlLabels {
    static class Caption extends View {
        Caption(Element root) { super(root); }
        public float getPreferredSpan(int axis) { return axis == View.X_AXIS ? 55 : 18; }
        public float getMaximumSpan(int axis) { return axis == View.X_AXIS ? 85 : 18; }
        public float getMinimumSpan(int axis) { return axis == View.X_AXIS ? 15 : 18; }
        public void paint(Graphics g, Shape s) {
            Rectangle r = s.getBounds();
            System.out.println("view/" + r.width + "/" + r.height);
        }
        public Shape modelToView(int p, Shape a, Position.Bias b) { return a; }
        public int viewToModel(float x, float y, Shape a, Position.Bias[] b) { return 0; }
    }
    public static void main(String[] args) {
        JLabel label = new JLabel("caption");
        label.setUI(new BasicLabelUI());
        label.setBorder(BorderFactory.createEmptyBorder(1,2,3,4));
        label.setSize(40,30);
        label.putClientProperty(BasicHTML.propertyKey,
            new Caption(new PlainDocument().getDefaultRootElement()));
        System.out.println(label.getPreferredSize().width + "/" + label.getMinimumSize().width
            + "/" + label.getMaximumSize().width + "/" + label.getPreferredSize().height);
        System.out.println(label.getBaseline(40,30));
        Graphics g = new BufferedImage(40,30,BufferedImage.TYPE_INT_RGB).getGraphics();
        label.getUI().paint(g,label);
        g.dispose();
        label.setText("updated");
        System.out.println(label.getClientProperty(BasicHTML.propertyKey) == null);
        label.setText("<html><b>styled</b></html>");
        System.out.println(label.getClientProperty(BasicHTML.propertyKey) != null);
        label.setUI(null);
        System.out.println(label.getClientProperty(BasicHTML.propertyKey) == null);
    }
}
