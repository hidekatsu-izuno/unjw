import java.awt.*;
import java.awt.image.BufferedImage;
import javax.swing.*;
import javax.swing.plaf.UIResource;
import javax.swing.plaf.synth.SynthComboBoxUI;

public class SwingSynthComboPaint {
    static class Delegate extends SynthComboBoxUI {
        void draw(Graphics g) {
            padding = new Insets(2, 5, 3, 6);
            paintCurrentValue(g, new Rectangle(3, 2, 80, 24), true);
        }
    }
    static class Cell extends JLabel implements UIResource {
        public void paint(Graphics g) {
            System.out.println(getName() + "/" + getText() + "/" + getWidth() + "/" + getHeight());
        }
    }
    public static void main(String[] args) throws Exception {
        UIManager.setLookAndFeel("javax.swing.plaf.nimbus.NimbusLookAndFeel");
        JComboBox<Object> box = new JComboBox<>(new Object[]{"a", "b"});
        Delegate delegate = new Delegate();
        box.setUI(delegate);
        Cell cell = new Cell();
        box.setRenderer((list, value, index, selected, focus) -> {
            cell.setText(value + "/" + index + "/" + selected + "/" + focus);
            return cell;
        });
        Graphics g = new BufferedImage(120, 32, BufferedImage.TYPE_INT_ARGB).getGraphics();
        delegate.draw(g);
        box.setSelectedIndex(1);
        delegate.draw(g);
        g.dispose();
    }
}
