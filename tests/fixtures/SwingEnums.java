import javax.swing.*;
import javax.swing.event.RowSorterEvent;
import javax.swing.text.html.FormSubmitEvent;

public class SwingEnums {
    static void show(Enum<?>[] values) {
        for (Enum<?> e:values) System.out.print(e.ordinal()+"="+e.name()+" ");
        System.out.println();
    }
    public static void main(String[] args){
        show(SortOrder.values());
        System.out.println(DropMode.valueOf("ON"));
        show(DropMode.values());
        show(RowSorterEvent.Type.values());
        show(RowFilter.ComparisonType.values());
        show(JTable.PrintMode.values());
        show(GroupLayout.Alignment.values());
        show(LayoutStyle.ComponentPlacement.values());
        show(SwingWorker.StateValue.values());
        show(FormSubmitEvent.MethodType.values());
        SortOrder.values()[0]=null;
        System.out.println(SortOrder.values()[0]==SortOrder.ASCENDING);
        System.out.println(DropMode.valueOf("INSERT_ROWS")==DropMode.INSERT_ROWS);
        try{SortOrder.valueOf("bad");}catch(IllegalArgumentException e){System.out.println("bad");}
        try{SortOrder.valueOf(null);}catch(NullPointerException e){System.out.println("null");}
    }
}
