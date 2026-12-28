import java.awt.Font;
import java.awt.font.FontRenderContext;
import java.awt.font.GlyphVector;
import java.awt.font.TextAttribute;
import java.awt.geom.AffineTransform;
import java.awt.geom.Point2D;
import java.awt.font.GlyphMetrics;
import java.awt.font.GlyphJustificationInfo;
import java.awt.geom.Rectangle2D;
import java.io.InputStream;

public class FontGlyphsProbe {
    static void rect(String name, Rectangle2D box) {
        System.out.println(name + " " + Math.round(box.getX()*64) + " " + Math.round(box.getY()*64)
                + " " + Math.round(box.getWidth()*64) + " " + Math.round(box.getHeight()*64));
    }

    static void bounds(Font font, FontRenderContext context) {
        for (AffineTransform transform : new AffineTransform[]{new AffineTransform(),
                AffineTransform.getQuadrantRotateInstance(1), AffineTransform.getScaleInstance(1.5, 1),
                AffineTransform.getShearInstance(.5, 0), AffineTransform.getRotateInstance(.7)}) {
            GlyphVector g = font.deriveFont(transform).createGlyphVector(context, " Oj ");
            g.setGlyphPosition(0, new Point2D.Float(-100, -100));
            g.setGlyphPosition(1, new Point2D.Float(2.25f, 3.125f));
            g.setGlyphPosition(3, new Point2D.Float(100, 100));
            g.setGlyphPosition(4, new Point2D.Float(38, 45));
            rect("logical", g.getLogicalBounds());
            rect("visual", g.getVisualBounds());
            rect("space", g.getGlyphVisualBounds(0).getBounds2D());
            rect("O", g.getGlyphVisualBounds(1).getBounds2D());
            rect("O metrics", g.getGlyphMetrics(1).getBounds2D());
            g.setGlyphTransform(1, AffineTransform.getTranslateInstance(18, -6));
            rect("moved", g.getGlyphVisualBounds(1).getBounds2D());
            rect("moved metrics", g.getGlyphMetrics(1).getBounds2D());
            g.setGlyphTransform(1, AffineTransform.getRotateInstance(.45));
            rect("rotated", g.getGlyphVisualBounds(1).getBounds2D());
            rect("rotated metrics", g.getGlyphMetrics(1).getBounds2D());
        }
    }

    static void positions(GlyphVector g) {
        System.out.print("positions " + g.getLayoutFlags());
        for (float p : g.getGlyphPositions(0, g.getNumGlyphs() + 1, null))
            System.out.print(" " + Math.round(p * 64));
        System.out.println();
    }

    static void defaults(Font font, FontRenderContext context) {
        Font kerned = font.deriveFont(java.util.Collections.singletonMap(
                TextAttribute.KERNING, TextAttribute.KERNING_ON));
        Font tracked = kerned.deriveFont(java.util.Collections.singletonMap(TextAttribute.TRACKING, .125f));
        for (Font variant : new Font[]{kerned, tracked,
                tracked.deriveFont(AffineTransform.getQuadrantRotateInstance(1)),
                font.deriveFont(AffineTransform.getTranslateInstance(2, 3))}) {
            GlyphVector plain = variant.createGlyphVector(context, "AV");
            GlyphVector codes = variant.createGlyphVector(context, plain.getGlyphCodes(0, 2, null));
            GlyphVector shaped = variant.layoutGlyphVector(context, "AV".toCharArray(), 0, 2, 0);
            for (GlyphVector g : new GlyphVector[]{plain, codes, shaped}) {
                // JDK-8236451: check the initial rotated positions separately
                // against the unrotated baseline in RotatedGlyphProbe.
                if (g != shaped || variant.getTransform().getShearY() == 0) positions(g);
                Rectangle2D cell = g.getGlyphLogicalBounds(0).getBounds2D();
                System.out.println("cell " + Math.round(cell.getWidth() * 64)
                        + " " + Math.round(cell.getHeight() * 64));
                g.performDefaultLayout();
                positions(g);
                g.setGlyphPosition(1, new Point2D.Float(77, 99));
                g.setGlyphTransform(0, AffineTransform.getScaleInstance(2, 1));
                g.performDefaultLayout();
                positions(g);
                g.setGlyphTransform(0, null);
                g.performDefaultLayout();
                positions(g);
            }
        }
        for (AffineTransform transform : new AffineTransform[]{
                AffineTransform.getQuadrantRotateInstance(2),
                AffineTransform.getScaleInstance(1.5, 1),
                AffineTransform.getScaleInstance(2, 3),
                AffineTransform.getShearInstance(0, .75)}) {
            Font variant = tracked.deriveFont(transform);
            GlyphVector shaped = variant.layoutGlyphVector(context, "AV".toCharArray(), 0, 2, 0);
            if (transform.getShearY() == 0) positions(shaped);
            shaped.performDefaultLayout();
            positions(shaped);
        }
        for (String value : new String[]{"A\u200dB", "A\u0301B", "A\u200bB"}) {
            GlyphVector shaped = tracked.layoutGlyphVector(context, value.toCharArray(), 0, value.length(), 0);
            positions(shaped);
            shaped.performDefaultLayout();
            positions(shaped);
        }
    }

