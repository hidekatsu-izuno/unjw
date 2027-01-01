import java.awt.*;
import javax.swing.*;
import javax.swing.plaf.basic.BasicComboBoxUI;

public class SwingComboLayout {
    static class Delegate extends BasicComboBoxUI {
        protected Insets getInsets() { return new Insets(2,3,4,5); }
        protected JButton createArrowButton() {
            JButton arrow = new JButton();
            arrow.setPreferredSize(new Dimension(17,9));
            arrow.setBorder(BorderFactory.createEmptyBorder(1,2,3,4));
            return arrow;
        }
        void layout(boolean square) {
            squareButton = square;
            comboBox.doLayout();
            Rectangle r = rectangleForCurrentValue();
            System.out.println(arrowButton.getX() + "/" + arrowButton.getY() + "/" +
                arrowButton.getWidth() + "/" + arrowButton.getHeight());
            System.out.println(r.x + "/" + r.y + "/" + r.width + "/" + r.height);
        }
        void sizes() {
            Dimension display = getDisplaySize();
            Dimension min = getMinimumSize(comboBox);
            System.out.println(display.width + "/" + display.height + "/" + min.width + "/" + min.height);
            min.width = 99;
            System.out.println(getPreferredSize(comboBox).width + "/" + getMaximumSize(comboBox).height);
        }
    }
    public static void main(String[] args) {
        JComboBox<Object> box = new JComboBox<>(new Object[]{"a","wide"});
        box.setRenderer((list,value,index,selected,focus) -> {
            JLabel cell = new JLabel();
            cell.setPreferredSize(new Dimension("wide".equals(value) ? 40 : 10,13));
            return cell;
        });
        Delegate ui = new Delegate();
        box.setUI(ui);
        box.setSize(150,36);
        ui.layout(true);
        ui.sizes();
        box.setComponentOrientation(ComponentOrientation.RIGHT_TO_LEFT);
        ui.layout(false);
        box.setPrototypeDisplayValue("a");
        ui.sizes();
    }
}
