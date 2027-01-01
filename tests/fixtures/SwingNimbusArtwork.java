import java.awt.Graphics2D;
import java.awt.image.BufferedImage;
import javax.swing.*;
import javax.swing.plaf.nimbus.*;
import javax.swing.plaf.synth.*;

public class SwingNimbusArtwork {
    static boolean painted(BufferedImage image) {
        for (int y=0; y<image.getHeight(); y++) {
            for (int x=0; x<image.getWidth(); x++) if ((image.getRGB(x,y) >>> 24) != 0) return true;
        }
        return false;
    }
    public static void main(String[] args) throws Exception {
        UIManager.setLookAndFeel(new NimbusLookAndFeel());
        JButton button = new JButton("demo");
        NimbusStyle style = NimbusLookAndFeel.getStyle(button, Region.BUTTON);
        for (int mask : new int[]{SynthConstants.ENABLED, SynthConstants.DISABLED,
                SynthConstants.ENABLED | SynthConstants.PRESSED}) {
            SynthContext ctx = new SynthContext(button, Region.BUTTON, style, mask);
            BufferedImage image = new BufferedImage(64,24, BufferedImage.TYPE_INT_ARGB);
            Graphics2D g = image.createGraphics();
            Painter<Object> painter = style.getBackgroundPainter(ctx);
            painter.paint(g, button, 64, 24);
            g.dispose();
            System.out.println((painter != null) + "/" + painted(image) + "/" + (image.getRGB(32,12) >>> 24));
        }
        JCheckBox box = new JCheckBox();
        NimbusStyle boxStyle = NimbusLookAndFeel.getStyle(box, Region.CHECK_BOX);
        SynthContext ctx = new SynthContext(box, Region.CHECK_BOX, boxStyle, SynthConstants.ENABLED);
        Icon icon = boxStyle.getIcon(ctx, "CheckBox.icon");
        BufferedImage image = new BufferedImage(32,32,BufferedImage.TYPE_INT_ARGB);
        Graphics2D graphics = image.createGraphics();
        icon.paintIcon(box,graphics,3,4);
        graphics.dispose();
        System.out.println(icon.getIconWidth() + "/" + icon.getIconHeight() + "/" + painted(image));
    }
}
