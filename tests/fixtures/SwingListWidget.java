import javax.swing.*;
import javax.swing.text.Position;
import java.util.*;

public class SwingListWidget {
    static void show(JList<String> list) {
        System.out.println(list.getSelectedIndex()+"/"+list.getSelectedValue()+"/"+Arrays.toString(list.getSelectedIndices()));
        System.out.println(list.getSelectedValuesList()+"/"+Arrays.toString(list.getSelectedValues()));
    }
    public static void main(String[] args) {
        String[] items={"alpha","beta","BRAVO","delta","echo"};
        JList<String> list=new JList<>(items);
        System.out.println(list.getUIClassID()+"/"+list.getUI().getClass().getName()+"/"+list.getSelectionMode());
        System.out.println(list.getVisibleRowCount()+"/"+list.getFixedCellWidth()+"/"+list.getFixedCellHeight()+"/"+list.getLayoutOrientation());
        System.out.println(list.getAutoscrolls()+"/"+list.isOpaque()+"/"+list.getDropMode());
        System.out.println(list.getModel().getSize()+"/"+list.getModel().getElementAt(1));
        items[1]="Beta";
        list.addListSelectionListener(e->System.out.println("event "+(e.getSource()==list)+"/"+e.getFirstIndex()+"/"+e.getLastIndex()+"/"+e.getValueIsAdjusting()));
        list.setValueIsAdjusting(true);
        list.setSelectedIndices(new int[]{3,1,9,4});
        list.setValueIsAdjusting(false);
        show(list);
        list.setSelectedIndex(10);
        list.setSelectedValue("BRAVO",false);
        show(list);
        System.out.println(list.getNextMatch("b",3,Position.Bias.Backward));
        System.out.println(list.getNextMatch("be",3,Position.Bias.Forward));
        ListSelectionModel old=list.getSelectionModel();
        list.setSelectionModel(new DefaultListSelectionModel());
        old.setSelectionInterval(0,4);
        list.setSelectionInterval(1,2);
        list.removeSelectionInterval(1,1);
        show(list);
        Vector<String> vector=new Vector<>();
        vector.add("zeta");
        list.setListData(vector);
        vector.add("eta");
        list.setSelectedIndex(1);
        show(list);
        list.setSelectedValue(null,false);
        show(list);
        list.setLayoutOrientation(JList.HORIZONTAL_WRAP);
        list.setVisibleRowCount(-3);
        list.setDropMode(DropMode.INSERT);
        System.out.println(list.getVisibleRowCount()+"/"+list.getLayoutOrientation()+"/"+list.getDropMode());
        try { list.setLayoutOrientation(9); } catch(IllegalArgumentException ex){System.out.println(ex.getMessage());}
        try { list.setModel(null); } catch(IllegalArgumentException ex){System.out.println(ex.getMessage());}
    }
}
