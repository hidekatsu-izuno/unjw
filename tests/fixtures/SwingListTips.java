import java.awt.*;
import java.awt.event.*;
import javax.swing.*;

public class SwingListTips extends JLabel implements ListCellRenderer<String> {
    public Component getListCellRendererComponent(JList<? extends String> list, String value,
            int index, boolean selected, boolean focused) {
        System.out.println(value + "/" + index + "/" + selected + "/" + focused);
        return this;
    }
    public String getToolTipText(MouseEvent e) {
        if (e.getX() == 0) return null;
        return (e.getSource() == this) + "/" + e.getX() + "/" + e.getY() + "/" + e.getXOnScreen();
    }
    static void tip(JList<String> list, int x, int y) {
        System.out.println(list.getToolTipText(new MouseEvent(list, MouseEvent.MOUSE_MOVED,
            12L, 0, x, y, 200, 300, 1, false, 0)));
    }
    public static void main(String[] args) {
        JList<String> list = new JList<>(new String[]{"abc","def"});
        list.setFixedCellHeight(18);
        list.setFixedCellWidth(70);
        list.setSize(70, 80);
        list.setSelectedIndex(1);
        list.setCellRenderer(new SwingListTips());
        list.setToolTipText("default");
        tip(list, 15, 22);
        tip(list, 0, 10);
        tip(list, 5, 52);
        System.out.println(list.getToolTipText(null));
    }
}
