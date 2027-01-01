import javax.swing.*;
import javax.swing.plaf.basic.*;
import javax.swing.plaf.metal.*;
import java.awt.event.*;
public class SwingRootPaneUI extends BasicRootPaneUI {
    protected void installComponents(JRootPane p) { System.out.println("install"); }
    protected void uninstallComponents(JRootPane p) { System.out.println("uninstall"); }
    public static void main(String[] args) {
        JRootPane root = new JRootPane();
        root.setUI(new SwingRootPaneUI());
        Object[] bindings = (Object[]) UIManager.get("RootPane.defaultButtonWindowKeyBindings");
        System.out.println(java.util.Arrays.toString(bindings));
        System.out.println((BasicRootPaneUI.createUI(root)==BasicRootPaneUI.createUI(root))
            + "/" + (MetalRootPaneUI.createUI(root)!=MetalRootPaneUI.createUI(root)));
        JButton button = new JButton("ok");
        button.addActionListener(e -> System.out.println("click"));
        root.getContentPane().add(button);
        root.setDefaultButton(button);
        InputMap map = SwingUtilities.getUIInputMap(root,JComponent.WHEN_IN_FOCUSED_WINDOW);
        KeyStroke enter = KeyStroke.getKeyStroke(KeyEvent.VK_ENTER,0);
        System.out.println(map.get(enter) + "/" + map.get(KeyStroke.getKeyStroke(KeyEvent.VK_ENTER,0,true))
            + "/" + (root.getClientProperty("initialDefaultButton")==button));
        root.getActionMap().get("press").actionPerformed(new ActionEvent(root,ActionEvent.ACTION_PERFORMED,"press"));
        root.setDefaultButton(null);
        System.out.println(map.get(enter)==null);
        root.setUI(new MetalRootPaneUI());
        root.setUI(null);
    }
}
