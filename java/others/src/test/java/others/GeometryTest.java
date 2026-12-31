// SPDX-License-Identifier: Apache-2.0

package others;

import java.awt.geom.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class GeometryTest {
    private static final Point2D START = new Point2D.Double(0, 0);
    private static final Point2D END = new Point2D.Double(8, 0);
    private static final Rectangle2D INSIDE = new Rectangle2D.Double(3, 1, 2, 1);

    @Test
    void segmentDistanceClampsAtEndpoint() {
        Line2D line = new Line2D.Float();
        line.setLine(START, END);
        Point2D beyond = new Point2D.Double(11, 4);
        assertEquals(0, line.getX1());
        assertEquals(0, line.getY1());
        assertEquals(8, line.getX2());
        assertEquals(0, line.getY2());
        assertEquals(5, line.ptSegDist(beyond));
        assertEquals(25, line.ptSegDistSq(beyond));
        assertEquals(5, line.ptSegDist(11, 4));
        assertEquals(4, line.ptLineDist(beyond));
        assertEquals(16, line.ptLineDistSq(beyond));
        assertEquals(4, line.ptLineDist(11, 4));
        assertEquals(16, line.ptLineDistSq(11, 4));
        assertFalse(line.contains(4, 0));
        assertFalse(line.contains(START));
        assertFalse(line.contains(INSIDE));
        assertFalse(line.contains(0, 0, 1, 1));
        assertFalse(line.intersects(INSIDE));
        assertTrue(line.intersects(4, -1, 1, 2));
        assertEquals(8, line.getBounds().width);
        checkPath(line.getPathIterator(null), PathIterator.SEG_LINETO);
        checkFlattened(line.getPathIterator(null, 0.1));
    }

    @Test
    void quadraticSubdivisionUsesBezierMidpoint() {
        QuadCurve2D curve = new QuadCurve2D.Double();
        curve.setCurve(START, new Point2D.Double(4, 8), END);
        assertEquals(START, curve.getP1());
        assertEquals(END, curve.getP2());
        assertEquals(0, curve.getX1());
        assertEquals(0, curve.getY1());
        assertEquals(8, curve.getX2());
        assertEquals(0, curve.getY2());
        assertEquals(4, curve.getCtrlX());
        assertEquals(8, curve.getCtrlY());
        assertEquals(new Point2D.Double(4, 8), curve.getCtrlPt());
        assertEquals(8, curve.getFlatness());
        assertEquals(64, curve.getFlatnessSq());
        assertEquals(64, QuadCurve2D.getFlatnessSq(0, 0, 4, 8, 8, 0));
        QuadCurve2D left = new QuadCurve2D.Float(), right = new QuadCurve2D.Double();
        curve.subdivide(left, right);
        assertEquals(new Point2D.Double(4, 4), left.getP2());
        assertEquals(left.getP2(), right.getP1());
        assertEquals(START, left.getP1());
        assertEquals(END, right.getP2());
        assertTrue(curve.contains(4, 3));
        assertFalse(curve.contains(curve.getCtrlPt()));
        assertTrue(curve.contains(INSIDE));
        assertTrue(curve.contains(3, 1, 2, 1));
        assertTrue(curve.intersects(INSIDE));
        assertFalse(curve.intersects(10, 0, 1, 1));
        // The integer bounds round the floating-point extrema outwards.
        Rectangle2D bounds = curve.getBounds2D();
        assertEquals(8, bounds.getWidth(), 1e-10);
        assertEquals(4, bounds.getHeight(), 1e-10);
        assertEquals(bounds.getBounds(), curve.getBounds());
        checkPath(curve.getPathIterator(null), PathIterator.SEG_QUADTO);
        checkFlattened(curve.getPathIterator(null, 0.1));
        QuadCurve2D copy = (QuadCurve2D) curve.clone();
        copy.setCurve(new double[] {99, 1, 2, 3, 4, 5, 6}, 1);
        assertEquals(START, curve.getP1());
        assertEquals(1, copy.getX1());
    }

    @Test
    void cubicSubdivisionAndFlatnessAreIndependentOfStoragePrecision() {
        CubicCurve2D curve = new CubicCurve2D.Float();
        curve.setCurve(START, new Point2D.Double(0, 8), new Point2D.Double(8, 8), END);
        assertEquals(START, curve.getP1());
        assertEquals(END, curve.getP2());
        assertEquals(0, curve.getX1());
        assertEquals(0, curve.getY1());
        assertEquals(8, curve.getX2());
        assertEquals(0, curve.getY2());
        assertEquals(0, curve.getCtrlX1());
        assertEquals(8, curve.getCtrlY1());
        assertEquals(8, curve.getCtrlX2());
        assertEquals(8, curve.getCtrlY2());
        assertEquals(new Point2D.Double(0, 8), curve.getCtrlP1());
        assertEquals(new Point2D.Double(8, 8), curve.getCtrlP2());
        assertEquals(8, curve.getFlatness());
        assertEquals(64, curve.getFlatnessSq());
        assertEquals(64, CubicCurve2D.getFlatnessSq(0, 0, 0, 8, 8, 8, 8, 0));
        CubicCurve2D left = new CubicCurve2D.Double(), right = new CubicCurve2D.Float();
        curve.subdivide(left, right);
        assertEquals(new Point2D.Double(4, 6), left.getP2());
        assertEquals(left.getP2(), right.getP1());
        assertTrue(curve.contains(4, 5));
        assertFalse(curve.contains(curve.getCtrlP2()));
        assertTrue(curve.contains(INSIDE));
        assertTrue(curve.contains(3, 1, 2, 1));
        assertTrue(curve.intersects(INSIDE));
        assertFalse(curve.intersects(10, 0, 1, 1));
        Rectangle2D bounds = curve.getBounds2D();
        assertEquals(8, bounds.getWidth(), 1e-10);
        assertEquals(6, bounds.getHeight(), 1e-10);
        assertEquals(bounds.getBounds(), curve.getBounds());
        checkPath(curve.getPathIterator(null), PathIterator.SEG_CUBICTO);
        checkFlattened(curve.getPathIterator(null, 0.1));
        CubicCurve2D copy = (CubicCurve2D) curve.clone();
        copy.setCurve(new double[] {99, 1, 2, 3, 4, 5, 6, 7, 8}, 1);
        assertEquals(START, curve.getP1());
        assertEquals(1, copy.getX1());
    }

    private static void checkPath(PathIterator path, int segment) {
        double[] coords = new double[6];
        assertEquals(PathIterator.SEG_MOVETO, path.currentSegment(coords));
        path.next();
        assertEquals(segment, path.currentSegment(coords));
        path.next();
        assertTrue(path.isDone());
    }

    private static void checkFlattened(PathIterator path) {
        double[] coords = new double[6];
        assertEquals(PathIterator.SEG_MOVETO, path.currentSegment(coords));
        int segments = 0;
        for (path.next(); !path.isDone(); path.next()) {
            assertTrue(++segments < 1024);
            assertEquals(PathIterator.SEG_LINETO, path.currentSegment(coords));
        }
        assertTrue(segments > 0);
        assertEquals(8, coords[0]);
        assertEquals(0, coords[1]);
    }

    @Test
    void quadrantRotationHasExactInverseAndIndependentClone() {
        AffineTransform transform = new AffineTransform();
        transform.setToQuadrantRotation(1, 2, 3);
        assertEquals(new Point2D.Double(2, 4), transform.transform(new Point2D.Double(3, 3), null));
        AffineTransform copy = (AffineTransform) transform.clone();
        copy.quadrantRotate(-1, 2, 3);
        assertEquals(AffineTransform.TYPE_IDENTITY, copy.getType());
        assertEquals(AffineTransform.TYPE_QUADRANT_ROTATION,
                transform.getType() & AffineTransform.TYPE_MASK_ROTATION);
        copy.setToShear(2, 3);
        assertEquals(2, copy.getShearX());
        copy.setTransform(transform);
        assertEquals(transform, copy);
        copy.setToTranslation(2, -1);
        assertEquals(new Point2D.Double(2, -1), copy.transform(START, null));
    }
}
