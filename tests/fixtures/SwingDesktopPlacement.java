import java.awt.*;
import javax.swing.*;
public class SwingDesktopPlacement extends DefaultDesktopManager {
    static JInternalFrame frame() {
        JInternalFrame f = new JInternalFrame();
        f.getDesktopIcon().setPreferredSize(new Dimension(25, 12));
        return f;
    }
    static void show(Rectangle r) {
        System.out.println(r.x + "," + r.y + " " + r.width + "x" + r.height);
    }
    void check() {
        JDesktopPane p = new JDesktopPane();
        p.setSize(50, 80);
        JInternalFrame f = frame();
        show(getBoundsForIconOf(f));
        p.add(f);
        show(getBoundsForIconOf(f));
        for (int i=0; i<3; i++) {
            JInternalFrame other = frame();
            other.getDesktopIcon().setBounds(getBoundsForIconOf(f));
            p.add(other.getDesktopIcon());
            show(getBoundsForIconOf(f));
        }
        setPreviousBounds(f, new Rectangle(3, 2, 1, 4));
        show(getPreviousBounds(f));
        System.out.println(wasIcon(f));
        setWasIcon(f, Boolean.TRUE);
        setWasIcon(f, null);
        System.out.println(wasIcon(f));
    }
    public static void main(String[] args) { new SwingDesktopPlacement().check(); }
}
