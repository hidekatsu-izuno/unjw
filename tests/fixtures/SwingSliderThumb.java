import java.awt.*;
import java.awt.image.BufferedImage;
import javax.swing.*;
import javax.swing.plaf.basic.BasicSliderUI;

public class SwingSliderThumb extends BasicSliderUI {
    SwingSliderThumb(JSlider s) { super(s); }

    void check() {
        boolean horizontal = slider.getOrientation() == JSlider.HORIZONTAL;
        int w = horizontal ? 11 : 20;
        int h = horizontal ? 20 : 11;
        thumbRect.setBounds(3, 4, w, h);
        BufferedImage image = new BufferedImage(40, 40, BufferedImage.TYPE_INT_ARGB);
        Graphics g = image.getGraphics();
        g.setClip(1, 2, 32, 32);
        Rectangle before = g.getClipBounds();
        paintThumb(g);
        System.out.println(before.equals(g.getClipBounds())
            + "/" + (image.getRGB(3 + w / 2, 4 + h / 2) == slider.getBackground().getRGB())
            + "/" + (image.getRGB(3, 4) != 0)
            + "/" + (image.getRGB(2 + w, 4) != 0)
            + "/" + (image.getRGB(3, 3 + h) != 0)
            + "/" + (image.getRGB(2 + w, 3 + h) != 0));
        g.dispose();
    }

    public static void main(String[] args) {
        JSlider s = new JSlider();
        SwingSliderThumb ui = new SwingSliderThumb(s);
        s.setUI(ui);
        s.setBackground(new Color(160, 100, 120));
        ui.check();
        s.setPaintTicks(true);
        ui.check();
        s.setOrientation(JSlider.VERTICAL);
        ui.check();
        s.setComponentOrientation(ComponentOrientation.RIGHT_TO_LEFT);
        ui.check();
        s.putClientProperty("Slider.paintThumbArrowShape", Boolean.FALSE);
        s.setEnabled(false);
        ui.check();
    }
}
