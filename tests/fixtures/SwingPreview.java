import java.awt.*;
import java.awt.image.BufferedImage;
import javax.swing.*;
import javax.swing.colorchooser.ColorChooserComponentFactory;

public class SwingPreview {
    public static void main(String[] args) {
        JComponent panel = ColorChooserComponentFactory.getPreviewPanel();
        panel.setBackground(Color.GRAY);
        panel.setForeground(Color.RED);
        panel.setFont(new Font("Monospaced", Font.PLAIN, 12));
        Dimension d = panel.getPreferredSize();
        FontMetrics fm = panel.getFontMetrics(panel.getFont());
        String sample = UIManager.getString("ColorChooser.sampleText", panel.getLocale());
        System.out.println((d.width - fm.stringWidth(sample)) + "/" + (d.height - 3 * fm.getHeight()));
        panel.setSize(d.width, 60);
        BufferedImage image = new BufferedImage(d.width, 60, BufferedImage.TYPE_INT_ARGB);
        Graphics g = image.getGraphics();
        panel.paint(g);
        panel.setForeground(Color.BLUE);
        panel.paint(g);
        for (int[] xy : new int[][]{{1,1},{7,7},{12,12},{37,1},{1,31},{d.width-2,2},{d.width-2,30}}) {
            System.out.println(Integer.toHexString(image.getRGB(xy[0], xy[1])));
        }
        panel.setComponentOrientation(ComponentOrientation.RIGHT_TO_LEFT);
        panel.paint(g);
        System.out.println(Integer.toHexString(image.getRGB(1, 1)));
        System.out.println(Integer.toHexString(image.getRGB(1, 31)));
        g.dispose();
    }
}
