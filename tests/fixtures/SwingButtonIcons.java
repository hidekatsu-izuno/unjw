import java.awt.image.BufferedImage;
import javax.swing.*;
import javax.swing.plaf.UIResource;

public class SwingButtonIcons {
    static class View extends JToggleButton {
        int paints, layouts;
        public void repaint() { paints++; }
        public void revalidate() { layouts++; }
        void report() {
            System.out.println(layouts + "/" + paints);
            layouts = paints = 0;
        }
    }
    public static void main(String[] args) {
        ImageIcon a = new ImageIcon(new BufferedImage(5, 5, BufferedImage.TYPE_INT_ARGB));
        ImageIcon b = new ImageIcon(new BufferedImage(3, 3, BufferedImage.TYPE_INT_ARGB));
        View v = new View();
        v.layouts = v.paints = 0;
        v.setIcon(a);
        v.setPressedIcon(b);
        v.setSelectedIcon(a);
        v.report();
        Icon off = v.getDisabledIcon();
        Icon selected = v.getDisabledSelectedIcon();
        System.out.println((off instanceof UIResource) + "/" + (off == v.getDisabledIcon()));
        v.setIcon(b);
        System.out.println((off != v.getDisabledIcon()) + "/" + (selected == v.getDisabledSelectedIcon()));
        v.setSelectedIcon(null);
        System.out.println(v.getDisabledSelectedIcon() == v.getDisabledIcon());
        v.setDisabledIcon(a);
        v.setIcon(a);
        System.out.println(v.getDisabledIcon() == a);
        v.report();
        v.setSelected(true);
        v.setEnabled(false);
        v.layouts = v.paints = 0;
        v.setDisabledSelectedIcon(b);
        v.setDisabledSelectedIcon(b);
        v.report();
    }
}
