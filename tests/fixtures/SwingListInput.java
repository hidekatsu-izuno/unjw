import javax.swing.*;
import java.awt.event.*;

public class SwingListInput {
    static void action(JList<String> list, String key) {
        Action a = list.getActionMap().get(key);
        a.actionPerformed(new ActionEvent(list, ActionEvent.ACTION_PERFORMED, key));
        System.out.println(key + "/" + list.getMinSelectionIndex() + "/" +
                list.getMaxSelectionIndex() + "/" + list.getAnchorSelectionIndex() +
                "/" + list.getLeadSelectionIndex());
    }
    public static void main(String[] args) throws Exception {
        JList<String> list = new JList<>(new String[]{"A","B","C","D","E","F"});
        list.setFixedCellWidth(30);
        list.setFixedCellHeight(12);
        list.setSize(90,36);
        System.out.println(list.getInputMap().get(KeyStroke.getKeyStroke("shift DOWN")));
        action(list,"selectNextRow");
        action(list,"selectNextRowExtendSelection");
        action(list,"selectLastRowChangeLead");
        action(list,"toggleAndAnchor");
        action(list,"selectFirstRow");
        action(list,"selectAll");
        action(list,"clearSelection");
        list.setLayoutOrientation(JList.HORIZONTAL_WRAP);
        list.setVisibleRowCount(2);
        action(list,"selectFirstRow");
        action(list,"selectNextColumn");
        action(list,"selectNextRow");
        UIManager.setLookAndFeel("javax.swing.plaf.nimbus.NimbusLookAndFeel");
        list.updateUI();
        action(list,"selectPreviousRow");
    }
}
