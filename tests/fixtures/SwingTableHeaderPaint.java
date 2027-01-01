import java.awt.*;
import java.awt.image.BufferedImage;
import javax.swing.*;
import javax.swing.table.*;

public class SwingTableHeaderPaint {
    static class Header extends JTableHeader {
        Header(TableColumnModel model) { super(model); }
        public boolean hasFocus() { return true; }
    }
    static class Cell extends JComponent implements TableCellRenderer {
        final String name;
        final int height;
        int column;
        boolean focus;
        Cell(String name, int height) { this.name = name; this.height = height; }
        public Component getTableCellRendererComponent(JTable t, Object value, boolean selected,
                boolean focused, int row, int column) {
            this.column = column;
            this.focus = focused;
            System.out.println(name + "/" + value + "/" + row + "/" + column + "/" + selected + "/" + focused);
            return this;
        }
        public Dimension getPreferredSize() { return new Dimension(45, height); }
        public int getBaseline(int width, int height) { return 8; }
        public void paint(Graphics g) {
            System.out.println("paint/" + column + "/" + getWidth() + "/" + getHeight());
            g.setColor(focus ? Color.YELLOW : column == 1 ? Color.GREEN : Color.BLUE);
            g.fillRect(0, 0, getWidth(), getHeight());
        }
    }
    static void draw(JTableHeader h, int left, int width) {
        BufferedImage image = new BufferedImage(90, 18, BufferedImage.TYPE_INT_RGB);
        Graphics g = image.getGraphics();
        g.setClip(left, 0, width, 18);
        h.getUI().paint(g, h);
        g.dispose();
        System.out.println(image.getRGB(3, 8) + "/" + image.getRGB(23, 8) + "/" +
                image.getRGB(42, 8) + "/" + image.getRGB(76, 8));
    }
    static void label(JTableHeader h) {
        JLabel cell = (JLabel) h.getDefaultRenderer().getTableCellRendererComponent(h.getTable(),
                "value", false, false, -1, 0);
        System.out.println(cell.getText() + "/" + cell.getHorizontalAlignment() + "/" +
                cell.getClientProperty("Table.sortOrder"));
    }
    public static void main(String[] args) throws Exception {
        JTable t = new JTable(1, 3);
        t.setSize(90, 22);
        Header h = new Header(t.getColumnModel());
        h.setSize(90, 18);
        t.setTableHeader(h);
        h.setBackground(Color.RED);
        JPanel p = new JPanel(null);
        p.setBackground(Color.WHITE);
        p.add(h);
        label(h);
        for (int i=0; i<3; i++) {
            TableColumn column = h.getColumnModel().getColumn(i);
            column.setWidth(20 + i * 10);
            column.setPreferredWidth(23 + i * 10);
        }
        TableColumn middle = h.getColumnModel().getColumn(1);
        middle.setHeaderRenderer(new Cell("local", 18));
        h.setDefaultRenderer(new Cell("default", 12));
        Dimension size = h.getUI().getPreferredSize(h);
        System.out.println(size.width + "/" + size.height + "/" + h.getUI().getBaseline(h, 90, 18));
        draw(h, 0, 90);
        draw(h, 22, 20);
        h.setDraggedColumn(middle);
        h.setDraggedDistance(12);
        draw(h, 0, 90);
        h.setDraggedColumn(null);
        h.setComponentOrientation(ComponentOrientation.RIGHT_TO_LEFT);
        draw(h, 0, 90);
        UIManager.setLookAndFeel("javax.swing.plaf.nimbus.NimbusLookAndFeel");
        h.updateUI();
        System.out.println(h.getUI().getClass().getName());
        draw(h, 0, 90);
        JTable other = new JTable(1, 1);
        label(other.getTableHeader());
        other.setAutoCreateRowSorter(true);
        other.getRowSorter().toggleSortOrder(0);
        label(other.getTableHeader());
    }
}
