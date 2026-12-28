import java.awt.Component;
import java.awt.Container;
import java.awt.Window;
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

    public static void main(String[] args) throws Exception {
        AtomicReference<JDialog> chooser = new AtomicReference<>();
        AtomicReference<Window> owner = new AtomicReference<>();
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
