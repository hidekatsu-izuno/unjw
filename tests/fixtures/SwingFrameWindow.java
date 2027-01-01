import java.awt.*;
import javax.swing.*;
import javax.swing.event.*;
import javax.swing.plaf.InternalFrameUI;

public class SwingFrameWindow extends JInternalFrame {
    int opens;
    public Dimension getPreferredSize() { return new Dimension(180, 90); }
    void run() {
        System.out.println(isVisible() + " " + isRootPaneCheckingEnabled() + " " + getWarningString());
        JPanel child = new JPanel();
        setLayout(null);
        add(child);
        System.out.println((child.getParent() == getContentPane()) + " " + (getContentPane().getLayout() == null));
        remove(child);
        System.out.println(child.getParent() == null);
        setRootPane(new JRootPane());
        System.out.println(getRootPane().getParent() == this);
        setCursor(Cursor.getPredefinedCursor(Cursor.HAND_CURSOR));
        setCursor(Cursor.getPredefinedCursor(Cursor.E_RESIZE_CURSOR));
        System.out.println(getLastCursor().getType());
        setCursor(null);
        System.out.println(getLastCursor() == null);
        Icon icon = new ImageIcon();
        addPropertyChangeListener("frameIcon", e -> System.out.println(e.getNewValue() == icon));
        setFrameIcon(icon);
        System.out.println(getFrameIcon() == icon);
        setUI(new InternalFrameUI() {
            public void installUI(JComponent c) {
                System.out.println("checking " + isRootPaneCheckingEnabled());
            }
        });
        System.out.println(isRootPaneCheckingEnabled());
        pack();
        System.out.println(getWidth() + "x" + getHeight());
        addInternalFrameListener(new InternalFrameAdapter() {
            public void internalFrameOpened(InternalFrameEvent e) { opens++; }
        });
        show();
        hide();
        show();
        System.out.println(opens + " " + isVisible());
    }
    public static void main(String[] args) { new SwingFrameWindow().run(); }
}
