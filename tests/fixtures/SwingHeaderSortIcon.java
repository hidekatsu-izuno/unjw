import java.awt.*;
import java.awt.image.BufferedImage;
import javax.swing.*;
import javax.swing.table.*;

public class SwingHeaderSortIcon {
    private static class Arrow implements Icon {
        public int getIconWidth() { return 9; }
        public int getIconHeight() { return 6; }
        public void paintIcon(Component c, Graphics g, int x, int y) {
            System.out.println(x + "/" + y);
        }
    }

    public static void main(String[] args) {
        Icon arrow = new Arrow();
        UIManager.put("Table.ascendingSortIcon", arrow);
        UIManager.put("TableHeader.rightAlignSortArrow", Boolean.TRUE);
        JTable table = new JTable(3, 1);
        table.setAutoCreateRowSorter(true);
        table.getRowSorter().toggleSortOrder(0);
        TableCellRenderer renderer = table.getTableHeader().getDefaultRenderer();
        JLabel cell = (JLabel)renderer.getTableCellRendererComponent(table, "foo", false, false, -1, 0);
        System.out.println(arrow == cell.getIcon());
        cell.setBorder(BorderFactory.createEmptyBorder(1, 3, 1, 5));
        cell.setSize(100, 30);
        Graphics graphics = new BufferedImage(100, 30, BufferedImage.TYPE_INT_ARGB).getGraphics();
        cell.paint(graphics);
        graphics.dispose();
        System.out.println((cell.getIcon() == arrow) + "/" + cell.getIcon().getIconWidth());
    }
}
