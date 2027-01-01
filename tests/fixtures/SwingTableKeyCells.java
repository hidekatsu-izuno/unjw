import javax.swing.*;
import java.awt.event.ActionEvent;
public class SwingTableKeyCells {
    static void run(JTable t,String name) {
        t.getActionMap().get(name).actionPerformed(new ActionEvent(t,1001,name));
        ListSelectionModel rows=t.getSelectionModel(), cols=t.getColumnModel().getSelectionModel();
        System.out.println(name + "/" + rows.getLeadSelectionIndex() + "/" + cols.getLeadSelectionIndex()
            + "/" + rows.getAnchorSelectionIndex() + "/" + cols.getAnchorSelectionIndex() + "/"
            + t.getSelectedRowCount() + "/" + t.getSelectedColumnCount());
    }
    public static void main(String[] args) {
        JTable t = new JTable(5,4);
        t.setCellSelectionEnabled(true);
        run(t,"selectPreviousColumnCell");
        run(t,"selectNextColumnCell");
        run(t,"selectNextRowCell");
        run(t,"selectPreviousRowCell");
        t.setRowSelectionInterval(1,1);
        t.addRowSelectionInterval(3,3);
        t.setColumnSelectionInterval(0,0);
        t.addColumnSelectionInterval(2,2);
        run(t,"selectNextColumnCell");
        run(t,"selectNextRowCell");
        run(t,"selectPreviousColumnCell");
        run(t,"selectPreviousRowCell");
        run(t,"selectNextColumnChangeLead");
        run(t,"addToSelection");
        run(t,"toggleAndAnchor");
        run(t,"extendTo");
        run(t,"moveSelectionTo");
        t.editCellAt(0,0);
        ((JTextField)t.getEditorComponent()).setText("discarded");
        run(t,"cancel");
        System.out.println(t.isEditing()+"/"+t.getValueAt(0,0));
        t.editCellAt(0,0);
        ((JTextField)t.getEditorComponent()).setText("saved");
        run(t,"selectNextColumnCell");
        System.out.println(t.isEditing()+"/"+t.getValueAt(0,0));
    }
}
