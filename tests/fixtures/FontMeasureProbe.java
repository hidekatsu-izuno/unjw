import java.awt.Font;
import java.awt.font.*;
import java.awt.geom.Rectangle2D;
import java.text.StringCharacterIterator;

public class FontMeasureProbe {
    static void decorations(Font font, FontRenderContext context) {
        LineMetrics line = font.getLineMetrics("a", context);
        System.out.println("decoration " + line.getStrikethroughOffset() + " " +
                line.getStrikethroughThickness() + " " + line.getUnderlineOffset() + " " +
                line.getUnderlineThickness());
    }

    static void compareMetrics(Font font, FontRenderContext context) {
        LineMetrics first = font.getLineMetrics("ABC", context);
        LineMetrics second = font.getLineMetrics("Z", new FontRenderContext(null, false, false));
        if (first == second || first.getNumChars() == second.getNumChars() ||
                !first.equals(second) || !second.equals(first) || first.equals("ABC") ||
                first.hashCode() != second.hashCode())
            throw new AssertionError("line metric equality");
        float[] offsets = first.getBaselineOffsets();
        offsets[0] = 99;
        if (first.getBaselineOffsets()[0] != 0 || !first.equals(second))
            throw new AssertionError("mutable baseline offsets");
        Integer script = (Integer)font.getAttributes().get(TextAttribute.SUPERSCRIPT);
        float shift = script == null || script == 0 ? 0 :
                (float)font.getTransform().getTranslateY();
        if (first.hashCode() != Float.floatToIntBits(first.getAscent() + shift))
            throw new AssertionError("line metric hash");
        try {
            System.out.println(first.equals(null));
        } catch (NullPointerException expected) {
            System.out.println("null line metrics");
        }
    }
    static void bounds(Rectangle2D b) {
        System.out.println(b.getX()+" "+b.getY()+" "+b.getWidth()+" "+b.getHeight());
    }
    static void iteratorRanges(Font f, FontRenderContext frc) {
        String word = "ببب";
        bounds(f.getStringBounds(word, 1, 2, frc));
        bounds(f.getStringBounds(word.toCharArray(), 1, 2, frc));
        bounds(f.getStringBounds(new StringCharacterIterator(word), 1, 2, frc));
        System.out.println("empty scan " + f.canDisplayUpTo(word.toCharArray(), 2, 1));
        for (String text : new String[]{"abc", "A\uffffB", "A😀B", "A\ud800B", "A\udc00B", "A\ufffdB",
                "A\udbff\udfffB", ""}) {
            int end = 1 + text.length();
            StringCharacterIterator it = new StringCharacterIterator("!" + text + "!", 1, end, 1);
            for (int limit = 1; limit <= end; limit++) {
                it.setIndex(end);
                System.out.println("coverage " + f.canDisplayUpTo(it, 1, limit) + " " + it.getIndex());
            }
            it.setIndex(end);
            GlyphVector vector = f.createGlyphVector(frc, it);
            System.out.print("iterator " + it.getIndex() + " " + vector.getNumGlyphs());
            for (int i = 0; i < vector.getNumGlyphs(); i++)
                System.out.print(" " + vector.getGlyphCode(i));
            System.out.println();
        }
        StringCharacterIterator it = new StringCharacterIterator("!ABC!", 1, 4, 1);
        for (int[] range : new int[][]{{3, 2}, {0, 3}, {2, 5}, {4, 4}}) {
            try {
                System.out.println("range " + f.canDisplayUpTo(it, range[0], range[1]) + " " + it.getIndex());
            } catch (RuntimeException e) { System.out.println(e.getClass().getName()); }
        }
        try { f.getStringBounds(word, 2, 1, frc); }
        catch (RuntimeException e) { System.out.println(e.getClass().getName()); }
    }
    public static void main(String[] args) throws Exception {
        Font f = Font.createFont(0, FontMeasureProbe.class.getResourceAsStream("/DejaVuSans.ttf")).deriveFont(16f);
        FontRenderContext frc = new FontRenderContext(null,true,true);
        iteratorRanges(f, frc);
        compareMetrics(f, frc);
        decorations(f, frc);
        for (java.awt.geom.AffineTransform transform : new java.awt.geom.AffineTransform[] {
                java.awt.geom.AffineTransform.getRotateInstance(0.7),
                java.awt.geom.AffineTransform.getShearInstance(0.5, 0.25),
                java.awt.geom.AffineTransform.getScaleInstance(1.5, -1.2),
                new java.awt.geom.AffineTransform(0, 1.5, -2.25, 0, 0, 4)}) {
            Font derived = f.deriveFont(17.25f).deriveFont(transform);
            decorations(derived, frc);
            decorations(derived.deriveFont(java.util.Map.of(TextAttribute.SUPERSCRIPT, -2)), frc);
        }
        LineMetrics base = f.getLineMetrics("ABC", frc);
        if (base.equals(f.deriveFont(32f).getLineMetrics("ABC", frc)))
            throw new AssertionError("different size");
        String s = "ABCdef";
        java.awt.Graphics2D graphics = new java.awt.image.BufferedImage(1, 1,
                java.awt.image.BufferedImage.TYPE_INT_ARGB).createGraphics();
        graphics.setRenderingHint(java.awt.RenderingHints.KEY_FRACTIONALMETRICS,
                java.awt.RenderingHints.VALUE_FRACTIONALMETRICS_ON);
        java.awt.FontMetrics metrics = graphics.getFontMetrics(f);
        System.out.println(metrics.getMaxAdvance());
        bounds(metrics.getMaxCharBounds(graphics));
        bounds(metrics.getStringBounds(s, graphics));
        bounds(metrics.getStringBounds("", graphics));
        bounds(metrics.getStringBounds(s, 1, 4, graphics));
        bounds(metrics.getStringBounds(s.toCharArray(), 1, 4, graphics));
        StringCharacterIterator chars = new StringCharacterIterator(s, 1, 5, 2);
        bounds(metrics.getStringBounds(chars, 1, 4, graphics));
        System.out.println(chars.getIndex());
        bounds(metrics.getStringBounds(chars, 2, 2, graphics));
        System.out.println(chars.getIndex());
        graphics.dispose();
        for (Font variant : new Font[] {
                f.deriveFont(java.util.Map.of(TextAttribute.WIDTH, 0.75f)),
                f.deriveFont(java.util.Map.of(TextAttribute.SUPERSCRIPT, 1)),
                f.deriveFont(java.util.Map.of(TextAttribute.SUPERSCRIPT, -1)),
                f.deriveFont(java.util.Map.of(TextAttribute.SUPERSCRIPT, 2)),
                f.deriveFont(java.awt.geom.AffineTransform.getScaleInstance(2, 3)),
                f.deriveFont(java.awt.geom.AffineTransform.getTranslateInstance(4, 7)),
                f.deriveFont(java.awt.geom.AffineTransform.getRotateInstance(Math.PI/2))}) {
            compareMetrics(variant, frc);
            decorations(variant, frc);
            for (FontRenderContext context : new FontRenderContext[] {frc, new FontRenderContext(null,true,false)}) {
                bounds(variant.getStringBounds(s, context));
                bounds(variant.getMaxCharBounds(context));
                LineMetrics lm = variant.getLineMetrics(s, context);
                System.out.println(lm.getAscent() + " " + lm.getDescent());
                GlyphVector gv = variant.createGlyphVector(context,s);
                System.out.println(gv.getGlyphPosition(s.length()).getX() + " " + gv.getGlyphPosition(s.length()).getY());
                TextLayout layout = new TextLayout(s, variant, context);
                System.out.println(Math.round(layout.getAdvance() * 1000) + " " +
                        Math.round(layout.getAscent() * 1000) + " " + Math.round(layout.getDescent() * 1000));
                bounds(gv.getLogicalBounds());
                gv.performDefaultLayout();
                System.out.println(gv.getGlyphPosition(0).getX() + " " + gv.getGlyphPosition(0).getY());
            }
        }
        bounds(f.getStringBounds(s,frc));
        bounds(f.getStringBounds(s,1,4,frc));
        bounds(f.getStringBounds(s.toCharArray(),1,4,frc));
        bounds(f.getStringBounds(new StringCharacterIterator(s),1,4,frc));
        System.out.println(f.getMaxCharBounds(frc).getWidth() > 0);
        for (String text : new String[]{s, "a\u05d0", "X\uffff", "\ud83d\ude00X"}) {
            System.out.println(Font.textRequiresLayout(text.toCharArray(),0,text.length()));
            System.out.println(f.canDisplayUpTo(text));
            System.out.println(f.canDisplayUpTo(text.toCharArray(),0,text.length()));
            System.out.println(f.canDisplayUpTo(new StringCharacterIterator(text),0,text.length()));
        }
        char[] sample = {0x0300, 0x0700, 0x11fe, 0x1200, 0x200d, 0x200e, 0x202a, 0xd800};
        for (int i = 0; i < sample.length; i++)
            System.out.println(Font.textRequiresLayout(sample, i, i+1));
        System.out.println(Font.textRequiresLayout(sample, 2, 1));
        GlyphVector v = f.createGlyphVector(frc,new StringCharacterIterator(s));
        GlyphVector w = f.createGlyphVector(frc,v.getGlyphCodes(0,v.getNumGlyphs(),null));
        System.out.println(w.getNumGlyphs());
        System.out.println(w.getGlyphCode(2));
        System.out.println(w.getGlyphPosition(3).getX());
    }
}
