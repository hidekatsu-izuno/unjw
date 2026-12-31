import javax.swing.DefaultListSelectionModel;
import javax.swing.ListSelectionModel;
import javax.swing.event.ListSelectionListener;

public class SwingIntervals {
    static void show(ListSelectionModel m) {
        System.out.print(m.getSelectionMode() + " " + m.getAnchorSelectionIndex() +
            "/" + m.getLeadSelectionIndex() + " " + m.getMinSelectionIndex() +
            "/" + m.getMaxSelectionIndex() + " " + m.isSelectionEmpty());
        for (int i = 0; i <= m.getMaxSelectionIndex(); i++)
            if (m.isSelectedIndex(i)) System.out.print(" " + i);
        System.out.println();
    }
    public static void main(String[] args) throws Exception {
        DefaultListSelectionModel model = new DefaultListSelectionModel();
        ListSelectionListener listener = e -> System.out.println(
            (e.getSource() == model) + " " + e.getFirstIndex() + "-" +
            e.getLastIndex() + " " + e.getValueIsAdjusting() + " " + model.getLeadSelectionIndex());
        ListSelectionModel m = model;
        m.addListSelectionListener(listener);
        show(m);
        m.setValueIsAdjusting(true);
        m.setSelectionInterval(4, 2);
        m.addSelectionInterval(8, 10);
        m.removeSelectionInterval(3, 3);
        show(m);
        m.setValueIsAdjusting(false);
        m.insertIndexInterval(4, 2, true);
        m.removeIndexInterval(2, 1);
        show(m);
        m.setSelectionMode(ListSelectionModel.SINGLE_INTERVAL_SELECTION);
        m.addSelectionInterval(6, 8);
        m.setLeadSelectionIndex(10);
        model.moveLeadSelectionIndex(7);
        m.setAnchorSelectionIndex(7);
        m.setLeadSelectionIndex(5);
        show(m);
        m.setSelectionMode(ListSelectionModel.SINGLE_SELECTION);
        m.setSelectionInterval(2, 8);
        m.setSelectionInterval(-1, 7);
        show(m);
        model.setLeadAnchorNotificationEnabled(false);
        m.setAnchorSelectionIndex(1);
        show(m);
        DefaultListSelectionModel copy = (DefaultListSelectionModel)model.clone();
        copy.clearSelection();
        show(copy);
        show(m);
        m.clearSelection();
        m.removeListSelectionListener(listener);
        System.out.println(model.getListSelectionListeners().length);
        try { m.setSelectionMode(3); } catch (IllegalArgumentException ok) { System.out.println("mode"); }
        try { m.removeIndexInterval(-2, 1); } catch (IndexOutOfBoundsException ok) { System.out.println("bounds"); }
    }
}
