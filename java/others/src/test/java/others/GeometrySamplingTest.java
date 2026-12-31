// SPDX-License-Identifier: Apache-2.0
package others;

import java.awt.*;
import java.awt.geom.*;
import java.awt.image.*;
import java.util.List;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class GeometrySamplingTest {
    private final Rectangle region = new Rectangle(0, 0, 12, 12);
    private final ColorModel colors = ColorModel.getRGBdefault();
    private final AffineTransform identity = new AffineTransform();
    private final RenderingHints hints = new RenderingHints(RenderingHints.KEY_INTERPOLATION,
            RenderingHints.VALUE_INTERPOLATION_NEAREST_NEIGHBOR);
    private final Point center = new Point(5, 5);
    private final float[] stops = {0, 1};
    private final Color[] palette = {Color.RED, Color.BLUE};

    private int sample(PaintContext context, int x, int y) {
        try {
            var raster = context.getRaster(x, y, 1, 1);
            return context.getColorModel().getRGB(raster.getDataElements(raster.getMinX(), raster.getMinY(), null));
        } finally {
            context.dispose();
        }
    }

    @Test void constantAndLinearGradientsProduceDifferentEndpoints() {
        var solid = new Color(5, 10, 20, 127);
        assertEquals(solid.getRGB(), sample(solid.createContext(colors, region, region, identity, hints), 4, 7));
        var basic = new GradientPaint(0, 0, Color.RED, 10, 0, Color.BLUE);
        var linear = new LinearGradientPaint(new Point(), new Point(10, 0), stops, palette,
                MultipleGradientPaint.CycleMethod.NO_CYCLE);
        assertEquals(Color.RED.getRGB(), sample(basic.createContext(colors, region, region, identity, hints), 0, 0));
        assertEquals(Color.BLUE.getRGB(), sample(linear.createContext(colors, region, region, identity, hints), 11, 0));
        var mid = new Color(sample(linear.createContext(colors, region, region, identity, hints), 5, 0));
        assertEquals(0, mid.getGreen());
        assertEquals(127, mid.getBlue(), 1);
        assertEquals(127, mid.getRed(), 1);
    }

    @Test void radialGradientRepeatsAndReflectsAtDifferentRadii() {
        var normal = new RadialGradientPaint(center, 4, stops, palette);
        var repeat = new RadialGradientPaint(center, 4, stops, palette, MultipleGradientPaint.CycleMethod.REPEAT);
        var reflect = new RadialGradientPaint(center, 4, center, stops, palette,
                MultipleGradientPaint.CycleMethod.REFLECT);
        var shifted = new RadialGradientPaint(center, 4, center, stops, palette,
                MultipleGradientPaint.CycleMethod.NO_CYCLE, MultipleGradientPaint.ColorSpaceType.LINEAR_RGB,
                AffineTransform.getTranslateInstance(2, 0));
        assertEquals(Color.BLUE.getRGB(), sample(normal.createContext(colors, region, region, identity, hints), 9, 5));
        assertEquals(Color.RED.getRGB(), sample(repeat.createContext(colors, region, region, identity, hints), 9, 5));
        assertEquals(Color.BLUE.getRGB(), sample(reflect.createContext(colors, region, region, identity, hints), 9, 5));
        assertEquals(Color.RED.getRGB(), sample(shifted.createContext(colors, region, region, identity, hints), 7, 5));
    }

    @Test void repeatingTextureWrapsNegativeCoordinates() {
        var tile = new BufferedImage(2, 1, BufferedImage.TYPE_INT_ARGB);
        tile.setRGB(0, 0, 0xff123456);
        tile.setRGB(1, 0, 0x80112233);
        var paint = new TexturePaint(tile, new Rectangle(0, 0, 2, 1));
        assertEquals(Transparency.TRANSLUCENT, paint.getTransparency());
        assertEquals(0x80112233, sample(paint.createContext(colors, region, region, identity, hints), -1, 0));
        assertEquals(0xff123456, sample(paint.createContext(colors, region, region, identity, hints), 2, 0));
    }

    @Test void subdivisionPreservesEndpointsAndMeetsAtMidpoint() {
        var original = new QuadCurve2D.Double(0, 0, 4, 8, 8, 0);
        var left = new QuadCurve2D.Double();
        var right = new QuadCurve2D.Double();
        QuadCurve2D.subdivide(original, left, right);
        assertEquals(original.getP1(), left.getP1());
        assertEquals(left.getP2(), right.getP1());
        assertEquals(new Point(4, 4), left.getP2());
        assertEquals(original.getP2(), right.getP2());
        double[] result = new double[10];
        QuadCurve2D.subdivide(new double[]{0, 0, 4, 8, 8, 0}, 0, result, 0, result, 4);
        assertArrayEquals(new double[]{0, 0, 2, 4, 4, 4, 6, 4, 8, 0}, result);
    }

    @Test void compactPathsAndClonesKeepIndependentCoordinates() {
        var precise = new Path2D.Double();
        precise.moveTo(0, 0);
        precise.curveTo(0, 4, 4, 4, 4, 0);
        precise.trimToSize();
        var copy = (Path2D.Double) precise.clone();
        var compact = new Path2D.Float();
        compact.append(copy.getPathIterator(null), false);
        compact.curveTo(4d, -4d, 8d, -4d, 8d, 0d);
        compact.trimToSize();
        var second = (Path2D.Float) compact.clone();
        precise.reset();
        compact.reset();
        Path2D joined = new Path2D.Double();
        joined.append(second.getPathIterator(null), false);
        joined.trimToSize();
        assertEquals(new Point(4, 0), copy.getCurrentPoint());
        assertEquals(new Point(8, 0), joined.getCurrentPoint());
        var flattened = new FlatteningPathIterator(joined.getPathIterator(null), 0.1);
        float[] coordinate = new float[2];
        assertEquals(PathIterator.SEG_MOVETO, flattened.currentSegment(coordinate));
        int segments = 0;
        for (flattened.next(); !flattened.isDone(); flattened.next()) {
            assertEquals(PathIterator.SEG_LINETO, flattened.currentSegment(coordinate));
            segments++;
        }
        assertTrue(segments > 2);
        assertArrayEquals(new float[]{8, 0}, coordinate);
    }

    @Test @SuppressWarnings("deprecation")
    void shapeBoundsRespectStrokeCapsAndRounding() {
        var stroke = new BasicStroke(2, BasicStroke.CAP_BUTT, BasicStroke.JOIN_MITER);
        var outline = stroke.createStrokedShape(new Line2D.Double(0, 1, 5, 1));
        assertEquals(new Rectangle(0, 0, 5, 2), outline.getBounds());
        Rectangle bounds = new Rectangle();
        bounds.setRect(0.2, 0.3, 2.5, 3.1);
        assertEquals(new Rectangle(0, 0, 3, 4), bounds);
        bounds.reshape(1, 1, 2, 2);
        bounds.add(new Rectangle(-2, 2, 2, 4));
        assertEquals(new Rectangle(-2, 1, 5, 5), bounds);
        for (Arc2D arc : List.of(new Arc2D.Double(), new Arc2D.Float())) {
            arc.setArc(new Point(0, 0), new Dimension(8, 4), 0, 360, Arc2D.PIE);
            assertEquals(new Rectangle(0, 0, 8, 4), arc.getBounds());
        }
        RoundRectangle2D rounded = new RoundRectangle2D.Double();
        rounded.setRoundRect(new RoundRectangle2D.Float(0, 0, 8, 4, 2, 2));
        assertTrue(rounded.contains(4, 2));
        assertFalse(rounded.contains(0, 0));
    }
}
