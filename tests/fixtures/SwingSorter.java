import javax.swing.*;
import javax.swing.event.*;
import java.util.*;

public class SwingSorter extends RowSorter<String> {
    public String getModel(){return "model";}
    public int getModelRowCount(){return 3;}
    public int getViewRowCount(){return 3;}
    public int convertRowIndexToModel(int i){return i;}
    public int convertRowIndexToView(int i){return i;}
    public void setSortKeys(List<? extends SortKey> keys){}
    public List<? extends SortKey> getSortKeys(){return Collections.emptyList();}
    public void toggleSortOrder(int i){fireSortOrderChanged();}
    public void modelStructureChanged(){}
    public void allRowsChanged(){fireRowSorterChanged(new int[]{2,0,1});}
    public void rowsInserted(int a,int b){}
    public void rowsDeleted(int a,int b){}
    public void rowsUpdated(int a,int b){}
    public void rowsUpdated(int a,int b,int c){}
    static void show(RowSorterEvent e){
        System.out.print(e.getType() + " " + e.getSource().getModel() + " ");
        for(int i=-1;i<=e.getPreviousRowCount();i++)System.out.print(e.convertPreviousRowIndexToModel(i)+"/");
        System.out.println();
    }
    public static void main(String[] args){
        SwingSorter sorter=new SwingSorter();
        RowSorterListener observer=SwingSorter::show;
        sorter.addRowSorterListener(observer);
        sorter.addRowSorterListener(e -> System.out.println(e.getSource()==sorter));
        sorter.toggleSortOrder(0);
        sorter.allRowsChanged();
        sorter.removeRowSorterListener(observer);
        sorter.allRowsChanged();
        SortKey key=new SortKey(1,SortOrder.DESCENDING);
        SortKey other=new SortKey(1,SortOrder.valueOf("DESCENDING"));
        System.out.println(key.getColumn()+" "+key.getSortOrder()+" "+key.equals(other)+" "+
            (key.hashCode()==other.hashCode())+" "+key.equals(new SortKey(2,SortOrder.DESCENDING)));
        try{new SortKey(0,null);}catch(IllegalArgumentException ex){System.out.println("no order");}
        try{new RowSorterEvent(sorter,null,null);}catch(IllegalArgumentException ex){System.out.println("no type");}
    }
}
