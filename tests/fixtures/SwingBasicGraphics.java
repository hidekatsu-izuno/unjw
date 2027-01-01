import java.awt.*;
import java.awt.image.BufferedImage;
import javax.swing.*;
import javax.swing.plaf.basic.BasicGraphicsUtils;

public class SwingBasicGraphics extends BasicGraphicsUtils {
    public static void main(String[] args) {
        System.out.println((getEtchedInsets() == getEtchedInsets()) + "/" + getGrooveInsets().bottom);
        BufferedImage image = new BufferedImage(40,40,BufferedImage.TYPE_INT_ARGB);
        Graphics g = image.getGraphics();
        g.setColor(Color.BLUE);
        drawGroove(g,0,0,20,20,Color.RED,Color.CYAN);
        System.out.println((image.getRGB(0,0) == Color.RED.getRGB()) + "/" +
                (image.getRGB(19,19) == Color.CYAN.getRGB()) + "/" + g.getColor().equals(Color.BLUE));
        drawEtchedRect(g,1,2,10,10,Color.RED,Color.BLUE,Color.CYAN,Color.PINK);
        System.out.println((image.getRGB(1,2) == Color.RED.getRGB()) + "/" +
                (image.getRGB(2,3) == Color.BLUE.getRGB()) + "/" + (image.getRGB(10,11) == Color.PINK.getRGB()));
        drawBezel(g,0,0,20,20,true,true,Color.RED,Color.BLUE,Color.CYAN,Color.PINK);
        System.out.println((image.getRGB(0,0) == Color.BLUE.getRGB()) + "/" + (image.getRGB(1,1) == Color.RED.getRGB()));
        drawDashedRect(g,24,0,8,8);
        System.out.println((image.getRGB(24,0) != 0) + "/" + (image.getRGB(25,0) == 0));
        drawString(g,"ab",'B',4,34);
        drawStringUnderlineCharAt(g,"x",0,21,34);
        g.dispose();
        JButton b = new JButton();
        b.setBorder(BorderFactory.createEmptyBorder(1,2,3,4));
        Dimension d = getPreferredButtonSize(b,6);
        System.out.println(d.width + "/" + d.height);
        b.add(new JPanel());
        System.out.println(getPreferredButtonSize(b,6) == null);
    }
}