    static void suppliedCodes(Font font, FontRenderContext context) {
        int actual = font.createGlyphVector(context, "A").getGlyphCode(0);
        for (int code : new int[]{-1, Integer.MIN_VALUE, font.getNumGlyphs(), Integer.MAX_VALUE,
                0xfffe, 0xffff, 0, actual}) {
            int[] input = {actual, code};
            GlyphVector g = font.createGlyphVector(context, input);
            int physical = code == actual || code == 0xfffe || code == 0xffff
                    ? code : font.getMissingGlyphCode();
            GlyphVector reference = font.createGlyphVector(context, new int[]{actual, physical});
            System.out.println("code " + g.getGlyphCode(1) + " " + g.getGlyphCodes(1, 1, null)[0]
                    + " " + g.equals(reference) + " " + g.getGlyphMetrics(1).getAdvance()
                    + " " + g.getGlyphPosition(2).getX() + " " + g.getGlyphOutline(1).getBounds().isEmpty()
                    + " " + g.getGlyphPixelBounds(1, context, 0, 0).isEmpty());
            input[1] = actual;
            g.performDefaultLayout();
            System.out.println("changed " + g.getGlyphCode(1) + " " + g.getGlyphCodes(0, 2, null)[1]
                    + " " + g.equals(reference) + " " + g.getGlyphPosition(2).getX());
        }
    }

    static void strike(Font font, FontRenderContext context) {
        GlyphVector glyphs = font.createGlyphVector(context, "Aj ");
        for (int i = 0; i < glyphs.getNumGlyphs(); ++i) {
            GlyphMetrics m = glyphs.getGlyphMetrics(i);
            Rectangle2D b = m.getBounds2D();
            System.out.println("metric " + m.getAdvanceX() + " " + m.getAdvanceY() + " "
                    + m.getLSB() + " " + m.getRSB() + " " + m.getType() + " "
                    + (int)(64 * b.getX()) + " " + (int)(64 * b.getY()) + " "
                    + (int)(64 * b.getWidth()) + " " + (int)(64 * b.getHeight()) + " "
                    + (glyphs.getGlyphJustificationInfo(i) == null));
        }
        try {
            glyphs.getGlyphMetrics(-1);
            throw new AssertionError();
        } catch (IndexOutOfBoundsException e) {
            System.out.println(e.toString());
        }
        try {
            glyphs.getGlyphJustificationInfo(glyphs.getNumGlyphs());
            throw new AssertionError();
        } catch (IndexOutOfBoundsException e) {
            System.out.println(e.toString());
        }
    }

