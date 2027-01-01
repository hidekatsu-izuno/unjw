import java.awt.*;
import java.awt.event.*;
import javax.swing.*;
import javax.swing.table.*;

public class SwingTableHeaderKeys {
    static void key(JTableHeader h, String key) {
        Object name = h.getInputMap(JComponent.WHEN_ANCESTOR_OF_FOCUSED_COMPONENT).get(KeyStroke.getKeyStroke(key));
        System.out.println(name);
        Action a = h.getActionMap().get(name);
        a.actionPerformed(new ActionEvent(h, ActionEvent.ACTION_PERFORMED, key));
    }
    static void state(JTable table) {
        for (int i = 0; i < table.getColumnCount(); i++) {
            TableColumn c = table.getColumnModel().getColumn(i);
            System.out.print(c.getModelIndex() + "/" + c.getWidth() + " ");
        }
        System.out.println();
    }
    public static void main(String[] args) throws Exception {
        JTable t = new JTable(2, 3);
        t.setAutoCreateRowSorter(true);
        JTableHeader h = t.getTableHeader();
        state(t);
        key(h, "RIGHT");
        key(h, "alt shift RIGHT");
        state(t);
        key(h, "alt LEFT");
        state(t);
        key(h, "SPACE");
        RowSorter.SortKey first = t.getRowSorter().getSortKeys().get(0);
        System.out.println(first.getColumn() + "/" + first.getSortOrder());
        h.setComponentOrientation(ComponentOrientation.RIGHT_TO_LEFT);
        key(h, "LEFT");
        key(h, "alt shift RIGHT");
        state(t);
        key(h, "alt LEFT");
        state(t);
        UIManager.setLookAndFeel("javax.swing.plaf.nimbus.NimbusLookAndFeel");
        h.updateUI();
        key(h, "LEFT");
        key(h, "alt shift LEFT");
        state(t);
    }
}
