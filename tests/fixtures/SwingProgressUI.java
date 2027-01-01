import java.awt.*;
import java.awt.image.BufferedImage;
import javax.swing.*;
import javax.swing.plaf.basic.BasicProgressBarUI;
import javax.swing.plaf.metal.MetalProgressBarUI;

public class SwingProgressUI extends BasicProgressBarUI {
    static String size(Dimension d) { return d.width + "/" + d.height; }
    void report() {
        JProgressBar p = progressBar;
        System.out.println(size(getPreferredSize(p)) + " " + size(getMinimumSize(p)) + " " + size(getMaximumSize(p)));
        System.out.println(getCellLength() + "/" + getCellSpacing() + "/" + getAmountFull(p.getInsets(), 101, 79));
        System.out.println(getBaselineResizeBehavior(p) + "/" + (getBaseline(p,150,26) >= 0));
    }
    void frame() {
        Rectangle box = getBox(null);
        String value = box == null ? "null" : box.x + "/" + box.y + "/" + box.width + "/" + box.height;
        System.out.println(getAnimationIndex() + "/" + getFrameCount() + " " + value);
    }
    public static void main(String[] args) {
        JProgressBar p = new JProgressBar(-20, 60);
        p.setValue(20);
        p.setBorder(BorderFactory.createEmptyBorder(1,2,3,4));
        p.setSize(126, 24);
        SwingProgressUI ui = new SwingProgressUI();
        p.setUI(ui);
        ui.setCellLength(5);
        ui.setCellSpacing(2);
        ui.report();
        p.setString("50%");
        p.setStringPainted(true);
        System.out.println(ui.getCellLength() + "/" + ui.getCellSpacing() + "/" + ui.getBaselineResizeBehavior(p));
        p.setStringPainted(false);
        p.setIndeterminate(true);
        ui.frame();
        ui.incrementAnimationIndex();
        ui.frame();
        ui.setAnimationIndex(ui.getFrameCount()/2);
        ui.frame();
        ui.setAnimationIndex(ui.getFrameCount()-1);
        ui.incrementAnimationIndex();
        ui.frame();
        p.setIndeterminate(false);
        p.setOrientation(JProgressBar.VERTICAL);
        p.setSize(26,124);
        ui.report();
        p.setIndeterminate(true);
        ui.frame();
        p.setIndeterminate(false);
        System.out.println(ui.getFrameCount());
        p.setUI(new MetalProgressBarUI());
        p.setBorderPainted(false);
        p.setForeground(Color.BLUE);
        BufferedImage b = new BufferedImage(26,124,BufferedImage.TYPE_INT_ARGB);
        Graphics g = b.getGraphics();
        p.getUI().paint(g, p);
        g.dispose();
        System.out.println((b.getRGB(10,10) == 0) + "/" + (b.getRGB(10,100) == Color.BLUE.getRGB()));
    }
}
