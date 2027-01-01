import java.awt.*;
import java.awt.image.BufferedImage;
import javax.swing.*;
import javax.swing.border.*;
import javax.swing.plaf.*;
import javax.swing.plaf.basic.*;

public class SwingBasicBorders extends BasicBorders {
    static void show(Border b, Component c) {
        Insets i = b.getBorderInsets(c);
        System.out.println(i.top + "/" + i.left + "/" + i.bottom + "/" + i.right + "/" + (b instanceof UIResource));
    }
    public static void main(String[] args) {
        JButton b = new JButton();
        b.setMargin(new Insets(1,2,3,4));
        System.out.println(getButtonBorder() != getButtonBorder());
        show(getButtonBorder(),b);
        show(getRadioButtonBorder(),b);
        show(getToggleButtonBorder(),b);
        show(getMenuBarBorder(),null);
        show(getProgressBarBorder(),null);
        show(getInternalFrameBorder(),null);
        show(getSplitPaneBorder(),null);
        show(getSplitPaneDividerBorder(),null);
        JTextField text = new JTextField();
        text.setMargin(new Insets(5,6,7,8));
        show(getTextFieldBorder(),text);
        show(new MarginBorder(),text);
        show(new FieldBorder(Color.RED, Color.BLUE, Color.CYAN, Color.PINK),b);
        BufferedImage image = new BufferedImage(20,20,BufferedImage.TYPE_INT_ARGB);
        Graphics g = image.getGraphics();
        g.setColor(Color.BLUE);
        Border bar = new MenuBarBorder(Color.RED,Color.CYAN);
        bar.paintBorder(null,g,1,2,10,11);
        System.out.println((g.getColor().equals(Color.BLUE)) + "/" + (image.getRGB(4,11) == Color.RED.getRGB()) +
                "/" + (image.getRGB(4,12) == Color.CYAN.getRGB()));
        RolloverButtonBorder edge = new RolloverButtonBorder(Color.RED, Color.BLUE, Color.CYAN, Color.PINK);
        edge.paintBorder(b,g,0,0,16,16);
        System.out.println(image.getRGB(0,0) == 0);
        b.getModel().setRollover(true);
        edge.paintBorder(b,g,0,0,16,16);
        System.out.println(image.getRGB(0,0) == Color.PINK.getRGB());
        g.dispose();
    }
}
