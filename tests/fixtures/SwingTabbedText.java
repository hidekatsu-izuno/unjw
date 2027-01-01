import java.awt.Font;
import java.awt.FontMetrics;
import java.awt.Graphics2D;
import java.awt.image.BufferedImage;
import javax.swing.text.Segment;
import javax.swing.text.TabExpander;
import javax.swing.text.Utilities;

public class SwingTabbedText {
    static class Widths extends FontMetrics {
        Widths() { super(new Font("Monospaced", Font.PLAIN, 12)); }
        public int charsWidth(char[] data, int start, int count) { return count * 6; }
    }
    static class Tabs implements TabExpander {
        public float nextTabStop(float x, int offset) {
            System.out.println("tab " + x + "/" + offset);
            return x + 20;
        }
    }
    public static void main(String[] args) {
        FontMetrics metrics = new Widths();
        Segment s = new Segment("!ab\tc d\nef!".toCharArray(), 1, 9);
        Tabs tabs = new Tabs();
        System.out.println(Utilities.getTabbedTextWidth(s, metrics, 3, tabs, 100));
        System.out.println(Utilities.getTabbedTextWidth(s, metrics, 3, null, 100));
        for (int x : new int[] {0, 6, 7, 16, 17, 44, 140}) {
            System.out.println("offset " + Utilities.getTabbedTextOffset(s, metrics, 3, x, tabs, 100) +
                "/" + Utilities.getTabbedTextOffset(s, metrics, 3, x, tabs, 100, false));
            System.out.println("break " + Utilities.getBreakLocation(s, metrics, 3, x, tabs, 100));
        }
        Graphics2D g = new BufferedImage(80, 30, BufferedImage.TYPE_INT_ARGB).createGraphics();
        Segment text = new Segment("test".toCharArray(), 0, 4);
        int end = Utilities.drawTabbedText(text, 3, 16, g, null, 0);
        System.out.println((end > 3) + "/" + (end == 3 + g.getFontMetrics().stringWidth("test")));
        g.dispose();
    }
}
