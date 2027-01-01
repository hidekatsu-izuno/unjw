import java.awt.*;
import java.text.DateFormat;
import java.text.NumberFormat;
import java.util.Date;
import java.util.Locale;
import java.util.TimeZone;
import javax.accessibility.*;
import javax.swing.*;
import javax.swing.table.*;

public class SwingTableRenderers {
    static class Mark implements Icon {
        public int getIconWidth() { return 5; }
        public int getIconHeight() { return 8; }
        public void paintIcon(Component c, Graphics g, int x, int y) {}
    }
    static JLabel render(JTable t, Class<?> type, Object value) {
        TableCellRenderer renderer = t.getDefaultRenderer(type);
        return (JLabel)renderer.getTableCellRendererComponent(t, value, false, false, 0, 0);
    }
    public static void main(String[] args) {
        Locale.setDefault(Locale.US);
        TimeZone.setDefault(TimeZone.getTimeZone("UTC"));
        JTable table = new JTable(1, 1);
        JLabel number = render(table, Integer.class, Integer.valueOf(12345));
        System.out.println(number.getText() + "/" + number.getHorizontalAlignment());
        System.out.println(number == table.getDefaultRenderer(Number.class));
        JLabel decimal = render(table, Double.class, Double.valueOf(1234.5678));
        System.out.println(decimal.getText().equals(NumberFormat.getInstance().format(1234.5678)));
        JLabel small = render(table, Float.class, Float.valueOf(12.5f));
        System.out.println((small != decimal) + "/" + small.getText() + "/" + small.getHorizontalAlignment());
        render(table, Double.class, null);
        System.out.println("empty/" + decimal.getText());
        Date date = new Date(43200000L);
        JLabel dateLabel = render(table, Date.class, date);
        System.out.println(dateLabel.getText().equals(DateFormat.getDateInstance().format(date)));
        Mark mark = new Mark();
        JLabel icon = render(table, Icon.class, mark);
        System.out.println((icon.getIcon() == mark) + "/" + icon.getHorizontalAlignment());
        System.out.println(icon != render(table, ImageIcon.class, mark));
        render(table, Icon.class, "not an icon");
        System.out.println(icon.getIcon() == null);
        table.setSelectionForeground(Color.blue);
        table.setSelectionBackground(Color.red);
        table.setForeground(Color.black);
        table.setBackground(Color.white);
        table.setComponentOrientation(ComponentOrientation.RIGHT_TO_LEFT);
        TableCellRenderer bool = table.getDefaultRenderer(Boolean.class);
        JCheckBox check = (JCheckBox)bool.getTableCellRendererComponent(table, Boolean.TRUE, true, false, 0, 0);
        System.out.println(check.isSelected() + "/" + check.isBorderPainted() + "/" + check.getHorizontalAlignment());
        System.out.println((check.getForeground() == Color.blue) + "/" + (check.getBackground() == Color.red));
        System.out.println(check.getComponentOrientation().isLeftToRight() + "/" + (check.getBorder() != null));
        bool.getTableCellRendererComponent(table, null, false, true, 0, 0);
        System.out.println(check.isSelected() + "/" + (check.getForeground() == Color.black) + "/" + (check.getBackground() == Color.white));
        AccessibleContext context = check.getAccessibleContext();
        System.out.println((context.getAccessibleRole() == AccessibleRole.CHECK_BOX) + "/" + (context.getAccessibleAction() == null));
        table.setDefaultRenderer(Number.class, null);
        System.out.println(table.getDefaultRenderer(Integer.class) == table.getDefaultRenderer(Object.class));
    }
}
