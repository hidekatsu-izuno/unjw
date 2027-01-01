import java.awt.*;
import java.awt.image.BufferedImage;
import javax.swing.*;
import javax.swing.plaf.basic.BasicComboBoxUI;
import javax.swing.plaf.metal.*;

public class SwingComboPaint {
    static class Delegate extends BasicComboBoxUI {
        void paintValue(Graphics g) {
            padding = new Insets(1,2,3,4);
            paintCurrentValue(g, new Rectangle(4,5,80,24),true);
        }
    }
    static class Cell extends JLabel {
        public void paint(Graphics g) { System.out.println(getWidth() + "/" + getHeight()); }
    }
    public static void main(String[] args) {
        JComboBox<Object> box = new JComboBox<>(new Object[]{"a","b"});
        Delegate ui = new Delegate();
        box.setUI(ui);
        Cell cell = new Cell();
        box.setRenderer((list,value,index,selected,focus) -> {
            cell.setText(value + "/" + index + "/" + selected + "/" + focus);
            return cell;
        });
        box.setSize(120,32);
        box.doLayout();
        Graphics g = new BufferedImage(120,32,BufferedImage.TYPE_INT_ARGB).getGraphics();
        ui.paintValue(g);
        System.out.println(cell.getText());
        ui.paint(g,box);
        System.out.println(cell.getText());
        g.dispose();
        MetalComboBoxButton button = new MetalComboBoxButton(box,new MetalComboBoxIcon(),
            true,new CellRendererPane(),new JList<>());
        button.setBorder(BorderFactory.createEmptyBorder(1,2,3,4));
        Dimension d = button.getMinimumSize();
        System.out.println((button.getComboBox() == box) + "/" + button.isIconOnly()
            + "/" + d.width + "/" + d.height);
    }
}
