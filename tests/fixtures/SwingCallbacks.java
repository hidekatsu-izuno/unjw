import java.awt.Graphics;
import java.awt.event.ActionEvent;
import java.beans.PropertyChangeListener;
import javax.swing.Action;
import javax.swing.Icon;
import javax.swing.plaf.synth.SynthContext;
import javax.swing.plaf.synth.SynthIcon;

public class SwingCallbacks {
    static final class Command implements Action {
        boolean enabled;
        public boolean isEnabled() { return enabled; }
        public void setEnabled(boolean b) { enabled = b; }
        public void actionPerformed(ActionEvent e) { }
        public Object getValue(String k) { return null; }
        public void putValue(String k, Object v) { }
        public void addPropertyChangeListener(PropertyChangeListener l) { }
        public void removePropertyChangeListener(PropertyChangeListener l) { }
    }

    static class Image implements SynthIcon {
        public int getIconWidth(SynthContext c) { return c == null ? 8 : 10; }
        public int getIconHeight(SynthContext c) { return 12; }
        public void paintIcon(SynthContext c, Graphics g, int x, int y, int w, int h) {
            System.out.println(c == null);
            System.out.println(x + y + w + h);
        }
    }

    public static void main(String[] args) {
        Action command = new Command();
        System.out.println(command.accept(null));
        command.setEnabled(true);
        System.out.println(command.accept(command));
        Icon icon = new Image();
        System.out.println(icon.getIconWidth());
        System.out.println(icon.getIconHeight());
        icon.paintIcon(null, null, 2, 3);
        Icon custom = new Image() {
            public int getIconWidth() { return 30; }
        };
        custom.paintIcon(null, null, -3, 5);
    }
}
