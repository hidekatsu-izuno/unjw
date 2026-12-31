import javax.swing.*;
import javax.swing.plaf.basic.BasicComboPopup;
import java.awt.event.MouseEvent;

public class SwingComboPopup {
    static class Popup extends BasicComboPopup {
        Popup(JComboBox<Object> combo) { super(combo); }
        void showState() {
            System.out.println((list.getModel() == comboBox.getModel()) + "/" +
                (list.getCellRenderer() == comboBox.getRenderer()) + "/" + list.getSelectedIndex() + "/" +
                (scroller.getViewport().getView() == list) + "/" + isLightWeightPopupEnabled());
        }
    }
    public static void main(String[] args) {
        JComboBox<Object> box = new JComboBox<>(new Object[]{"A", "B"});
        Popup p = new Popup(box);
        p.showState();
        System.out.println(p.getName() + "/" + p.getList().getName() + "/" + p.getComponentCount());
        System.out.println((p.getMouseListener() != null) + "/" +
            (p.getMouseListener() == p.getMouseMotionListener()) + "/" + (p.getKeyListener() == null));
        box.setSelectedIndex(1);
        box.setLightWeightPopupEnabled(false);
        p.showState();
        box.setModel(new DefaultComboBoxModel<>(new Object[]{"X", "Y", "Z"}));
        box.setRenderer(new DefaultListCellRenderer());
        box.setSelectedIndex(2);
        p.showState();
        p.getList().setSelectedIndex(1);
        p.getMouseListener().mouseReleased(new MouseEvent(p.getList(), MouseEvent.MOUSE_RELEASED,
            1234L, 0, 2, 3, 1, false, MouseEvent.BUTTON1));
        System.out.println(box.getSelectedItem());
        p.uninstallingUI();
        box.setSelectedIndex(0);
        System.out.println(p.getList().getModel().getSize());
    }
}
