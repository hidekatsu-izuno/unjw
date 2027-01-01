import java.awt.*;
import javax.swing.*;
import javax.swing.plaf.basic.BasicButtonUI;
import javax.swing.plaf.basic.BasicToggleButtonUI;

public class SwingButtonUIIcons {
    static class Marker implements Icon {
        final String id;
        Marker(String id) { this.id = id; }
        public int getIconWidth() { return 12; }
        public int getIconHeight() { return 12; }
        public void paintIcon(Component c, Graphics g, int x, int y) {
            System.out.println(id + "/" + x + "/" + y);
        }
    }
    static class Push extends BasicButtonUI {
        void draw(AbstractButton b) { paintIcon(null, b, new Rectangle(1, 2, 12, 12)); }
    }
    static class Toggle extends BasicToggleButtonUI {
        void draw(AbstractButton b) { paintIcon(null, b, new Rectangle(1, 2, 12, 12)); }
    }
    static void draw(AbstractButton b) {
        new Push().draw(b);
        new Toggle().draw(b);
    }
    public static void main(String[] args) {
        JButton b = new JButton(new Marker("normal"));
        b.setRolloverEnabled(true);
        b.setRolloverIcon(new Marker("roll"));
        b.setDisabledIcon(new Marker("disabled"));
        b.setSelected(true);
        b.setEnabled(false);
        draw(b);
        b.setEnabled(true);
        b.getModel().setRollover(true);
        draw(b);
        b.setSelectedIcon(new Marker("selected"));
        draw(b);
        b.setRolloverSelectedIcon(new Marker("roll-selected"));
        draw(b);
        b.getModel().setArmed(true);
        b.getModel().setPressed(true);
        draw(b);
        b.setPressedIcon(new Marker("pressed"));
        draw(b);
        b.setIcon(null);
        new Toggle().draw(b);
        b.setDisabledSelectedIcon(new Marker("disabled-selected"));
        b.setEnabled(false);
        draw(b);
    }
}
