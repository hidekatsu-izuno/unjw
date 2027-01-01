import javax.accessibility.*;
import javax.swing.*;
import javax.swing.text.*;
import java.awt.*;

public class SwingCaption {
    static class Caption extends View {
        Caption(Element root) { super(root); }
        public void paint(Graphics g, Shape a) {}
        public float getPreferredSpan(int axis) { return 20; }
        public Shape modelToView(int i, Shape a, Position.Bias b) {
            Rectangle r = a.getBounds();
            return new Rectangle(r.x + i, r.y, 1, r.height);
        }
        public int viewToModel(float x, float y, Shape a, Position.Bias[] b) {
            b[0] = Position.Bias.Forward;
            return (int)x - a.getBounds().x;
        }
    }
    public static void main(String[] args) throws Exception {
        DefaultStyledDocument d = new DefaultStyledDocument();
        d.insertString(0, "One two. Three.", null);
        for (JComponent c : new JComponent[]{new JLabel("caption"), new JButton("caption")}) {
            c.setFont(new Font("Dialog", Font.PLAIN, 12));
            c.setSize(180, 80);
            AccessibleText a = (AccessibleText)c.getAccessibleContext();
            System.out.println(a.getCharacterBounds(-1) + ":" + a.getIndexAtPoint(null));
            c.putClientProperty("html", new Caption(d.getDefaultRootElement()));
            System.out.println(a.getCharCount() + ":" + a.getAtIndex(1, 1) + ":" + a.getBeforeIndex(1, 1) + ":" + a.getAfterIndex(1, 1));
            System.out.println(a.getAtIndex(2, 1) + ":" + a.getAfterIndex(2, 1) + ":" + a.getBeforeIndex(2, 4));
            System.out.println((a.getCharacterAttribute(1) != null) + ":" + a.getAtIndex(3, 1));
            Rectangle r = a.getCharacterBounds(2);
            System.out.println((r != null) + ":" + a.getIndexAtPoint(new Point(r.x, r.y)));
        }
    }
}
