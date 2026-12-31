// SPDX-License-Identifier: Apache-2.0
package others;

import java.awt.Rectangle;
import java.awt.geom.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class ShapeBoundsTest {
    static class Vertex extends Point2D {
        double x, y;
        Vertex(double x, double y) { super(); setLocation(x, y); }
        public double getX() { return x; }
        public double getY() { return y; }
        public void setLocation(double x, double y) { this.x = x; this.y = y; }
    }

    static class Size extends Dimension2D {
        double w, h;
        Size(double w, double h) { super(); setSize(w, h); }
        public double getWidth() { return w; }
        public double getHeight() { return h; }
        public void setSize(double w, double h) { this.w = w; this.h = h; }
    }

    static class Box extends Rectangle2D {
        final Rectangle2D.Double frame = new Rectangle2D.Double();
        Box() { super(); }
        public double getX() { return frame.x; }
        public double getY() { return frame.y; }
        public double getWidth() { return frame.width; }
        public double getHeight() { return frame.height; }
        public boolean isEmpty() { return frame.isEmpty(); }
        public void setRect(double x, double y, double w, double h) { frame.setRect(x, y, w, h); }
        public int outcode(double x, double y) { return frame.outcode(x, y); }
        public Rectangle2D createIntersection(Rectangle2D r) { return frame.createIntersection(r); }
        public Rectangle2D createUnion(Rectangle2D r) { return frame.createUnion(r); }
    }

    static class Oval extends Ellipse2D {
        final Box frame = new Box();
        Oval() { super(); }
        public double getX() { return frame.getX(); }
        public double getY() { return frame.getY(); }
        public double getWidth() { return frame.getWidth(); }
        public double getHeight() { return frame.getHeight(); }
        public boolean isEmpty() { return frame.isEmpty(); }
        public Rectangle2D getBounds2D() { return frame.getBounds2D(); }
        public void setFrame(double x, double y, double w, double h) { frame.setRect(x, y, w, h); }
    }

    static class Rounded extends RoundRectangle2D {
        final RoundRectangle2D.Double frame = new RoundRectangle2D.Double();
        Rounded() { super(); }
        public double getX() { return frame.x; }
        public double getY() { return frame.y; }
        public double getWidth() { return frame.width; }
        public double getHeight() { return frame.height; }
        public boolean isEmpty() { return frame.isEmpty(); }
        public double getArcWidth() { return frame.arcwidth; }
        public double getArcHeight() { return frame.archeight; }
        public Rectangle2D getBounds2D() { return frame.getBounds2D(); }
        public void setRoundRect(double x, double y, double w, double h, double aw, double ah) {
            frame.setRoundRect(x, y, w, h, aw, ah);
        }
    }

    static class Region extends RectangularShape {
        final Rectangle2D.Double frame = new Rectangle2D.Double();
        Region() { super(); }
        public double getX() { return frame.x; }
        public double getY() { return frame.y; }
        public double getWidth() { return frame.width; }
        public double getHeight() { return frame.height; }
        public boolean isEmpty() { return frame.isEmpty(); }
        public void setFrame(double x, double y, double w, double h) { frame.setRect(x, y, w, h); }
        public Rectangle2D getBounds2D() { return frame.getBounds2D(); }
        public boolean contains(double x, double y) { return frame.contains(x, y); }
        public boolean contains(double x, double y, double w, double h) { return frame.contains(x, y, w, h); }
        public boolean intersects(double x, double y, double w, double h) { return frame.intersects(x, y, w, h); }
        public PathIterator getPathIterator(AffineTransform tx) { return frame.getPathIterator(tx); }
    }

    @Test void fractionalFramesRoundOutwardAndDoNotAliasTheirInputs() {
        var top = new Vertex(-1.25, 0.5);
        var size = new Size(4.5, 3);
        Region shape = new Region();
        shape.setFrame(top, size);
        top.setLocation(1, 2);
        size.setSize(0, 0);
        assertEquals(new Rectangle(-2, 0, 6, 4), shape.getBounds());
        assertTrue(shape.contains(top));
        assertEquals(1, shape.getCenterX());
        assertEquals(2, shape.getCenterY());
        shape.setFrameFromDiagonal(new Vertex(8, 9), new Vertex(2, 3));
        assertEquals(new Rectangle(2, 3, 6, 6), shape.getBounds());
    }

    @Test void equalFramesHaveDifferentCornerAndEdgeInclusion() {
        var box = new Box();
        box.setFrame(0, 0, 20, 10);
        var oval = new Oval();
        oval.setFrame(box);
        var rounded = new Rounded();
        rounded.setRoundRect(0, 0, 20, 10, 4, 4);
        assertTrue(box.contains(0, 0));
        assertFalse(rounded.contains(0, 0));
        assertTrue(rounded.contains(2, 0.5));
        assertFalse(oval.contains(2, 0.5));
        assertTrue(oval.intersects(9, 4, 2, 2));
        assertFalse(box.contains(20, 5));
        assertTrue(box.intersectsLine(-2, 2, 22, 2));
        assertFalse(box.intersectsLine(25, 8, 21, 9));
    }

    static class Sweep extends Arc2D {
        final Arc2D.Double arc = new Arc2D.Double();
        Sweep() { super(); }
        Sweep(int type) { super(type); }
        public double getX() { return arc.x; }
        public double getY() { return arc.y; }
        public double getWidth() { return arc.width; }
        public double getHeight() { return arc.height; }
        public boolean isEmpty() { return arc.isEmpty(); }
        public double getAngleStart() { return arc.start; }
        public double getAngleExtent() { return arc.extent; }
        public void setAngleStart(double value) { arc.start = value; }
        public void setAngleExtent(double value) { arc.extent = value; }
        public void setArc(double x, double y, double w, double h, double start, double extent, int type) {
            setArcType(type);
            arc.setArc(x, y, w, h, start, extent, type);
        }
        protected Rectangle2D makeBounds(double x, double y, double w, double h) {
            InvocationEvidence.callback();
            return new Rectangle2D.Double(x, y, w, h);
        }
    }

    static class Fine extends Arc2D.Double {
        Fine() { super(); }
        protected Rectangle2D makeBounds(double x, double y, double w, double h) {
            return super.makeBounds(x, y, w, h);
        }
    }

    static class Coarse extends Arc2D.Float {
        Coarse() { super(); }
        protected Rectangle2D makeBounds(double x, double y, double w, double h) {
            return super.makeBounds(x, y, w, h);
        }
    }

    @Test void pieBoundsIncludeCenterAndOpenBoundsOnlyCoverTheCurve() {
        var pie = new Sweep(Arc2D.PIE);
        var open = new Sweep();
        for (var arc : new Sweep[]{pie, open}) {
            arc.setFrame(0, 0, 20, 10);
            arc.setAngleStart(-30);
            arc.setAngleExtent(60);
        }
        assertEquals(10, pie.getBounds2D().getMinX(), 1e-9);
        assertEquals(10 + 5 * Math.sqrt(3), open.getBounds2D().getMinX(), 1e-9);
        assertEquals(20, open.getBounds2D().getMaxX(), 1e-9);
        assertTrue(pie.contains(12, 5));
        assertFalse(open.contains(12, 5));
        assertThrows(IllegalArgumentException.class, () -> new Sweep(99));
    }

    @Test void arcStorageControlsThePrecisionOfTheResultingBounds() {
        var fine = new Fine();
        var coarse = new Coarse();
        for (Arc2D arc : new Arc2D[]{fine, coarse}) arc.setArc(0.1, 1, 5, 4, 0, 360, Arc2D.OPEN);
        var a = assertInstanceOf(Rectangle2D.Double.class, fine.getBounds2D());
        var b = assertInstanceOf(Rectangle2D.Float.class, coarse.getBounds2D());
        assertEquals(0.1, a.getX());
        assertEquals((double) 0.1f, b.getX());
        assertTrue(a.toString().contains("[x=0.1,y=1.0,w=5.0,h=4.0]"));
        assertTrue(b.toString().contains("[x=0.1,y=1.0,w=5.0,h=4.0]"));
    }
}
