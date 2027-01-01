import javax.swing.*;
import javax.swing.table.*;
import javax.swing.border.*;
import java.awt.*;

public class SwingTableRenderer extends TableColumn {
    static class Renderer extends DefaultTableCellRenderer {
        static Border current() { return noFocusBorder; }
        static void replace(Border b) { noFocusBorder = b; }
    }
    public static void main(String[] args) {
        SwingTableRenderer column = new SwingTableRenderer();
        column.sizeWidthToFit();
        System.out.println(column.getWidth());
        TableCellRenderer renderer = column.createDefaultHeaderRenderer();
        JTable table = new JTable(2, 1);
        table.getTableHeader().setBackground(Color.red);
        JLabel label = (JLabel)renderer.getTableCellRendererComponent(table,"test",false,false,0,0);
        System.out.println(label.getText()+"/"+label.getHorizontalAlignment()+"/"+(label.getBackground()==Color.red));
        label.setMinimumSize(new Dimension(31,16));
        label.setMaximumSize(new Dimension(160,16));
        label.setPreferredSize(new Dimension(70,16));
        column.setHeaderValue("cell");
        column.setHeaderRenderer(renderer);
        column.sizeWidthToFit();
        System.out.println(label.getText()+"/"+column.getMinWidth()+"/"+column.getMaxWidth()+"/"+column.getPreferredWidth()+"/"+column.getWidth());
        Border before = Renderer.current();
        Border border = new EmptyBorder(3,4,5,6);
        Renderer.replace(border);
        Renderer r = new Renderer();
        r.setForeground(Color.red);
        r.updateUI();
        r.addPropertyChangeListener(e -> System.out.println(e.getPropertyName()));
        r.getTableCellRendererComponent(table, "A", false, false, 0, 0);
        System.out.println((r.getBorder()==border)+"/"+(r.getForeground()==Color.red)+"/"+r.isOpaque());
        Renderer.replace(before);
    }
}
