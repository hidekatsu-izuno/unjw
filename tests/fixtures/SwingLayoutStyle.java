import java.awt.Container;
import javax.swing.*;
import javax.swing.plaf.nimbus.NimbusLookAndFeel;
import static javax.swing.SwingConstants.*;
import static javax.swing.LayoutStyle.ComponentPlacement.*;

public class SwingLayoutStyle {
    static class Custom extends LayoutStyle {
        public int getPreferredGap(JComponent a, JComponent b, ComponentPlacement p, int side, Container parent) { return 23; }
        public int getContainerGap(JComponent a, int side, Container parent) { return 17; }
    }
    static void gaps(LayoutStyle style) {
        JLabel label = new JLabel("label");
        JPanel panel = new JPanel();
        for (LayoutStyle.ComponentPlacement p : LayoutStyle.ComponentPlacement.values()) {
            System.out.println(style.getPreferredGap(label, panel, p, EAST, null) + "/" +
                style.getPreferredGap(panel, label, p, NORTH, null) + "/" +
                style.getPreferredGap(panel, panel, p, WEST, null));
        }
        System.out.println(style.getContainerGap(panel, SOUTH, null));
        JToggleButton a = new JToggleButton(), b = new JToggleButton();
        System.out.println(style.getPreferredGap(a,b,RELATED,EAST,null));
        ButtonGroup group = new ButtonGroup();
        group.add(a);
        group.add(b);
        System.out.println(style.getPreferredGap(a,b,RELATED,EAST,null));
    }
    public static void main(String[] args) throws Exception {
        LayoutStyle first = LayoutStyle.getInstance();
        System.out.println(first == UIManager.getLookAndFeel().getLayoutStyle());
        gaps(first);
        try { first.getContainerGap(new JPanel(), CENTER, null); }
        catch (IllegalArgumentException ex) { System.out.println("invalid direction"); }
        try { first.getPreferredGap(null, new JPanel(), RELATED, EAST, null); }
        catch (NullPointerException ex) { System.out.println("null"); }
        LayoutStyle.setInstance(new Custom());
        UIManager.setLookAndFeel(new NimbusLookAndFeel());
        gaps(LayoutStyle.getInstance());
        LayoutStyle.setInstance(null);
        gaps(LayoutStyle.getInstance());
    }
}
