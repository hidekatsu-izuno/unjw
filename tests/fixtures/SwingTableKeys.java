import java.awt.ComponentOrientation;
import java.awt.event.ActionEvent;
import javax.swing.*;
import javax.swing.plaf.basic.BasicTableUI;

public class SwingTableKeys {
    static void key(JTable t,String stroke) {
        KeyStroke k = KeyStroke.getKeyStroke(stroke);
        Object name = t.getInputMap(JComponent.WHEN_ANCESTOR_OF_FOCUSED_COMPONENT).get(k);
        Action action = t.getActionMap().get(name);
        System.out.println(stroke + "/" + name + "/" + (action != null));
    }
    static void run(JTable t,String name) {
        Action action = t.getActionMap().get(name);
        action.actionPerformed(new ActionEvent(t,ActionEvent.ACTION_PERFORMED,name));
        ListSelectionModel r = t.getSelectionModel();
        ListSelectionModel c = t.getColumnModel().getSelectionModel();
        System.out.println(name + "/" + r.getLeadSelectionIndex() + "/" + c.getLeadSelectionIndex()
            + "/" + t.getSelectedRowCount() + "/" + t.getSelectedColumnCount());
    }
    public static void main(String[] args) {
        JTable t = new JTable(5,4);
        t.setCellSelectionEnabled(true);
        key(t,"RIGHT");
        key(t,"ctrl KP_LEFT");
        key(t,"ctrl shift DOWN");
        key(t,"shift ENTER");
        key(t,"F2");
        key(t,"F8");
        key(t,"ctrl C");
        key(t,"ctrl V");
        key(t,"ctrl X");
        run(t,"selectNextRow");
        run(t,"selectNextColumn");
        run(t,"selectNextRowExtendSelection");
        run(t,"selectNextColumnChangeLead");
        run(t,"selectLastColumnExtendSelection");
        run(t,"selectLastRow");
        run(t,"selectFirstColumn");
        run(t,"selectFirstRowExtendSelection");
        run(t,"selectAll");
        run(t,"clearSelection");
        t.setComponentOrientation(ComponentOrientation.RIGHT_TO_LEFT);
        t.setUI(new BasicTableUI());
        key(t,"RIGHT");
        key(t,"ctrl shift LEFT");
        key(t,"DOWN");
        key(t,"ctrl PAGE_UP");
        InputMap app = t.getInputMap(JComponent.WHEN_ANCESTOR_OF_FOCUSED_COMPONENT);
        app.put(KeyStroke.getKeyStroke("UP"), "local");
        t.setUI(null);
        System.out.println(app.get(KeyStroke.getKeyStroke("UP")) + "/" +
            (SwingUtilities.getUIInputMap(t,JComponent.WHEN_ANCESTOR_OF_FOCUSED_COMPONENT) == null) + "/" +
            (SwingUtilities.getUIActionMap(t) == null));
    }
}
