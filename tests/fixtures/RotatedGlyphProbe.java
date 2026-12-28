import java.awt.Font;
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

    public static void main(String[] args) {
        verticalScale();
        Font font = new Font("Serif", Font.PLAIN, 20);
        for (Font f : new Font[] {font, font.deriveFont(Collections.singletonMap(
                TextAttribute.TRACKING, .125f))}) {
            check(f, AffineTransform.getQuadrantRotateInstance(1));
            check(f, AffineTransform.getQuadrantRotateInstance(3));
            check(f, AffineTransform.getShearInstance(0, .75));
        }
    }
}
