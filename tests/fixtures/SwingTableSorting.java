import javax.swing.*;
import javax.swing.table.*;
import java.util.Arrays;
public class SwingTableSorting {
    static void show(JTable table) {
        System.out.println(table.getRowCount()+"/"+Arrays.toString(table.getSelectedRows())+"/"+table.getValueAt(0,0));
        for(int i=0;i<table.getRowCount();i++){
            int j=table.convertRowIndexToModel(i);
            System.out.println(j+"/"+table.convertRowIndexToView(j)+"/"+table.getValueAt(i,0));
        }
    }
    public static void main(String[] args) {
        DefaultTableModel dm=new DefaultTableModel(new Object[][]{{"z"},{"a"},{"f"}},new Object[]{"col"});
        JTable t=new JTable(dm);
        t.setAutoCreateRowSorter(true);
        System.out.println(t.getAutoCreateRowSorter()+"/"+t.getUpdateSelectionOnSort());
        TableRowSorter<?> sorter=(TableRowSorter<?>)t.getRowSorter();
        t.setRowSelectionInterval(0,0);
        sorter.toggleSortOrder(0);
        show(t);
        sorter.toggleSortOrder(0);
        show(t);
        t.setValueAt("b",1,0);
        System.out.println(dm.getValueAt(2,0));
        sorter.setRowFilter(RowFilter.regexFilter("[ab]"));
        show(t);
        sorter.setRowFilter(null);
        show(t);
        dm.insertRow(1,new Object[]{"c"});
        show(t);
        dm.removeRow(1);
        show(t);
        t.setUpdateSelectionOnSort(false);
        sorter.toggleSortOrder(0);
        show(t);
        t.setModel(new DefaultTableModel(2,2));
        System.out.println((t.getRowSorter()!=sorter)+"/"+t.getRowCount()+"/"+t.getSelectedRow());
        t.setAutoCreateRowSorter(false);
        System.out.println(t.getRowSorter()!=null);
        t.setRowSorter(null);
        System.out.println(t.convertRowIndexToView(-1)+"/"+t.getRowCount());
    }
}