    static void inspect(Font font, FontRenderContext context, GlyphVector glyphs) {
        int count = glyphs.getNumGlyphs();
        System.out.println("glyphs " + count + " " + (glyphs.getFont() == font)
                + " " + (glyphs.getFontRenderContext() == context));
        int[] codes = glyphs.getGlyphCodes(0, count, null);
        int[] indices = new int[count + 1];
        indices[count] = -1;
        if (glyphs.getGlyphCharIndices(0, count, indices) != indices || indices[count] != -1)
            throw new AssertionError();
        float[] positions = glyphs.getGlyphPositions(0, count + 1, null);
        if (codes.length != count || positions.length != 2 * (count + 1)) throw new AssertionError();
        for (int i = 0; i <= count; i++) {
            if (positions[i * 2] != glyphs.getGlyphPosition(i).getX() ||
                    positions[i * 2 + 1] != glyphs.getGlyphPosition(i).getY()) throw new AssertionError();
        }
        for (int i = 0; i < count; i++) {
            if (codes[i] != glyphs.getGlyphCode(i) || indices[i] != glyphs.getGlyphCharIndex(i))
                throw new AssertionError();
            System.out.println(glyphs.getGlyphCode(i) + "@" + glyphs.getGlyphCharIndex(i)
                    + " x10=" + Math.round(glyphs.getGlyphPosition(i).getX() * 10));
        }
        System.out.println("end10=" + Math.round(glyphs.getGlyphPosition(count).getX() * 10));
    }

    static void layout(Font font, FontRenderContext context, String text, int flags) {
        // Exclude the padding so clusters must be relative to the selected range.
        char[] input = (" " + text + " ").toCharArray();
        inspect(font, context, font.layoutGlyphVector(context, input, 1, input.length - 1, flags));
    }

    public static void main(String[] args) throws Exception {
        for (int bad = 0; bad < 7; bad++) {
            try {
                new GlyphJustificationInfo(bad == 0 ? -1 : 0, false, bad == 1 ? 4 : 0,
                        bad == 2 ? -1 : 0, bad == 3 ? -1 : 0, true, bad == 4 ? -1 : 0,
                        bad == 5 ? -1 : 0, bad == 6 ? -1 : 0);
                throw new AssertionError();
            } catch (IllegalArgumentException e) {
                System.out.println(e.getMessage());
            }
        }
        Font face;
        try (InputStream input = FontGlyphsProbe.class.getResourceAsStream("/DejaVuSans.ttf")) {
            face = Font.createFont(Font.TRUETYPE_FONT, input);
        }
        Font font = face.deriveFont(16f);
        System.out.println(face.getName() + " " + face.getSize() + " " + font.getSize()
                + " " + font.getSize2D() + " " + font.getStyle() + " " + font.getNumGlyphs());
        System.out.println(font.canDisplay(65) + " " + font.canDisplay(0x1f600)
                + " " + font.canDisplay(0x10ffff));
        FontRenderContext context = new FontRenderContext(null, true, true);
        bounds(font.deriveFont(17.25f), context);
        defaults(font, context);
        suppliedCodes(font, context);
        suppliedCodes(font, new FontRenderContext(null, true, false));
        strike(face.deriveFont(32f), context);
        inspect(font, context, font.createGlyphVector(context, "A\ud83d\ude00B"));
        layout(font, context, "AV office", Font.LAYOUT_LEFT_TO_RIGHT);
        layout(font, context, "A\ud83d\ude00B", Font.LAYOUT_LEFT_TO_RIGHT);
        layout(font, context, "A\ud83d\ude00B", Font.LAYOUT_RIGHT_TO_LEFT);
        layout(font, context, "مرحبا", Font.LAYOUT_RIGHT_TO_LEFT);
        for (String text : new String[]{"ببب", "بَبَب", "ب\u200cب\u200cب", "😀بب"}) {
            int middle = text.length() / 2;
            for (int flags = 0; flags <= 7; flags++) {
                GlyphVector g = font.layoutGlyphVector(context, text.toCharArray(), middle, middle + 1, flags);
                System.out.println("context " + text + " " + flags + " " + g.getGlyphCode(0)
                        + "@" + g.getGlyphCharIndex(0) + " " + g.getNumGlyphs());
            }
        }
        layout(font, context, "x\u0301", Font.LAYOUT_LEFT_TO_RIGHT);
        layout(font, new FontRenderContext(null, true, false), "AV", Font.LAYOUT_LEFT_TO_RIGHT);
        layout(font, context, "", Font.LAYOUT_LEFT_TO_RIGHT);
        for (String extra : args) {
            layout(font, context, extra, Font.LAYOUT_LEFT_TO_RIGHT);
        }
    }
}
