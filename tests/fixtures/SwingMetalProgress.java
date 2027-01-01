import java.awt.*;
import java.awt.image.BufferedImage;
import javax.swing.*;
import javax.swing.plaf.metal.*;

public class SwingMetalProgress {
    static class BarUI extends MetalProgressBarUI {
        protected Rectangle getBox(Rectangle box) {
            return new Rectangle(3, 3, 6, 6);
        }
    }
    static void check(BarUI ui, JProgressBar bar) {
        BufferedImage image = new BufferedImage(24, 16, BufferedImage.TYPE_INT_ARGB);
        Graphics2D g = image.createGraphics();
        g.setStroke(new BasicStroke(3));
        if (bar.isIndeterminate()) ui.paintIndeterminate(g, bar);
        else ui.paintDeterminate(g, bar);
        int dark = MetalLookAndFeel.getPrimaryControlDarkShadow().getRGB();
        System.out.println(((BasicStroke)g.getStroke()).getLineWidth() + "/"
            + (image.getRGB(1,1)==dark) + "/" + (image.getRGB(1,5)==dark) + "/"
            + (image.getRGB(1,14)==dark) + "/" + (image.getRGB(5,1)==dark) + "/"
            + (image.getRGB(22,1)==dark));
        g.dispose();
    }
    public static void main(String[] args) {
        JProgressBar bar = new JProgressBar(0,100);
        BarUI ui = new BarUI();
        bar.setUI(ui);
        bar.setSize(24,16);
        bar.setBorder(BorderFactory.createEmptyBorder(1,1,1,1));
        bar.setValue(50);
        check(ui,bar);
        bar.setComponentOrientation(ComponentOrientation.RIGHT_TO_LEFT);
        check(ui,bar);
        bar.setValue(100);
        check(ui,bar);
        bar.setIndeterminate(true);
        check(ui,bar);
        bar.setOrientation(JProgressBar.VERTICAL);
        check(ui,bar);
        bar.setIndeterminate(false);
        check(ui,bar);
        bar.setValue(50);
        check(ui,bar);
        bar.setValue(0);
        check(ui,bar);
    }
}
