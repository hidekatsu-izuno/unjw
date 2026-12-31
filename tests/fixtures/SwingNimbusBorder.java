import java.awt.*;
import java.awt.image.BufferedImage;
import javax.swing.*;
import javax.swing.border.*;

public class SwingNimbusBorder {
    public static void main(String[] args) throws Exception {
        UIManager.setLookAndFeel("javax.swing.plaf.nimbus.NimbusLookAndFeel");
        TitledBorder title = new TitledBorder("Test");
        JPanel panel = new JPanel();
        panel.setBackground(Color.GREEN);
        Border border = title.getBorder();
        Insets i = border.getBorderInsets(panel);
        System.out.println(i.top + "/" + i.left + "/" + i.bottom + "/" + i.right);
        System.out.println(title.getTitleFont().getName() + "/" + title.getTitleFont().getSize());
        System.out.println(title.getTitleColor().getRGB() + "/" + UIManager.get("TitledBorder.position"));
        for (int width : new int[]{30, 70}) {
            BufferedImage img = new BufferedImage(100, 80, BufferedImage.TYPE_INT_ARGB);
            Graphics2D g = img.createGraphics();
            border.paintBorder(panel, g, 3, 5, width, 30);
            g.dispose();
            boolean shadow = false;
            for (int y = 5; y < 15; y++) {
                shadow |= (img.getRGB(3 + width/2, y) >>> 24) > 0;
            }
            System.out.println(shadow + "/" + img.getRGB(0, 0) + "/" + img.getRGB(3 + width/2, 20));
        }
    }
}
