import java.awt.Component;
import java.awt.Container;
import java.awt.Window;
import java.awt.event.MouseEvent;
import java.util.concurrent.atomic.AtomicReference;
import javax.swing.*;

public class OptionalSwingDialogs {
    private static class Picker extends JFileChooser {
        JDialog create() { return createDialog(null); }
    }

    private static boolean hasPrompt(Container container) {
        for (Component child : container.getComponents()) {
            if (child instanceof JLabel label && "Prompt".equals(label.getText())
                    && label.getLabelFor() instanceof JTextField) return true;
            if (child instanceof Container nested && hasPrompt(nested)) return true;
        }
        return false;
    }

    // JDK-4474804, JDK-6542832
    static void resizeGlass(int key) {
        JFrame host = new JFrame();
        try {
            JDesktopPane desktop = new JDesktopPane();
            host.setContentPane(desktop);
            JInternalFrame child = new JInternalFrame("resize", true);
            child.setUI(new javax.swing.plaf.basic.BasicInternalFrameUI(child));
            desktop.add(child);
            child.setBounds(0, 0, 200, 120);
            child.setVisible(true);
            host.setSize(360, 220);
            host.setVisible(true);
            var glass = host.getGlassPane();
            var hand = java.awt.Cursor.getPredefinedCursor(java.awt.Cursor.HAND_CURSOR);
            glass.setCursor(hand);
            glass.setVisible(true);
            for (var listener : child.getMouseListeners()) {
                if (listener.getClass().getName().endsWith("$BorderListener")) {
                    listener.mousePressed(new MouseEvent(child, MouseEvent.MOUSE_PRESSED, 1L, 0,
                            1, 1, 1, false, key));
                    boolean resizing = glass.getCursor() != hand;
                    listener.mouseReleased(new MouseEvent(child, MouseEvent.MOUSE_RELEASED, 2L, 0,
                            1, 1, 1, false, key));
                    if (resizing != (key == MouseEvent.BUTTON1))
                        throw new AssertionError("resize button " + key);
                    if (!glass.isVisible() || glass.getCursor() != hand)
                        throw new AssertionError("glass lost");
                    return;
                }
            }
            throw new AssertionError("missing resize listener");
        } finally {
            host.dispose();
        }
    }

    public static void main(String[] args) throws Exception {
        AtomicReference<JDialog> chooser = new AtomicReference<>();
        AtomicReference<Window> owner = new AtomicReference<>();
        SwingUtilities.invokeAndWait(() -> {
            resizeGlass(MouseEvent.BUTTON3);
            resizeGlass(MouseEvent.BUTTON1);
        });
        // JDK-4515027
        SwingUtilities.invokeAndWait(() -> {
            JOptionPane pane = new JOptionPane("Prompt", JOptionPane.QUESTION_MESSAGE,
                    JOptionPane.OK_CANCEL_OPTION);
            pane.setWantsInput(true);
            JDialog dialog = pane.createDialog(null, "Title");
            try {
                if (!hasPrompt(pane) || !"Prompt".equals(dialog.getAccessibleContext().getAccessibleDescription()))
                    throw new AssertionError("input prompt");
            } finally {
                dialog.dispose();
            }
            // JDK-8371478. Open the chooser before WINDOW_CLOSED for the
            // option pane runs, as in back-to-back modal calls on the EDT.
            JDialog file = new Picker().create();
            chooser.set(file);
            owner.set(file.getOwner());
        });
        SwingUtilities.invokeAndWait(() -> {
            JDialog file = chooser.get();
            try {
                // JDK-6730932
                if (!file.getTitle().equals(file.getAccessibleContext().getAccessibleDescription()))
                    throw new AssertionError("missing chooser description");
            } finally {
                file.dispose();
            }
        });
        SwingUtilities.invokeAndWait(() -> {
            if (owner.get().isDisplayable()) {
                owner.get().dispose();
                throw new AssertionError("shared owner still displayable");
            }
        });
        System.out.println("PASS Swing dialogs");
    }
}
