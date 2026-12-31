import javax.swing.table.*;
public class SwingTableData {
    static void show(DefaultTableModel m) {
        System.out.print(m.getRowCount()+"x"+m.getColumnCount());
        for(int c=0;c<m.getColumnCount();c++) {
            System.out.print(" "+m.getColumnName(c)+":");
            for(int r=0;r<m.getRowCount();r++) System.out.print(m.getValueAt(r,c)+",");
        }
        System.out.println();
    }
    public static void main(String[] args){
        String[] names={"first",null,"last"};
        String[][] rows={{"one"},{"two","three","four","extra"},null};
        DefaultTableModel m=new DefaultTableModel(rows,names);
        names[0]="replaced";
        rows[0][0]="replaced";
        show(m);
        System.out.println(m.findColumn("B")+" "+m.findColumn("last")+" "+m.findColumn("replaced"));
        System.out.println(m.getColumnName(-1)+"/"+m.getColumnName(25)+"/"+m.getColumnName(26)+"/"+m.getColumnName(702));
        m.addTableModelListener(e->System.out.println(e.getFirstRow()+" "+e.getLastRow()+" "+e.getColumn()));
        m.addColumn(22,new Integer[]{1,2,3,4});
        show(m);
        m.setColumnCount(2);
        m.setColumnCount(4);
        show(m);
        m.setColumnIdentifiers(new Object[]{"new",null});
        m.addColumn("next");
        show(m);
        m.setDataVector(new Object[][]{{1,2},{3,4}},new Object[]{"a","b"});
        show(m);
        show(new DefaultTableModel(names,2));
        show(new DefaultTableModel((Object[][])null,(Object[])null));
    }
}
