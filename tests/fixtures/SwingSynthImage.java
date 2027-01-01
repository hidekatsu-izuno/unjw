import java.awt.Graphics2D;
import java.awt.image.BufferedImage;
import java.io.ByteArrayInputStream;
import java.nio.charset.StandardCharsets;
import javax.swing.*;
import javax.swing.plaf.UIResource;
import javax.swing.plaf.synth.*;

public class SwingSynthImage {
    public static void main(String[] args) throws Exception {
        String xml = "<synth><imageIcon id='picture' path='swing-icon.png'/>"
                + "<imageIcon id='absent' path='missing-icon.png'/>"
                + "<style id='custom'><property key='icon' value='picture'/>"
                + "<property key='absentIcon' value='absent'/>"
                + "<imagePainter method='buttonBackground' path='swing-icon.png' center='true'/>"
                + "</style><bind style='custom' type='region' key='Button'/></synth>";
        JButton button = new JButton();
        SynthStyleFactory previous = SynthLookAndFeel.getStyleFactory();
        SynthLookAndFeel look = new SynthLookAndFeel();
        look.load(new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8)), SwingSynthImage.class);
        look.initialize();
        try {
            SynthStyle style = SynthLookAndFeel.getStyle(button, Region.BUTTON);
            SynthContext context = new SynthContext(button, Region.BUTTON, style, SynthConstants.ENABLED);
            for (String key : new String[]{"icon", "absentIcon"}) {
                Icon icon = style.getIcon(context, key);
                System.out.println(icon.getIconWidth() + "/" + icon.getIconHeight() + "/" + (icon instanceof UIResource));
            }
            BufferedImage image = new BufferedImage(32, 32, BufferedImage.TYPE_INT_ARGB);
            Graphics2D graphics = image.createGraphics();
            style.getPainter(context).paintButtonBackground(context, graphics, 0, 0, 32, 32);
            graphics.dispose();
            boolean painted = false;
            for (int y=0; y<32; y++) for (int x=0; x<32; x++) painted |= image.getRGB(x,y) != 0;
            if (!painted) throw new AssertionError("Synth imagePainter failed to draw the application resource");
            System.out.println(painted + "/" + image.getRGB(1,1));
        } finally {
            look.uninitialize();
            SynthLookAndFeel.setStyleFactory(previous);
        }
    }
}
