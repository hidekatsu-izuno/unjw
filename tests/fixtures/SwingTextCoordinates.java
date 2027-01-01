import java.awt.*;
import java.awt.geom.*;
import java.awt.image.BufferedImage;
import javax.swing.*;
import javax.swing.plaf.basic.BasicTextAreaUI;
import javax.swing.text.*;

public class SwingTextCoordinates extends BasicTextAreaUI {
    public View create(Element element) {
        return new PlainView(element) {
            public Shape modelToView(int offset, Shape area, Position.Bias bias) {
                return new Rectangle2D.Float(offset + 0.25f, 3.5f, 0.5f, 9.5f);
            }
            public int viewToModel(float x, float y, Shape area, Position.Bias[] bias) {
                bias[0] = Position.Bias.Backward;
                return (int) ((x + y) * 4);
            }
            public String getToolTipText(float x, float y, Shape area) { return "view"; }
        };
    }
    public static void main(String[] args) throws Exception {
        SwingTextCoordinates ui = new SwingTextCoordinates();
        JTextArea text = new JTextArea("hello world");
        text.setUI(ui);
        text.setSize(120,40);
        Rectangle2D rect = ui.modelToView2D(text, 2, Position.Bias.Forward);
        System.out.println(rect.getX() + "/" + rect.getY() + "/" + rect.getWidth() + "/" + rect.getHeight());
        Position.Bias[] bias = new Position.Bias[1];
        System.out.println(ui.viewToModel2D(text, new Point2D.Float(0.75f, 1.5f), bias) + "/" + (bias[0] == Position.Bias.Backward));
        Point p = new Point(10, 12);
        System.out.println(ui.getToolTipText(text,p));
        BufferedImage img = new BufferedImage(120,40,BufferedImage.TYPE_INT_ARGB);
        Graphics g = img.createGraphics();
        g.setClip(0,0,120,40);
        ui.paint(g,text);
        g.dispose();
        System.out.println(ui.getToolTipText(text,p));
    }
}
