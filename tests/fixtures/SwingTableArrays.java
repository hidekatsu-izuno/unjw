import javax.swing.*;
import javax.swing.event.*;
import java.util.Vector;
public class SwingTableArrays implements TableModelListener {
    public void tableChanged(TableModelEvent e) {
        System.out.println(e.getFirstRow()+"/"+e.getColumn()+"/"+e.getType());
    }
    public static void main(String[] args) {
        Object[][] data = {new Object[]{"a", 2}, new String[]{"x"}};
        Object[] names = {"left","right"};
        JTable t = new JTable(data, names);
        t.getModel().addTableModelListener(new SwingTableArrays());
        names[1] = "edit";
        data[0][0] = "changed";
        System.out.println(t.getColumnName(1)+"/"+t.getValueAt(0,0)+"/"+t.isCellEditable(1,0));
        t.setValueAt("updated",0,1);
        System.out.println(data[0][1]);
        try { t.getValueAt(1,1); } catch(ArrayIndexOutOfBoundsException ex) { System.out.println("ragged"); }
        try { t.setValueAt(Integer.valueOf(7),1,0); } catch(ArrayStoreException ex) {System.out.println("type");}
        Vector<Vector<String>> rows = new Vector<Vector<String>>();
        Vector<String> row = new Vector<String>(), labels = new Vector<String>();
        row.add("old");
        rows.add(row);
        labels.add("first");
        JTable vector = new JTable(rows, labels);
        vector.setValueAt("new",0,0);
        System.out.println(row.get(0)+"/"+vector.getColumnName(0));
    }
}
