import javax.swing.table.*;
import javax.swing.event.*;
import java.util.*;

public class SwingTableVectors extends DefaultTableModel {
    SwingTableVectors(Vector<Vector<Object>> data, Vector<String> columns){ super(data,columns); }
    public static void main(String[] args) {
        Vector<String> names=new Vector<>(Arrays.asList("item","cost"));
        Vector<Object> item=new Vector<>();
        item.add("pear");
        Vector<Vector<Object>> data=new Vector<>();
        data.add(item);
        SwingTableVectors m=new SwingTableVectors(data,names);
        System.out.println((m.dataVector==(Object)data)+" "+(m.columnIdentifiers==names)+" "+item.size());
        m.addTableModelListener(e->System.out.println(e.getFirstRow()+" "+e.getLastRow()+" "+e.getType()));
        m.setValueAt(12,0,1);
        System.out.println(item.get(1));
        item.set(0,"apple");
        System.out.println(m.getValueAt(0,0));
        Vector<Object> other=convertToVector(new Object[]{"grape",22,"extra"});
        m.insertRow(0,other);
        m.moveRow(0,0,1);
        System.out.println((data.get(1)==other)+" "+other.size()+" "+m.getValueAt(0,0));
        m.addRow((Vector<?>)null);
        System.out.println(((Vector<?>)m.getDataVector().lastElement()).size());
        m.addColumn("note",convertToVector(new Object[]{"fresh"}));
        System.out.println(names.lastElement()+" "+item.lastElement());
        data.add(null);
        m.newRowsAdded(new TableModelEvent(m,3,3));
        System.out.println(data.get(3).size());
        m.setColumnIdentifiers(new Vector<>(Arrays.asList("name","price")));
        System.out.println(item.size()+" "+m.findColumn("price"));
        m.setDataVector(convertToVector(new Object[][]{{"x","y"},{"z"}}),names);
        System.out.println(m.getValueAt(0,0)+" "+m.getValueAt(1,1));
        System.out.println(convertToVector((Object[])null)==null);
    }
}
