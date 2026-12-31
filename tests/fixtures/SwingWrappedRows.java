import java.util.*;
import javax.swing.*;

public class SwingWrappedRows extends DefaultRowSorter<String[],String> {
    static class Wrapper extends ModelWrapper<String[],String> {
        final String[] data;
        Wrapper(String... data){this.data=data;}
        public String[] getModel(){return data;}
        public int getRowCount(){return data.length;}
        public int getColumnCount(){return 1;}
        public Object getValueAt(int row,int col){return data[row];}
        public String getIdentifier(int row){return "key"+row;}
    }
    SwingWrappedRows(){setModelWrapper(new Wrapper("c","b",null,"a","b"));}
    void show(){
        System.out.print(getViewRowCount()+":");
        for(int i=0;i<getViewRowCount();i++)
            System.out.print(" "+convertRowIndexToModel(i));
        System.out.println();
    }
    public static void main(String[] args){
        SwingWrappedRows s=new SwingWrappedRows();
        System.out.println((s.getModel()==s.getModelWrapper().getModel())+" "+s.useToString(0));
        s.setRowFilter(new RowFilter<String[],String>(){
            public boolean include(Entry<? extends String[],? extends String> e) {
                return e.getModel().length>0 && e.getValueCount()==1 &&
                    !"key1".equals(e.getIdentifier()) && !e.getStringValue(0).isEmpty();
            }
        });
        s.show();
        List<SortKey> keys=new ArrayList<>();
        keys.add(new SortKey(0,SortOrder.ASCENDING));
        s.setSortKeys(keys);
        keys.clear();
        s.show();
        System.out.println(s.getSortKeys().size());
        try{s.getSortKeys().clear();}catch(UnsupportedOperationException e){System.out.println("immutable");}
        s.setRowFilter(null);
        s.show();
        s.setModelWrapper(new Wrapper("z","a"));
        s.show();
        try{s.setModelWrapper(null);}catch(IllegalArgumentException e){System.out.println("null");}
    }
}
