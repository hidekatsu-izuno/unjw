import java.awt.Component;
import java.awt.ComponentOrientation;
import java.awt.Graphics;
import javax.swing.*;
import javax.swing.plaf.synth.SynthLookAndFeel;

public class SwingDefaultIndent {
    private static final class Marker implements Icon {
        public int getIconHeight() { return 6; }
        public int getIconWidth() { return 19; }
        public void paintIcon(Component c, Graphics g, int x, int y) {}
    }
    public static void main(String[] args) {
        LayoutStyle style = new SynthLookAndFeel().getLayoutStyle();
        System.out.println(style == new SynthLookAndFeel().getLayoutStyle());
        JCheckBox box = new JCheckBox("item");
        box.setIcon(new Marker());
        box.setIconTextGap(3);
        box.setBorder(BorderFactory.createEmptyBorder(1, 4, 2, 9));
        JLabel target = new JLabel("text");
        for (ComponentOrientation orientation : new ComponentOrientation[] {
                ComponentOrientation.LEFT_TO_RIGHT, ComponentOrientation.RIGHT_TO_LEFT }) {
            box.setComponentOrientation(orientation);
            for (int alignment : new int[]{ SwingConstants.LEADING, SwingConstants.TRAILING }) {
                box.setHorizontalAlignment(alignment);
                for (int edge : new int[]{SwingConstants.WEST, SwingConstants.EAST, SwingConstants.SOUTH}) {
                    System.out.println(style.getPreferredGap(box, target,
                        LayoutStyle.ComponentPlacement.INDENT, edge, null));
                }
            }
        }
    }
}
