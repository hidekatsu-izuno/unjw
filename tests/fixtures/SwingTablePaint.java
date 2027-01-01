import java.awt.*;
import java.awt.image.BufferedImage;
import javax.swing.*;
import javax.swing.table.*;

public class SwingTablePaint {
    static class Cell extends JComponent implements TableCellRenderer {
        private Color ink;
        public Component getTableCellRendererComponent(JTable t, Object value, boolean selected,
                boolean focused, int row, int col) {
            System.out.println(row + "/" + col + "/" + selected + "/" + focused);
            ink = selected ? Color.YELLOW : (col == 0 ? Color.BLUE : Color.GREEN);
            return this;
        }
        public void paint(Graphics g) {
            System.out.println(getWidth() + "/" + getHeight());
            g.setColor(ink);
            g.fillRect(0, 0, getWidth(), getHeight());
        }
    }
    static void draw(JTable t, int x, int y, int w, int h) {
        BufferedImage image = new BufferedImage(64, 30, BufferedImage.TYPE_INT_RGB);
        Graphics g = image.getGraphics();
        g.setClip(x, y, w, h);
        t.getUI().paint(g, t);
        g.dispose();
        System.out.println(image.getRGB(5, 6) + "/" + image.getRGB(23, 6) + "/" +
                image.getRGB(26, 11) + "/" + image.getRGB(30, 19));
    }
    static void report(JTable t) {
        Dimension size = t.getUI().getPreferredSize(t);
        System.out.println(t.getUI().getClass().getName() + "/" + size.width + "/" +
                size.height + "/" + t.getShowHorizontalLines() + "/" + t.getShowVerticalLines());
        System.out.println(t.getUI().getMinimumSize(t).width + "/" + t.getUI().getMaximumSize(t).width);
    }
    public static void main(String[] args) throws Exception {
        JTable t = new JTable(2, 2);
        t.setSize(64, 30);
        t.setRowHeight(12);
        t.setRowHeight(1, 18);
        t.getColumnModel().getColumn(0).setWidth(24);
        t.getColumnModel().getColumn(1).setWidth(40);
        t.getColumnModel().getColumn(1).setPreferredWidth(50);
        t.setDefaultRenderer(Object.class, new Cell());
        t.setGridColor(Color.RED);
        t.setRowSelectionInterval(1, 1);
        report(t);
        draw(t, 0, 0, 64, 30);
        draw(t, 26, 16, 12, 8);
        t.setComponentOrientation(ComponentOrientation.RIGHT_TO_LEFT);
        t.setShowVerticalLines(false);
        draw(t, 0, 0, 64, 30);
        UIManager.setLookAndFeel("javax.swing.plaf.nimbus.NimbusLookAndFeel");
        t.updateUI();
        report(t);
        draw(t, 0, 0, 64, 30);
        System.out.println(t.getGridColor().equals(Color.RED));
    }
}
