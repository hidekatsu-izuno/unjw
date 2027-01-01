import javax.swing.event.*;
import javax.swing.table.*;

public class SwingTableModelRegistry extends AbstractTableModel implements TableModelListener {
    public int getColumnCount() { return 1; }
    public int getRowCount() { return 3; }
    public Object getValueAt(int row, int col) { return row; }
    public void tableChanged(TableModelEvent e) { System.out.println(e.getFirstRow()+"/"+e.getLastRow()); }
    public static void main(String[] args) {
        SwingTableModelRegistry t = new SwingTableModelRegistry();
        t.addTableModelListener(t);
        System.out.println(t.listenerList.getListenerCount(TableModelListener.class));
        t.listenerList.add(TableModelListener.class, t);
        System.out.println(t.getTableModelListeners().length);
        t.fireTableRowsUpdated(1,2);
        t.removeTableModelListener(t);
        t.fireTableCellUpdated(2,0);
        t.listenerList.remove(TableModelListener.class,t);
        System.out.println(t.getListeners(TableModelListener.class).length);
        t.fireTableRowsUpdated(0,1);
    }
}
