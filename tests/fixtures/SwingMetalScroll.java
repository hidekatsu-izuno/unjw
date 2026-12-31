import java.awt.*;
import java.awt.image.BufferedImage;
import javax.swing.*;
import javax.swing.plaf.metal.MetalScrollBarUI;

public class SwingMetalScroll {
    static void bar(JScrollBar b) {
        Dimension size = b.getPreferredSize();
        System.out.println(size.width + "/" + size.height + "/" + b.getClientProperty(MetalScrollBarUI.FREE_STANDING_PROP));
    }
    public static void main(String[] args) {
        bar(new JScrollBar());
        JScrollPane pane = new JScrollPane();
        bar(pane.getVerticalScrollBar());
        bar(pane.getHorizontalScrollBar());
        Insets insets = pane.getInsets();
        System.out.println(insets.top + "/" + insets.left + "/" + insets.bottom + "/" + insets.right);
        System.out.println(pane.getBorder().getClass().getName());
        pane.setColumnHeader(new JViewport());
        pane.getColumnHeader().setSize(12, 4);
        pane.setRowHeader(new JViewport());
        pane.getRowHeader().setSize(5, 9);
        BufferedImage canvas = new BufferedImage(38, 34, BufferedImage.TYPE_INT_ARGB);
        Graphics g = canvas.getGraphics();
        pane.getBorder().paintBorder(pane, g, 3, 4, 30, 25);
        g.dispose();
        int hash = 0;
        for (int y = 0; y < 34; y++)
            for (int x = 0; x < 38; x++)
                hash = 31 * hash + canvas.getRGB(x, y);
        System.out.println(hash);
        JScrollBar original = pane.getVerticalScrollBar();
        pane.setVerticalScrollBar(new JScrollBar());
        bar(original);
        bar(pane.getVerticalScrollBar());
        pane.setBorder(BorderFactory.createEmptyBorder());
        bar(pane.getVerticalScrollBar());
        pane.updateUI();
        bar(pane.getHorizontalScrollBar());
    }
}
