import javax.swing.*;
import java.awt.*;

public class SwingTabProperties {
    public static void main(String[] args) throws Exception {
        JTabbedPane p = new JTabbedPane(JTabbedPane.BOTTOM, JTabbedPane.SCROLL_TAB_LAYOUT);
        p.setTabPlacement(JTabbedPane.RIGHT);
        p.setTabLayoutPolicy(JTabbedPane.WRAP_TAB_LAYOUT);
        System.out.println(p.getTabPlacement() + "/" + p.getTabLayoutPolicy());
        p.addTab("First", new JPanel());
        p.addTab("Other", new JPanel());
        p.setMnemonicAt(0, 'R');
        System.out.println(p.getMnemonicAt(0) + "/" + p.getDisplayedMnemonicIndexAt(0));
        p.setTitleAt(0, "Rerun");
        System.out.println(p.getDisplayedMnemonicIndexAt(0));
        p.setToolTipTextAt(0, "tip");
        p.setEnabledAt(0, false);
        p.setForegroundAt(1, Color.blue);
        p.setBackgroundAt(1, Color.red);
        System.out.println(p.getTitleAt(0) + "/" + p.getToolTipTextAt(0) + "/" + p.isEnabledAt(0));
        System.out.println((p.getForegroundAt(1) == Color.blue) + "/" + (p.getBackgroundAt(1) == Color.red));
        JLabel h = new JLabel("header");
        p.setTabComponentAt(0, h);
        p.setTabComponentAt(1, h);
        System.out.println(p.indexOfTabComponent(h) + "/" + (p.getTabComponentAt(0) == null));
        try { p.setTabComponentAt(1, p.getComponentAt(0)); }
        catch (IllegalArgumentException expected) { System.out.println("child"); }
        try { p.setSelectedIndex(2); }
        catch (IndexOutOfBoundsException expected) { System.out.println("index"); }
        SingleSelectionModel original = p.getModel();
        p.setModel(new DefaultSingleSelectionModel());
        p.addChangeListener(e -> System.out.println("new/" + p.getSelectedIndex()));
        original.setSelectedIndex(1);
        p.getModel().setSelectedIndex(1);
        UIManager.setLookAndFeel(new javax.swing.plaf.nimbus.NimbusLookAndFeel());
        p.updateUI();
        System.out.println(p.getUI().getClass().getName());
    }
}
