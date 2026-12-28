import java.awt.Font;
import java.awt.Graphics2D;
import java.awt.RenderingHints;
import java.awt.image.BufferedImage;
import java.awt.font.*;
import java.awt.geom.*;
import java.util.Collections;

// JDK-8236451
public class RotatedGlyphProbe {
    static void check(Font font, AffineTransform matrix) {
        FontRenderContext context = new FontRenderContext(null, true, true);
        char[] text = "AV".toCharArray();
        GlyphVector base = font.layoutGlyphVector(context, text, 0, text.length, 0);
        GlyphVector turned = font.deriveFont(matrix).layoutGlyphVector(context, text, 0, text.length, 0);
        for (int i = 0; i <= base.getNumGlyphs(); i++) {
            Point2D expected = matrix.transform(base.getGlyphPosition(i), null);
            Point2D actual = turned.getGlyphPosition(i);
            if (expected.distance(actual) > .01)
                throw new AssertionError(i + " " + expected + " != " + actual);
        }
    }

    // JDK-8392776
    static void verticalScale() {
        Font font = new Font("DejaVu Sans", Font.PLAIN, 12);
        FontRenderContext context = new FontRenderContext(null, true, false);
        for (String sample : new String[]{"M", "wide text"}) {
            float expected = new java.awt.font.TextLayout(sample, font, context).getAdvance();
            for (double y : new double[]{.25, .4, .9, 1.15, 1.4}) {
                Font scaled = font.deriveFont(AffineTransform.getScaleInstance(1, y));
                float actual = new java.awt.font.TextLayout(sample, scaled, context).getAdvance();
                if (Math.abs(actual - expected) > .01f)
                    throw new AssertionError("vertical scale " + y + " " + expected + "/" + actual);
            }
        }
    }

    // JDK-8393011, JDK-8266283. Rotating the font and rotating the
    // graphics around the baseline origin must place the same glyphs.
    static int[] render(boolean turnFont, double angle, Object antialias) {
        BufferedImage image = new BufferedImage(360, 360, BufferedImage.TYPE_INT_RGB);
        Graphics2D g = image.createGraphics();
        g.setRenderingHint(RenderingHints.KEY_ANTIALIASING, antialias);
        g.translate(40, 40);
        Font font = g.getFont().deriveFont(20f);
        AffineTransform rotation = AffineTransform.getRotateInstance(angle);
        if (turnFont) font = font.deriveFont(rotation);
        else g.transform(rotation);
        g.setFont(font);
        g.setColor(java.awt.Color.WHITE);
        g.drawString("MMMMMMMMMMMMMMMM", 0, 0);
        g.dispose();
        return image.getRGB(0, 0, 360, 360, null, 0, 360);
    }

    static void rotatedText() {
        for (double angle : new double[]{Math.PI / 4, Math.PI / 2}) {
            for (Object aa : new Object[]{RenderingHints.VALUE_ANTIALIAS_ON,
                                         RenderingHints.VALUE_ANTIALIAS_OFF}) {
                int[] text = render(true, angle, aa);
                int[] graphics = render(false, angle, aa);
                boolean ink = false;
                for (int i = 0; i < text.length; i++) {
                    if (text[i] != graphics[i]) throw new AssertionError("rotation " + angle + " at " + i);
                    ink |= (text[i] & 0xffffff) != 0;
                }
                if (!ink) throw new AssertionError("missing text");
            }
        }
    }

    public static void main(String[] args) {
        verticalScale();
        rotatedText();
        Font font = new Font("Serif", Font.PLAIN, 20);
        for (Font f : new Font[] {font, font.deriveFont(Collections.singletonMap(
                TextAttribute.TRACKING, .125f))}) {
            check(f, AffineTransform.getQuadrantRotateInstance(1));
            check(f, AffineTransform.getQuadrantRotateInstance(3));
            check(f, AffineTransform.getShearInstance(0, .75));
        }
    }
}
