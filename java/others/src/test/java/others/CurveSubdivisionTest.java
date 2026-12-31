// SPDX-License-Identifier: Apache-2.0
package others;

import java.awt.geom.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class CurveSubdivisionTest {
    static class Segment extends Line2D {
        final Line2D target;
        Segment() { super(); target = new Line2D.Double(); }
        public double getX1() { return target.getX1(); }
        public double getY1() { return target.getY1(); }
        public Point2D getP1() { return target.getP1(); }
        public double getX2() { return target.getX2(); }
        public double getY2() { return target.getY2(); }
        public Point2D getP2() { return target.getP2(); }
        public void setLine(double x1, double y1, double x2, double y2) { target.setLine(x1, y1, x2, y2); }
        public Rectangle2D getBounds2D() { return target.getBounds2D(); }
    }

    static class Quadratic extends QuadCurve2D {
        final QuadCurve2D target;
        Quadratic() { super(); target = new QuadCurve2D.Double(); }
        public double getX1() { return target.getX1(); }
        public double getY1() { return target.getY1(); }
        public Point2D getP1() { return target.getP1(); }
        public double getCtrlX() { return target.getCtrlX(); }
        public double getCtrlY() { return target.getCtrlY(); }
        public Point2D getCtrlPt() { return target.getCtrlPt(); }
        public double getX2() { return target.getX2(); }
        public double getY2() { return target.getY2(); }
        public Point2D getP2() { return target.getP2(); }
        public void setCurve(double x1, double y1, double cx, double cy, double x2, double y2) {
            target.setCurve(x1, y1, cx, cy, x2, y2);
        }
    }

    static class Cubic extends CubicCurve2D {
        final CubicCurve2D target;
        Cubic() { super(); target = new CubicCurve2D.Double(); }
        public double getX1() { return target.getX1(); }
        public double getY1() { return target.getY1(); }
        public Point2D getP1() { return target.getP1(); }
        public double getCtrlX1() { return target.getCtrlX1(); }
        public double getCtrlY1() { return target.getCtrlY1(); }
        public Point2D getCtrlP1() { return target.getCtrlP1(); }
        public double getCtrlX2() { return target.getCtrlX2(); }
        public double getCtrlY2() { return target.getCtrlY2(); }
        public Point2D getCtrlP2() { return target.getCtrlP2(); }
        public double getX2() { return target.getX2(); }
        public double getY2() { return target.getY2(); }
        public Point2D getP2() { return target.getP2(); }
        public void setCurve(double x1, double y1, double cx1, double cy1, double cx2, double cy2, double x2, double y2) {
            target.setCurve(x1, y1, cx1, cy1, cx2, cy2, x2, y2);
        }
    }


    @Test void interpolatedPointsShareAnEndpointButCurvatureIsReduced() {
        var curve = new Quadratic();
        curve.setCurve(new double[]{0, 0, 4, 8, 8, 0}, 0);
        assertEquals(8, curve.getFlatness());
        var left = new Quadratic();
        var right = new Quadratic();
        curve.subdivide(left, right);
        assertEquals(new Point2D.Double(4, 4), left.getP2());
        assertEquals(left.getP2(), right.getP1());
        assertTrue(left.getFlatness() < curve.getFlatness());
        assertEquals(new Point2D.Double(4, 8), curve.getCtrlPt());
    }

    @Test void subdivisionCanReuseTheOriginalCubicAsTheLeftOutput() {
        var curve = new Cubic();
        curve.setCurve(new double[]{1, 0, 0, 0, 8, 8, 8, 8, 0}, 1);
        var right = new Cubic();
        curve.subdivide(curve, right);
        assertEquals(new Point2D.Double(4, 6), curve.getP2());
        assertEquals(curve.getP2(), right.getP1());
        assertEquals(new Point2D.Double(8, 0), right.getP2());
        assertEquals(curve.getFlatness(), right.getFlatness(), 1e-9);
    }

    @Test void projectionBeyondTheEndUsesDifferentSegmentAndInfiniteLineDistances() {
        var line = new Segment();
        line.setLine(new Point2D.Double(1, 1), new Point2D.Double(4, 1));
        assertEquals(4, line.ptLineDist(7, 5));
        assertEquals(5, line.ptSegDist(7, 5));
        assertEquals(-1, line.relativeCCW(2, 2));
        assertTrue(line.intersectsLine(2, 0, 2, 2));
        assertFalse(line.intersectsLine(5, 0, 5, 2));
    }
}
