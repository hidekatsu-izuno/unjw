import javax.swing.table.*;
import javax.swing.event.*;
import java.util.Arrays;

public class SwingColumns implements TableColumnModelListener {
    public void columnAdded(TableColumnModelEvent e){ log("+", e); }
    public void columnMoved(TableColumnModelEvent e){ log(">", e); }
    public void columnRemoved(TableColumnModelEvent e){ log("-", e); }
    public void columnMarginChanged(ChangeEvent e){ System.out.println("width " + ((TableColumnModel)e.getSource()).getTotalColumnWidth()); }
    public void columnSelectionChanged(ListSelectionEvent e){ System.out.println("selection " + e.getFirstIndex() + "/" + e.getLastIndex()); }
    static void log(String op,TableColumnModelEvent e){System.out.println(op + e.getFromIndex() + "/" + e.getToIndex());}
    static void show(TableColumnModel model){
        System.out.println(model.getColumnCount() + "/" + model.getTotalColumnWidth() + " " +
            Arrays.toString(model.getSelectedColumns()) + " " + model.getSelectedColumnCount());
    }
    public static void main(String[] args) {
        DefaultTableColumnModel model = new DefaultTableColumnModel();
        SwingColumns observer = new SwingColumns();
        model.addColumnModelListener(observer);
        TableColumn first = new TableColumn(3,10);
        first.addPropertyChangeListener(e -> System.out.println(e.getPropertyName() + "=" + e.getNewValue()));
        first.setHeaderValue("title");
        first.setMaxWidth(100);
        first.setPreferredWidth(80);
        first.setWidth(-1);
        first.setMinWidth(50);
        first.setMaxWidth(55);
        first.setResizable(false);
        System.out.println(first.getIdentifier() + " " + first.getModelIndex() + " " + first.getWidth() + " " +
            first.getPreferredWidth() + " " + first.getResizable());
        model.addColumn(first);
        model.addColumn(new TableColumn(1));
        model.addColumn(new TableColumn(2,20));
        show(model);
        first.setWidth(99);
        model.setColumnMargin(3);
        System.out.println(model.getColumnIndex("title") + " " + model.getColumnMargin() + " " + model.getColumnIndexAtX(-1) +
            " " + model.getColumnIndexAtX(54) + " " + model.getColumnIndexAtX(55) + " " + model.getColumnIndexAtX(150));
        model.setColumnSelectionAllowed(true);
        model.getSelectionModel().setSelectionInterval(0,0);
        model.moveColumn(0,2);
        show(model);
        System.out.println(model.getColumnIndex("title") + " " + model.getColumnSelectionAllowed());
        model.moveColumn(1,1);
        model.removeColumn(first);
        show(model);
        model.removeColumnModelListener(observer);
        model.removeColumn(model.getColumn(0));
        show(model);
        try {model.moveColumn(-1,1);}catch(IllegalArgumentException ex){System.out.println("bad move");}
        try {model.getColumnIndex("missing");}catch(IllegalArgumentException ex){System.out.println("missing");}
    }
}
