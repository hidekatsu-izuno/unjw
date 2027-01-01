import java.awt.Component;
import javax.swing.*;
import javax.swing.plaf.basic.BasicDesktopIconUI;
import javax.swing.plaf.metal.MetalDesktopIconUI;

public class SwingDesktopIconUI {
    static class Delegate extends BasicDesktopIconUI {
        void describe(JInternalFrame owner) {
            System.out.println((frame == owner) + "/" + (desktopIcon == owner.getDesktopIcon())
                    + "/" + (iconPane == null ? "-" : iconPane.getClass().getName()));
        }
    }

    public static void main(String[] args) throws Exception {
        JInternalFrame frame = new JInternalFrame("Editor", true, true, true, true);
        JInternalFrame.JDesktopIcon icon = frame.getDesktopIcon();
        System.out.println(icon.getUI().getClass().getName());
        Delegate basic = new Delegate();
        icon.setUI(basic);
        basic.describe(frame);
        System.out.println((basic.getInsets(icon) != null) + "/" + (basic.getPreferredSize(icon).height > 0));
        icon.setUI(new MetalDesktopIconUI());
        basic.describe(frame);
        frame.setTitle("Updated");
        for (Component child : icon.getComponents()) {
            if (child instanceof JButton) {
                System.out.println(((JButton)child).getText());
            }
        }
        System.out.println(icon.getMinimumSize().width + "/" + icon.getPreferredSize().width
                + "/" + icon.getMaximumSize().width);
        UIManager.setLookAndFeel("javax.swing.plaf.nimbus.NimbusLookAndFeel");
        UIManager.put("InternalFrame.useTaskBar", Boolean.TRUE);
        icon.updateUI();
        System.out.println(icon.getUI().getClass().getName());
        frame.setTitle("Newest");
        for (Component child : icon.getComponents()) {
            if (child instanceof JToggleButton) {
                System.out.println(((JToggleButton)child).getText());
            }
        }
    }
}
