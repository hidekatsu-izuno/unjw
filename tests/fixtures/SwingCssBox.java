import java.awt.Graphics;
import java.awt.image.BufferedImage;
import javax.swing.text.*;
import javax.swing.text.html.StyleSheet;

public class SwingCssBox {
    static class Sample extends LabelView {
        AttributeSet attrs;
        Sample(AttributeSet attrs) {
            super(new DefaultStyledDocument().getCharacterElement(0));
            this.attrs = attrs;
        }
        public AttributeSet getAttributes() { return attrs; }
    }

    public static void main(String[] args) {
        StyleSheet sheet = new StyleSheet();
        AttributeSet box = sheet.getDeclaration("margin: 2pt 3pt 4pt 5pt; padding: 6pt 7pt; " +
                "border: 2px solid blue; background-color: #ff0000");
        Sample view = new Sample(box);
        StyleSheet.BoxPainter painter = sheet.getBoxPainter(box);
        for (int side : new int[]{View.TOP, View.LEFT, View.BOTTOM, View.RIGHT}) {
            System.out.println(painter.getInset(side, view));
        }
        view.attrs = sheet.getDeclaration("padding-left: 1pt");
        System.out.println(painter.getInset(View.LEFT, view));
        try { painter.getInset(0, view); }
        catch (IllegalArgumentException e) { System.out.println("invalid"); }
        BufferedImage image = new BufferedImage(36, 24, BufferedImage.TYPE_INT_ARGB);
        Graphics g = image.getGraphics();
        painter.paint(g, 0, 0, 36, 24, view);
        g.dispose();
        for (int x : new int[]{0, 5, 9, 32, 34}) System.out.println(image.getRGB(x, 10));
    }
}
