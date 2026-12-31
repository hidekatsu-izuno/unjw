import java.util.*;
import javax.swing.*;
import javax.swing.table.*;

public class SwingTableSorter {
    static class Data extends DefaultTableModel {
        Data(){super(0, 2);}
        public Class<?> getColumnClass(int column){
            return column == 0 ? Integer.class : String.class;
        }
    }
    static void show(TableRowSorter<Data> sorter) {
        System.out.print(sorter.getViewRowCount()+"/"+sorter.getModelRowCount()+" ");
        for(int i=0;i<sorter.getViewRowCount();i++)
            System.out.print(sorter.convertRowIndexToModel(i)+" ");
        System.out.print("| ");
        for(int i=0;i<sorter.getModelRowCount();i++)
            System.out.print(sorter.convertRowIndexToView(i)+" ");
        System.out.println();
    }
    public static void main(String[] args){
        Data data = new Data();
        data.addRow(new Object[]{10,"b"});
        data.addRow(new Object[]{2,"c"});
        data.addRow(new Object[]{10,"a"});
        data.addRow(new Object[]{null,"d"});
        data.addRow(new Object[]{10,"a"});
        TableRowSorter<Data> s=new TableRowSorter<>(data);
        s.addRowSorterListener(e->System.out.println(e.getType()+" "+e.getPreviousRowCount()+" "+
            (e.getPreviousRowCount()==0?-1:e.convertPreviousRowIndexToModel(0))));
        System.out.println((s.getModel()==data)+" "+s.getMaxSortKeys()+" "+s.getSortsOnUpdates());
        show(s);
        s.toggleSortOrder(0);
        show(s);
        s.toggleSortOrder(0);
        show(s);
        s.setSortable(1,false);
        s.toggleSortOrder(1);
        System.out.println(s.getSortKeys().size()+" "+s.isSortable(1));
        s.setSortable(1,true);
        s.toggleSortOrder(1);
        s.toggleSortOrder(0);
        show(s);
        s.setRowFilter(RowFilter.numberFilter(RowFilter.ComparisonType.AFTER,3,0));
        show(s);
        s.setSortsOnUpdates(true);
        data.setValueAt(23,1,0);
        s.rowsUpdated(1,1,0);
        show(s);
        s.setRowFilter(null);
        s.setComparator(0,(Integer a,Integer b)->b.compareTo(a));
        s.sort();
        show(s);
        data.removeRow(0);
        s.rowsDeleted(0,0);
        show(s);
        data.addRow(new Object[]{2,"z"});
        s.rowsInserted(4,4);
        show(s);
        s.setSortKeys(null);
        show(s);
        s.setStringConverter(new TableStringConverter(){
            public String toString(TableModel model,int row,int column){
                return row==1?"match":null;
            }
        });
        s.setRowFilter(RowFilter.regexFilter("^match$"));
        show(s);
        s.setRowFilter(null);
        s.setModel(new Data());
        show(s);
        try{s.setMaxSortKeys(0);}catch(IllegalArgumentException e){System.out.println("max");}
        try{s.toggleSortOrder(2);}catch(IndexOutOfBoundsException e){System.out.println("bad column");}
        try{s.setSortKeys(Collections.singletonList(new RowSorter.SortKey(-1,SortOrder.ASCENDING)));}
        catch(IllegalArgumentException e){System.out.println("bad key");}
    }
}
