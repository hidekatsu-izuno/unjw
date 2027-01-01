import java.util.Arrays;
import javax.swing.*;
import javax.swing.table.*;
import javax.swing.event.*;

public class SwingTableModels extends JTable {
    public SwingTableModels(TableModel m) {super(m);}
    public void addColumn(TableColumn col) {
        super.addColumn(col);
        System.out.println("add/"+col.getHeaderValue());
    }
    public void tableChanged(TableModelEvent e) {
        if (e != null) System.out.println("model/"+e.getFirstRow()+"/"+e.getLastRow()+"/"+e.getType());
        super.tableChanged(e);
    }
    static void show(JTable t) {
        System.out.println(t.getRowCount()+"/"+t.getColumnCount()+"/"+t.getAutoCreateColumnsFromModel()
            +"/"+Arrays.toString(t.getSelectedRows())+"/"+t.getSelectionModel().getAnchorSelectionIndex()
            +"/"+t.getColumnModel().getSelectionModel().getLeadSelectionIndex());
    }
    public static void main(String[] args) {
        DefaultTableModel a=new DefaultTableModel(4,2), b=new DefaultTableModel(2,1);
        JTable t=new SwingTableModels(a);
        t.setRowSelectionInterval(2,3);
        t.setColumnSelectionInterval(0,0);
        t.setModel(a);
        t.setValueAt("value",0,0);
        show(t);
        a.insertRow(0,new Object[]{"x","y"});
        show(t);
        a.removeRow(1);
        show(t);
        a.fireTableDataChanged();
        show(t);
        t.setAutoCreateColumnsFromModel(false);
        a.addColumn("City");
        show(t);
        t.setAutoCreateColumnsFromModel(true);
        t.moveColumn(2,0);
        System.out.println(t.getColumn("City").getModelIndex()+"/"+t.convertColumnIndexToView(0)+"/"+t.convertColumnIndexToView(8));
        t.removeColumn(t.getColumn("B"));
        show(t);
        t.setModel(b);
        a.addColumn("old");
        show(t);
        System.out.println(a.getTableModelListeners().length+"/"+b.getTableModelListeners().length);
        t.tableChanged(null);
        try { t.setModel(null); } catch(IllegalArgumentException e){System.out.println("null model");}
    }
}
