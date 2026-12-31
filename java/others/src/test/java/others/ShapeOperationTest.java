// SPDX-License-Identifier: Apache-2.0

package others;

import java.util.*;
import java.awt.geom.*;
import java.awt.Rectangle;

import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings({"unchecked", "rawtypes", "deprecation", "removal"})
class ShapeOperationTest {

    @Test
    void checkAffineTransform() throws Exception {
        AffineTransform shape = new AffineTransform(1, 2, 0, 3, 4, 5);
        assertEquals("AffineTransform[[0.707106781186548, -0.707106781186548, 1.0], [0.707106781186548, 0.707106781186548, -0.414213562373095]]", AffineTransform.getRotateInstance(1.0, 1.0, 1.0, 1.0).toString());
    }

    @Test
    void checkAffineTransformrotate25018() throws Exception {
        AffineTransform shape = new AffineTransform(1, 2, 0, 3, 4, 5);
            shape.rotate(1.0);
        assertEquals("AffineTransform[[0.54030230586814, -0.841470984807896, 4.0], [3.605017566159969, -0.062035052011374, 5.0]]", shape.toString());
    }

    @Test
    void checkAffineTransformrotate25019() throws Exception {
        AffineTransform shape = new AffineTransform(1, 2, 0, 3, 4, 5);
            shape.rotate(1.0, 1.0, 1.0);
        assertEquals("AffineTransform[[0.54030230586814, -0.841470984807896, 5.301168678939757], [3.605017566159969, -0.062035052011374, 6.457017485851405]]", shape.toString());
    }

    @Test
    void checkAffineTransformrotate25020() throws Exception {
        AffineTransform shape = new AffineTransform(1, 2, 0, 3, 4, 5);
            shape.rotate(1.0, 1.0);
        assertEquals("AffineTransform[[0.707106781186548, -0.707106781186548, 4.0], [3.535533905932738, 0.707106781186548, 5.0]]", shape.toString());
    }

    @Test
    void checkAffineTransformrotate25021() throws Exception {
        AffineTransform shape = new AffineTransform(1, 2, 0, 3, 4, 5);
            shape.rotate(1.0, 1.0, 1.0, 1.0);
        assertEquals("AffineTransform[[0.707106781186548, -0.707106781186548, 5.0], [3.535533905932738, 0.707106781186548, 5.757359312880715]]", shape.toString());
    }

    @Test
    void checkAffineTransformsetToRotation25028() throws Exception {
        AffineTransform shape = new AffineTransform(1, 2, 0, 3, 4, 5);
            shape.setToRotation(1.0);
        assertEquals("AffineTransform[[0.54030230586814, -0.841470984807896, 0.0], [0.841470984807896, 0.54030230586814, 0.0]]", shape.toString());
    }

    @Test
    void checkAffineTransformsetToRotation25029() throws Exception {
        AffineTransform shape = new AffineTransform(1, 2, 0, 3, 4, 5);
            shape.setToRotation(1.0, 1.0, 1.0);
        assertEquals("AffineTransform[[0.54030230586814, -0.841470984807896, 1.301168678939757], [0.841470984807896, 0.54030230586814, -0.381773290676036]]", shape.toString());
    }

    @Test
    void checkAffineTransformsetToRotation25030() throws Exception {
        AffineTransform shape = new AffineTransform(1, 2, 0, 3, 4, 5);
            shape.setToRotation(1.0, 1.0);
        assertEquals("AffineTransform[[0.707106781186548, -0.707106781186548, 0.0], [0.707106781186548, 0.707106781186548, 0.0]]", shape.toString());
    }

    @Test
    void checkAffineTransformsetToRotation25031() throws Exception {
        AffineTransform shape = new AffineTransform(1, 2, 0, 3, 4, 5);
            shape.setToRotation(1.0, 1.0, 1.0, 1.0);
        assertEquals("AffineTransform[[0.707106781186548, -0.707106781186548, 1.0], [0.707106781186548, 0.707106781186548, -0.414213562373095]]", shape.toString());
    }

    @Test
    void checkAffineTransformsetToQuadrantRotation25032() throws Exception {
        AffineTransform shape = new AffineTransform(1, 2, 0, 3, 4, 5);
            shape.setToQuadrantRotation(1);
        assertEquals("AffineTransform[[0.0, -1.0, 0.0], [1.0, 0.0, 0.0]]", shape.toString());
    }

    @Test
    void checkAffineTransformsetTransform25037() throws Exception {
        AffineTransform shape = new AffineTransform(1, 2, 0, 3, 4, 5);
            shape.setTransform(1.0, 1.0, 1.0, 1.0, 1.0, 1.0);
        assertEquals("AffineTransform[[1.0, 1.0, 1.0], [1.0, 1.0, 1.0]]", shape.toString());
    }

    @Test
    void checkArc2DsetArc25069() throws Exception {
        Arc2D shape = new Arc2D.Double(1, 2, 6, 4, 0, 90, Arc2D.PIE);
            shape.setArc(1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1);
        assertEquals("java.awt.geom.Rectangle2D$Double[x=1.999695413509548,y=1.4825502516487497,w=2.2843406864775373E-4,h=0.008723545132608729]", shape.getBounds2D().toString());
    }

    @Test
    void checkArc2DsetArc25071() throws Exception {
        Arc2D shape = new Arc2D.Double(1, 2, 6, 4, 0, 90, Arc2D.PIE);
            shape.setArc(new Rectangle(0, 0, 2, 3), 1.0, 1.0, 1);
        assertEquals("java.awt.geom.Rectangle2D$Double[x=1.9993908270190959,y=1.4476507549462485,w=4.5686813729550746E-4,h=0.026170635397826186]", shape.getBounds2D().toString());
    }

    @Test
    void checkArc2DsetAngleStart25075() throws Exception {
        Arc2D shape = new Arc2D.Double(1, 2, 6, 4, 0, 90, Arc2D.PIE);
            shape.setAngleStart(1.0);
        assertEquals("java.awt.geom.Rectangle2D$Double[x=3.9476427806881493,y=2.0,w=3.0519003047810243,h=2.0]", shape.getBounds2D().toString());
    }

    @Test
    void checkArc2DsetAngles25079() throws Exception {
        Arc2D shape = new Arc2D.Double(1, 2, 6, 4, 0, 90, Arc2D.PIE);
            shape.setAngles(new Point2D.Double(1, 2), new Point2D.Double(1, 2));
        assertEquals("java.awt.geom.Rectangle2D$Double[x=1.0,y=2.0,w=6.0,h=4.0]", shape.getBounds2D().toString());
    }

    @Test
    void checkArc2D() throws Exception {
        Arc2D shape = new Arc2D.Double(1, 2, 6, 4, 0, 90, Arc2D.PIE);
        assertEquals(false, shape.intersects(1.0, 1.0, 1.0, 1.0));
    }

    @Test
    void checkArc2DDouble() throws Exception {
        Arc2D.Double shape = new Arc2D.Double(1, 2, 6, 4, 0, 90, Arc2D.PIE);
        assertEquals(1.0d, shape.x);
        assertEquals(2.0d, shape.y);
        assertEquals(6.0d, shape.width);
        assertEquals(4.0d, shape.height);
        assertEquals(0.0d, shape.start);
        assertEquals(90.0d, shape.extent);
        assertEquals("java.awt.geom.Rectangle2D$Double[x=0.0,y=0.0,w=0.0,h=0.0]", new java.awt.geom.Arc2D.Double().getBounds2D().toString());
        assertEquals("java.awt.geom.Rectangle2D$Double[x=0.0,y=0.0,w=0.0,h=0.0]", new java.awt.geom.Arc2D.Double(1).getBounds2D().toString());
        assertEquals("java.awt.geom.Rectangle2D$Double[x=1.9993908270190959,y=1.4476507549462485,w=4.5686813729550746E-4,h=0.026170635397826186]", new java.awt.geom.Arc2D.Double(new Rectangle(0, 0, 2, 3), 1.0, 1.0, 1).getBounds2D().toString());
        assertEquals(1.0d, shape.getX());
        assertEquals(2.0d, shape.getY());
        assertEquals(6.0d, shape.getWidth());
        assertEquals(4.0d, shape.getHeight());
        assertEquals(false, shape.isEmpty());
    }

    @Test
    void checkArc2DsetAngleStart25111() throws Exception {
        Arc2D.Double shape = new Arc2D.Double(1, 2, 6, 4, 0, 90, Arc2D.PIE);
            shape.setAngleStart(1.0);
        assertEquals("java.awt.geom.Rectangle2D$Double[x=3.9476427806881493,y=2.0,w=3.0519003047810243,h=2.0]", shape.getBounds2D().toString());
    }

    @Test
    void checkArc2DsetAngleExtent25112() throws Exception {
        Arc2D.Double shape = new Arc2D.Double(1, 2, 6, 4, 0, 90, Arc2D.PIE);
            shape.setAngleExtent(1.0);
        assertEquals("java.awt.geom.Rectangle2D$Double[x=4.0,y=3.965095187125433,w=3.0,h=0.034904812874567516]", shape.getBounds2D().toString());
    }

    @Test
    void checkArc2DFloat() throws Exception {
        Arc2D.Float shape = new Arc2D.Float(1, 2, 6, 4, 0, 90, Arc2D.PIE);
        assertEquals(1.0f, shape.x);
        assertEquals(2.0f, shape.y);
        assertEquals(6.0f, shape.width);
        assertEquals(4.0f, shape.height);
        assertEquals(90.0f, shape.extent);
        assertEquals("java.awt.geom.Rectangle2D$Float[x=0.0,y=0.0,w=0.0,h=0.0]", new java.awt.geom.Arc2D.Float(1).getBounds2D().toString());
        assertEquals("java.awt.geom.Rectangle2D$Float[x=1.9993908,y=1.4476508,w=4.5686815E-4,h=0.026170636]", new java.awt.geom.Arc2D.Float(new Rectangle(0, 0, 2, 3), 1.0f, 1.0f, 1).getBounds2D().toString());
        assertEquals(1.0d, shape.getX());
        assertEquals(2.0d, shape.getY());
        assertEquals(6.0d, shape.getWidth());
        assertEquals(4.0d, shape.getHeight());
        assertEquals(0.0d, shape.getAngleStart());
        assertEquals(90.0d, shape.getAngleExtent());
        assertEquals(false, shape.isEmpty());
    }

    @Test
    void checkArc2DsetArc25132() throws Exception {
        Arc2D.Float shape = new Arc2D.Float(1, 2, 6, 4, 0, 90, Arc2D.PIE);
            shape.setArc(1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1);
        assertEquals("java.awt.geom.Rectangle2D$Float[x=1.9996954,y=1.4825503,w=2.2843407E-4,h=0.008723545]", shape.getBounds2D().toString());
    }

    @Test
    void checkArc2DsetAngleStart25133() throws Exception {
        Arc2D.Float shape = new Arc2D.Float(1, 2, 6, 4, 0, 90, Arc2D.PIE);
            shape.setAngleStart(1.0);
        assertEquals("java.awt.geom.Rectangle2D$Float[x=3.9476428,y=2.0,w=3.0519004,h=2.0]", shape.getBounds2D().toString());
    }

    @Test
    void checkCubicCurve2DsetCurve25176() throws Exception {
        CubicCurve2D shape = new CubicCurve2D.Double(0, 0, 1, 2, 3, 4, 5, 6);
            shape.setCurve(1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0);
        assertEquals("java.awt.geom.Rectangle2D$Double[x=1.0,y=1.0,w=0.0,h=0.0]", shape.getBounds2D().toString());
    }

    @Test
    void checkCubicCurve2DsetCurve25179() throws Exception {
        CubicCurve2D shape = new CubicCurve2D.Double(0, 0, 1, 2, 3, 4, 5, 6);
        assertThrows(java.lang.ArrayIndexOutOfBoundsException.class, () -> { shape.setCurve(new java.awt.geom.Point2D[]{new Point2D.Double(1, 2), new Point2D.Double(1, 2), new Point2D.Double(1, 2)}, 1); });
    }

    @Test
    void checkCubicCurve2DsetCurve25180() throws Exception {
        CubicCurve2D shape = new CubicCurve2D.Double(0, 0, 1, 2, 3, 4, 5, 6);
            shape.setCurve(new CubicCurve2D.Double());
        assertEquals("java.awt.geom.Rectangle2D$Double[x=0.0,y=0.0,w=0.0,h=0.0]", shape.getBounds2D().toString());
    }

    @Test
    void checkCubicCurve2D() throws Exception {
        CubicCurve2D shape = new CubicCurve2D.Double(0, 0, 1, 2, 3, 4, 5, 6);
        assertEquals(0.0d, CubicCurve2D.getFlatness(1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0));
        assertEquals(0.0d, CubicCurve2D.getFlatnessSq(new double[]{0,1,2,3,4,5,6,7,8,9}, 1));
    }

    @Test
    void checkCubicCurve2DDouble() throws Exception {
        CubicCurve2D.Double shape = new CubicCurve2D.Double(0, 0, 1, 2, 3, 4, 5, 6);
        assertEquals(0.0d, shape.x1);
        assertEquals(0.0d, shape.y1);
        assertEquals(1.0d, shape.ctrlx1);
        assertEquals(2.0d, shape.ctrly1);
        assertEquals(3.0d, shape.ctrlx2);
        assertEquals(4.0d, shape.ctrly2);
        assertEquals(5.0d, shape.x2);
        assertEquals(6.0d, shape.y2);
        assertEquals("java.awt.geom.Rectangle2D$Double[x=1.0,y=1.0,w=0.0,h=0.0]", new java.awt.geom.CubicCurve2D.Double(1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0).getBounds2D().toString());
        assertEquals(0.0d, shape.getX1());
        assertEquals(0.0d, shape.getY1());
        assertEquals("Point2D.Double[0.0, 0.0]", shape.getP1().toString());
        assertEquals(1.0d, shape.getCtrlX1());
        assertEquals(2.0d, shape.getCtrlY1());
        assertEquals("Point2D.Double[1.0, 2.0]", shape.getCtrlP1().toString());
        assertEquals(3.0d, shape.getCtrlX2());
        assertEquals(4.0d, shape.getCtrlY2());
        assertEquals("Point2D.Double[3.0, 4.0]", shape.getCtrlP2().toString());
        assertEquals(5.0d, shape.getX2());
        assertEquals(6.0d, shape.getY2());
        assertEquals("Point2D.Double[5.0, 6.0]", shape.getP2().toString());
    }

    @Test
    void checkCubicCurve2DsetCurve25226() throws Exception {
        CubicCurve2D.Double shape = new CubicCurve2D.Double(0, 0, 1, 2, 3, 4, 5, 6);
            shape.setCurve(1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0);
        assertEquals("java.awt.geom.Rectangle2D$Double[x=1.0,y=1.0,w=0.0,h=0.0]", shape.getBounds2D().toString());
    }

    @Test
    void checkCubicCurve2DFloat() throws Exception {
        CubicCurve2D.Float shape = new CubicCurve2D.Float(0, 0, 1, 2, 3, 4, 5, 6);
        assertEquals(0.0f, shape.x1);
        assertEquals(0.0f, shape.y1);
        assertEquals(2.0f, shape.ctrly1);
        assertEquals(3.0f, shape.ctrlx2);
        assertEquals(4.0f, shape.ctrly2);
        assertEquals(5.0f, shape.x2);
        assertEquals(6.0f, shape.y2);
        assertEquals(0.0d, shape.getX1());
        assertEquals(0.0d, shape.getY1());
        assertEquals("Point2D.Float[0.0, 0.0]", shape.getP1().toString());
        assertEquals(1.0d, shape.getCtrlX1());
        assertEquals(2.0d, shape.getCtrlY1());
        assertEquals(3.0d, shape.getCtrlX2());
        assertEquals(4.0d, shape.getCtrlY2());
        assertEquals("Point2D.Float[3.0, 4.0]", shape.getCtrlP2().toString());
        assertEquals(5.0d, shape.getX2());
        assertEquals(6.0d, shape.getY2());
        assertEquals("Point2D.Float[5.0, 6.0]", shape.getP2().toString());
    }

    @Test
    void checkCubicCurve2DsetCurve25250() throws Exception {
        CubicCurve2D.Float shape = new CubicCurve2D.Float(0, 0, 1, 2, 3, 4, 5, 6);
            shape.setCurve(1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0);
        assertEquals("java.awt.geom.Rectangle2D$Double[x=1.0,y=1.0,w=0.0,h=0.0]", shape.getBounds2D().toString());
    }

    @Test
    void checkCubicCurve2DsetCurve25251() throws Exception {
        CubicCurve2D.Float shape = new CubicCurve2D.Float(0, 0, 1, 2, 3, 4, 5, 6);
            shape.setCurve(1.0f, 1.0f, 1.0f, 1.0f, 1.0f, 1.0f, 1.0f, 1.0f);
        assertEquals("java.awt.geom.Rectangle2D$Double[x=1.0,y=1.0,w=0.0,h=0.0]", shape.getBounds2D().toString());
    }

    @Test
    void checkDimension2D() throws Exception {
        Dimension2D shape = new java.awt.Dimension(6, 4);
        assertEquals(6.0d, shape.getWidth());
    }

    @Test
    void checkEllipse2D() throws Exception {
        Ellipse2D shape = new Ellipse2D.Double(1, 2, 6, 4);
        assertEquals(false, shape.contains(1.0, 1.0));
        assertEquals(false, shape.intersects(1.0, 1.0, 1.0, 1.0));
        assertEquals(false, shape.contains(1.0, 1.0, 1.0, 1.0));
    }

    @Test
    void checkEllipse2DDouble() throws Exception {
        Ellipse2D.Double shape = new Ellipse2D.Double(1, 2, 6, 4);
        assertEquals(1.0d, shape.x);
        assertEquals(2.0d, shape.y);
        assertEquals(6.0d, shape.width);
        assertEquals(4.0d, shape.height);
        assertEquals("java.awt.geom.Rectangle2D$Double[x=0.0,y=0.0,w=0.0,h=0.0]", new java.awt.geom.Ellipse2D.Double().getBounds2D().toString());
        assertEquals(1.0d, shape.getX());
        assertEquals(2.0d, shape.getY());
        assertEquals(6.0d, shape.getWidth());
        assertEquals(4.0d, shape.getHeight());
        assertEquals(false, shape.isEmpty());
        assertEquals("java.awt.geom.Rectangle2D$Double[x=1.0,y=2.0,w=6.0,h=4.0]", shape.getBounds2D().toString());
    }

    @Test
    void checkEllipse2DsetFrame25279() throws Exception {
        Ellipse2D.Double shape = new Ellipse2D.Double(1, 2, 6, 4);
            shape.setFrame(1.0, 1.0, 1.0, 1.0);
        assertEquals("java.awt.geom.Rectangle2D$Double[x=1.0,y=1.0,w=1.0,h=1.0]", shape.getBounds2D().toString());
    }

    @Test
    void checkEllipse2DFloat() throws Exception {
        Ellipse2D.Float shape = new Ellipse2D.Float(1, 2, 6, 4);
        assertEquals(2.0f, shape.y);
        assertEquals(6.0f, shape.width);
        assertEquals(4.0f, shape.height);
        assertEquals(1.0d, shape.getX());
        assertEquals(2.0d, shape.getY());
        assertEquals(6.0d, shape.getWidth());
        assertEquals(4.0d, shape.getHeight());
        assertEquals(false, shape.isEmpty());
        assertEquals("java.awt.geom.Rectangle2D$Float[x=1.0,y=2.0,w=6.0,h=4.0]", shape.getBounds2D().toString());
    }

    @Test
    void checkGeneralPath() throws Exception {
        GeneralPath shape = new GeneralPath();
        shape.moveTo(0, 0);
        shape.lineTo(4, 2);
        assertEquals("java.awt.geom.Rectangle2D$Double[x=0.0,y=0.0,w=0.0,h=0.0]", new java.awt.geom.GeneralPath(1).getBounds2D().toString());
    }

    @Test
    void checkLine2DsetLine25322() throws Exception {
        Line2D shape = new Line2D.Double(1, 2, 6, 4);
            shape.setLine(1.0, 1.0, 1.0, 1.0);
        assertEquals("java.awt.geom.Rectangle2D$Double[x=1.0,y=1.0,w=0.0,h=0.0]", shape.getBounds2D().toString());
    }

    @Test
    void checkLine2D() throws Exception {
        Line2D shape = new Line2D.Double(1, 2, 6, 4);
        assertEquals(0.0d, Line2D.ptSegDist(1.0, 1.0, 1.0, 1.0, 1.0, 1.0));
        assertTrue(Double.isNaN(Line2D.ptLineDistSq(1.0, 1.0, 1.0, 1.0, 1.0, 1.0)));
        assertTrue(Double.isNaN(Line2D.ptLineDist(1.0, 1.0, 1.0, 1.0, 1.0, 1.0)));
    }

    @Test
    void checkLine2DDouble() throws Exception {
        Line2D.Double shape = new Line2D.Double(1, 2, 6, 4);
        assertEquals(2.0d, shape.y1);
        assertEquals(6.0d, shape.x2);
        assertEquals("java.awt.geom.Rectangle2D$Double[x=0.0,y=0.0,w=0.0,h=0.0]", new java.awt.geom.Line2D.Double().getBounds2D().toString());
        assertEquals("java.awt.geom.Rectangle2D$Double[x=1.0,y=2.0,w=0.0,h=0.0]", new java.awt.geom.Line2D.Double(new Point2D.Double(1, 2), new Point2D.Double(1, 2)).getBounds2D().toString());
        assertEquals(1.0d, shape.getX1());
        assertEquals(2.0d, shape.getY1());
        assertEquals(6.0d, shape.getX2());
        assertEquals(4.0d, shape.getY2());
        assertEquals("java.awt.geom.Rectangle2D$Double[x=1.0,y=2.0,w=5.0,h=2.0]", shape.getBounds2D().toString());
    }

    @Test
    void checkLine2DFloat() throws Exception {
        Line2D.Float shape = new Line2D.Float(1, 2, 6, 4);
        assertEquals(1.0f, shape.x1);
        assertEquals(6.0f, shape.x2);
        assertEquals(4.0f, shape.y2);
        assertEquals("java.awt.geom.Rectangle2D$Float[x=1.0,y=1.0,w=0.0,h=0.0]", new java.awt.geom.Line2D.Float(1.0f, 1.0f, 1.0f, 1.0f).getBounds2D().toString());
        assertEquals(1.0d, shape.getX1());
        assertEquals(2.0d, shape.getY1());
        assertEquals("Point2D.Float[1.0, 2.0]", shape.getP1().toString());
        assertEquals(6.0d, shape.getX2());
        assertEquals(4.0d, shape.getY2());
        assertEquals("Point2D.Float[6.0, 4.0]", shape.getP2().toString());
        assertEquals("java.awt.geom.Rectangle2D$Float[x=1.0,y=2.0,w=5.0,h=2.0]", shape.getBounds2D().toString());
    }

    @Test
    void checkLine2DsetLine25383() throws Exception {
        Line2D.Float shape = new Line2D.Float(1, 2, 6, 4);
            shape.setLine(1.0, 1.0, 1.0, 1.0);
        assertEquals("java.awt.geom.Rectangle2D$Float[x=1.0,y=1.0,w=0.0,h=0.0]", shape.getBounds2D().toString());
    }

    @Test
    void checkPath2DDouble() throws Exception {
        Path2D.Double shape = new Path2D.Double();
        shape.moveTo(0, 0);
        shape.lineTo(4, 2);
        assertEquals("java.awt.geom.Rectangle2D$Double[x=0.0,y=0.0,w=2.0,h=3.0]", new java.awt.geom.Path2D.Double(new Rectangle(0, 0, 2, 3)).getBounds2D().toString());
        assertEquals("java.awt.geom.Rectangle2D$Double[x=0.0,y=0.0,w=4.0,h=2.0]", shape.getBounds2D().toString());
    }

    @Test
    void checkPath2DmoveTo25427() throws Exception {
        Path2D.Double shape = new Path2D.Double();
        shape.moveTo(0, 0);
        shape.lineTo(4, 2);
            shape.moveTo(1.0, 1.0);
        assertEquals("java.awt.geom.Rectangle2D$Double[x=0.0,y=0.0,w=4.0,h=2.0]", shape.getBounds2D().toString());
    }

    @Test
    void checkPath2DlineTo25428() throws Exception {
        Path2D.Double shape = new Path2D.Double();
        shape.moveTo(0, 0);
        shape.lineTo(4, 2);
            shape.lineTo(1.0, 1.0);
        assertEquals("java.awt.geom.Rectangle2D$Double[x=0.0,y=0.0,w=4.0,h=2.0]", shape.getBounds2D().toString());
    }

    @Test
    void checkPath2DquadTo25429() throws Exception {
        Path2D.Double shape = new Path2D.Double();
        shape.moveTo(0, 0);
        shape.lineTo(4, 2);
            shape.quadTo(1.0, 1.0, 1.0, 1.0);
        assertEquals("java.awt.geom.Rectangle2D$Double[x=0.0,y=0.0,w=4.0,h=2.0]", shape.getBounds2D().toString());
    }

    @Test
    void checkPath2Dtransform25432() throws Exception {
        Path2D.Double shape = new Path2D.Double();
        shape.moveTo(0, 0);
        shape.lineTo(4, 2);
            shape.transform(AffineTransform.getTranslateInstance(1, 2));
        assertEquals("java.awt.geom.Rectangle2D$Double[x=1.0,y=2.0,w=4.0,h=2.0]", shape.getBounds2D().toString());
    }

    @Test
    void checkPath2DFloat() throws Exception {
        Path2D.Float shape = new Path2D.Float();
        shape.moveTo(0, 0);
        shape.lineTo(4, 2);
        assertEquals("java.awt.geom.Rectangle2D$Double[x=0.0,y=0.0,w=0.0,h=0.0]", new java.awt.geom.Path2D.Float(1, 1).getBounds2D().toString());
        assertEquals("java.awt.geom.Rectangle2D$Double[x=1.0,y=2.0,w=2.0,h=3.0]", new java.awt.geom.Path2D.Float(new Rectangle(0, 0, 2, 3), AffineTransform.getTranslateInstance(1, 2)).getBounds2D().toString());
        assertEquals("java.awt.geom.Rectangle2D$Double[x=0.0,y=0.0,w=4.0,h=2.0]", shape.getBounds2D().toString());
    }

    @Test
    void checkPath2DmoveTo25443() throws Exception {
        Path2D.Float shape = new Path2D.Float();
        shape.moveTo(0, 0);
        shape.lineTo(4, 2);
            shape.moveTo(1.0, 1.0);
        assertEquals("java.awt.geom.Rectangle2D$Double[x=0.0,y=0.0,w=4.0,h=2.0]", shape.getBounds2D().toString());
    }

    @Test
    void checkPath2DlineTo25445() throws Exception {
        Path2D.Float shape = new Path2D.Float();
        shape.moveTo(0, 0);
        shape.lineTo(4, 2);
            shape.lineTo(1.0, 1.0);
        assertEquals("java.awt.geom.Rectangle2D$Double[x=0.0,y=0.0,w=4.0,h=2.0]", shape.getBounds2D().toString());
    }

    @Test
    void checkPath2DquadTo25447() throws Exception {
        Path2D.Float shape = new Path2D.Float();
        shape.moveTo(0, 0);
        shape.lineTo(4, 2);
            shape.quadTo(1.0, 1.0, 1.0, 1.0);
        assertEquals("java.awt.geom.Rectangle2D$Double[x=0.0,y=0.0,w=4.0,h=2.0]", shape.getBounds2D().toString());
    }

    @Test
    void checkPath2Dtransform25452() throws Exception {
        Path2D.Float shape = new Path2D.Float();
        shape.moveTo(0, 0);
        shape.lineTo(4, 2);
            shape.transform(AffineTransform.getTranslateInstance(1, 2));
        assertEquals("java.awt.geom.Rectangle2D$Double[x=1.0,y=2.0,w=4.0,h=2.0]", shape.getBounds2D().toString());
    }

    @Test
    void checkPoint2DDouble() throws Exception {
        Point2D.Double shape = new Point2D.Double(1, 2);
        assertEquals(1.0d, shape.x);
        assertEquals(1.0d, shape.getX());
        assertEquals(2.0d, shape.getY());
    }

    @Test
    void checkPoint2DsetLocation25491() throws Exception {
        Point2D.Double shape = new Point2D.Double(1, 2);
            shape.setLocation(1.0, 1.0);
        assertEquals("Point2D.Double[1.0, 1.0]", shape.toString());
    }

    @Test
    void checkPoint2DFloat() throws Exception {
        Point2D.Float shape = new Point2D.Float(1, 2);
        assertEquals(2.0f, shape.y);
        assertEquals(1.0d, shape.getX());
        assertEquals(2.0d, shape.getY());
    }

    @Test
    void checkPoint2DsetLocation25500() throws Exception {
        Point2D.Float shape = new Point2D.Float(1, 2);
            shape.setLocation(1.0, 1.0);
        assertEquals("Point2D.Float[1.0, 1.0]", shape.toString());
    }

    @Test
    void checkQuadCurve2DsetCurve25514() throws Exception {
        QuadCurve2D shape = new QuadCurve2D.Double(1, 2, 3, 4, 5, 6);
            shape.setCurve(1.0, 1.0, 1.0, 1.0, 1.0, 1.0);
        assertEquals("java.awt.geom.Rectangle2D$Double[x=1.0,y=1.0,w=0.0,h=0.0]", shape.getBounds2D().toString());
    }

    @Test
    void checkQuadCurve2DsetCurve25517() throws Exception {
        QuadCurve2D shape = new QuadCurve2D.Double(1, 2, 3, 4, 5, 6);
        assertThrows(java.lang.ArrayIndexOutOfBoundsException.class, () -> { shape.setCurve(new java.awt.geom.Point2D[]{new Point2D.Double(1, 2), new Point2D.Double(1, 2), new Point2D.Double(1, 2)}, 1); });
    }

    @Test
    void checkQuadCurve2DsetCurve25518() throws Exception {
        QuadCurve2D shape = new QuadCurve2D.Double(1, 2, 3, 4, 5, 6);
            shape.setCurve(new QuadCurve2D.Double());
        assertEquals("java.awt.geom.Rectangle2D$Double[x=0.0,y=0.0,w=0.0,h=0.0]", shape.getBounds2D().toString());
    }

    @Test
    void checkQuadCurve2D() throws Exception {
        QuadCurve2D shape = new QuadCurve2D.Double(1, 2, 3, 4, 5, 6);
        assertEquals(0.0d, QuadCurve2D.getFlatness(1.0, 1.0, 1.0, 1.0, 1.0, 1.0));
        assertEquals(0.0d, QuadCurve2D.getFlatnessSq(new double[]{0,1,2,3,4,5,6,7,8,9}, 1));
    }

    @Test
    void checkQuadCurve2DDouble() throws Exception {
        QuadCurve2D.Double shape = new QuadCurve2D.Double(1, 2, 3, 4, 5, 6);
        assertEquals(1.0d, shape.x1);
        assertEquals(2.0d, shape.y1);
        assertEquals(4.0d, shape.ctrly);
        assertEquals(5.0d, shape.x2);
        assertEquals(6.0d, shape.y2);
        assertEquals(1.0d, shape.getX1());
        assertEquals(2.0d, shape.getY1());
        assertEquals("Point2D.Double[1.0, 2.0]", shape.getP1().toString());
        assertEquals(3.0d, shape.getCtrlX());
        assertEquals(4.0d, shape.getCtrlY());
        assertEquals(5.0d, shape.getX2());
        assertEquals(6.0d, shape.getY2());
        assertEquals("Point2D.Double[5.0, 6.0]", shape.getP2().toString());
    }

    @Test
    void checkQuadCurve2DsetCurve25559() throws Exception {
        QuadCurve2D.Double shape = new QuadCurve2D.Double(1, 2, 3, 4, 5, 6);
            shape.setCurve(1.0, 1.0, 1.0, 1.0, 1.0, 1.0);
        assertEquals("java.awt.geom.Rectangle2D$Double[x=1.0,y=1.0,w=0.0,h=0.0]", shape.getBounds2D().toString());
    }

    @Test
    void checkQuadCurve2DFloat() throws Exception {
        QuadCurve2D.Float shape = new QuadCurve2D.Float(1, 2, 3, 4, 5, 6);
        assertEquals(1.0f, shape.x1);
        assertEquals(2.0f, shape.y1);
        assertEquals(3.0f, shape.ctrlx);
        assertEquals(4.0f, shape.ctrly);
        assertEquals(5.0f, shape.x2);
        assertEquals(6.0f, shape.y2);
        assertEquals("java.awt.geom.Rectangle2D$Double[x=1.0,y=1.0,w=0.0,h=0.0]", new java.awt.geom.QuadCurve2D.Float(1.0f, 1.0f, 1.0f, 1.0f, 1.0f, 1.0f).getBounds2D().toString());
        assertEquals(1.0d, shape.getX1());
        assertEquals(2.0d, shape.getY1());
        assertEquals("Point2D.Float[1.0, 2.0]", shape.getP1().toString());
        assertEquals(3.0d, shape.getCtrlX());
        assertEquals(4.0d, shape.getCtrlY());
        assertEquals("Point2D.Float[3.0, 4.0]", shape.getCtrlPt().toString());
        assertEquals(5.0d, shape.getX2());
        assertEquals(6.0d, shape.getY2());
        assertEquals("Point2D.Float[5.0, 6.0]", shape.getP2().toString());
    }

    @Test
    void checkQuadCurve2DsetCurve25578() throws Exception {
        QuadCurve2D.Float shape = new QuadCurve2D.Float(1, 2, 3, 4, 5, 6);
            shape.setCurve(1.0, 1.0, 1.0, 1.0, 1.0, 1.0);
        assertEquals("java.awt.geom.Rectangle2D$Double[x=1.0,y=1.0,w=0.0,h=0.0]", shape.getBounds2D().toString());
    }

    @Test
    void checkQuadCurve2DsetCurve25579() throws Exception {
        QuadCurve2D.Float shape = new QuadCurve2D.Float(1, 2, 3, 4, 5, 6);
            shape.setCurve(1.0f, 1.0f, 1.0f, 1.0f, 1.0f, 1.0f);
        assertEquals("java.awt.geom.Rectangle2D$Double[x=1.0,y=1.0,w=0.0,h=0.0]", shape.getBounds2D().toString());
    }

    @Test
    void checkRectangle2D() throws Exception {
        Rectangle2D shape = new Rectangle2D.Double(1, 2, 6, 4);
        assertEquals(2, shape.outcode(1.0, 1.0));
        assertEquals("java.awt.geom.Rectangle2D$Double[x=1.0,y=2.0,w=6.0,h=4.0]", shape.getBounds2D().toString());
        assertEquals(0, shape.getPathIterator(AffineTransform.getTranslateInstance(1, 2)).currentSegment(new double[6]));
        assertEquals(0, shape.getPathIterator(AffineTransform.getTranslateInstance(1, 2), 1.0).currentSegment(new double[6]));
    }

    @Test
    void checkRectangle2DDouble() throws Exception {
        Rectangle2D.Double shape = new Rectangle2D.Double(1, 2, 6, 4);
        assertEquals(1.0d, shape.getX());
        assertEquals(2.0d, shape.getY());
        assertEquals(6.0d, shape.getWidth());
        assertEquals(4.0d, shape.getHeight());
        assertEquals(false, shape.isEmpty());
        assertEquals(2, shape.outcode(1.0, 1.0));
        assertEquals("java.awt.geom.Rectangle2D$Double[x=1.0,y=2.0,w=6.0,h=4.0]", shape.getBounds2D().toString());
        assertEquals("java.awt.geom.Rectangle2D$Double[x=0.0,y=0.0,w=7.0,h=6.0]", shape.createUnion(new Rectangle(0, 0, 2, 3)).toString());
    }

    @Test
    void checkRectangle2DsetRect25620() throws Exception {
        Rectangle2D.Double shape = new Rectangle2D.Double(1, 2, 6, 4);
            shape.setRect(1.0, 1.0, 1.0, 1.0);
        assertEquals("java.awt.geom.Rectangle2D$Double[x=1.0,y=1.0,w=1.0,h=1.0]", shape.getBounds2D().toString());
    }

    @Test
    void checkRectangle2DsetRect25621() throws Exception {
        Rectangle2D.Double shape = new Rectangle2D.Double(1, 2, 6, 4);
            shape.setRect(new Rectangle(0, 0, 2, 3));
        assertEquals("java.awt.geom.Rectangle2D$Double[x=0.0,y=0.0,w=2.0,h=3.0]", shape.getBounds2D().toString());
    }

    @Test
    void checkRectangle2DFloat() throws Exception {
        Rectangle2D.Float shape = new Rectangle2D.Float(1, 2, 6, 4);
        assertEquals(1.0d, shape.getX());
        assertEquals(2.0d, shape.getY());
        assertEquals(6.0d, shape.getWidth());
        assertEquals(4.0d, shape.getHeight());
        assertEquals("java.awt.geom.Rectangle2D$Float[x=1.0,y=2.0,w=6.0,h=4.0]", shape.getBounds2D().toString());
    }

    @Test
    void checkRectangle2DsetRect25639() throws Exception {
        Rectangle2D.Float shape = new Rectangle2D.Float(1, 2, 6, 4);
            shape.setRect(1.0f, 1.0f, 1.0f, 1.0f);
        assertEquals("java.awt.geom.Rectangle2D$Float[x=1.0,y=1.0,w=1.0,h=1.0]", shape.getBounds2D().toString());
    }

    @Test
    void checkRectangle2DsetRect25641() throws Exception {
        Rectangle2D.Float shape = new Rectangle2D.Float(1, 2, 6, 4);
            shape.setRect(new Rectangle(0, 0, 2, 3));
        assertEquals("java.awt.geom.Rectangle2D$Float[x=0.0,y=0.0,w=2.0,h=3.0]", shape.getBounds2D().toString());
    }

    @Test
    void checkRectangularShape() throws Exception {
        RectangularShape shape = new Rectangle2D.Double(1, 2, 6, 4);
        assertEquals(true, shape.contains(new Point2D.Double(1, 2)));
        assertEquals(false, shape.contains(new Rectangle(0, 0, 2, 3)));
    }

    @Test
    void checkRoundRectangle2DsetRoundRect25678() throws Exception {
        RoundRectangle2D shape = new RoundRectangle2D.Double(1, 2, 6, 4, 2, 2);
            shape.setRoundRect(1.0, 1.0, 1.0, 1.0, 1.0, 1.0);
        assertEquals("java.awt.geom.Rectangle2D$Double[x=1.0,y=1.0,w=1.0,h=1.0]", shape.getBounds2D().toString());
    }

    @Test
    void checkRoundRectangle2D() throws Exception {
        RoundRectangle2D shape = new RoundRectangle2D.Double(1, 2, 6, 4, 2, 2);
        assertEquals(false, shape.contains(1.0, 1.0));
        assertEquals(0, shape.getPathIterator(AffineTransform.getTranslateInstance(1, 2)).currentSegment(new double[6]));
    }

    @Test
    void checkRoundRectangle2DDouble() throws Exception {
        RoundRectangle2D.Double shape = new RoundRectangle2D.Double(1, 2, 6, 4, 2, 2);
        assertEquals(1.0d, shape.x);
        assertEquals(2.0d, shape.y);
        assertEquals(4.0d, shape.height);
        assertEquals(2.0d, shape.arcwidth);
        assertEquals(2.0d, shape.archeight);
        assertEquals("java.awt.geom.Rectangle2D$Double[x=0.0,y=0.0,w=0.0,h=0.0]", new java.awt.geom.RoundRectangle2D.Double().getBounds2D().toString());
        assertEquals(1.0d, shape.getX());
        assertEquals(2.0d, shape.getY());
        assertEquals(6.0d, shape.getWidth());
        assertEquals(4.0d, shape.getHeight());
        assertEquals(2.0d, shape.getArcWidth());
        assertEquals(2.0d, shape.getArcHeight());
        assertEquals(false, shape.isEmpty());
        assertEquals("java.awt.geom.Rectangle2D$Double[x=1.0,y=2.0,w=6.0,h=4.0]", shape.getBounds2D().toString());
    }

    @Test
    void checkRoundRectangle2DsetRoundRect25703() throws Exception {
        RoundRectangle2D.Double shape = new RoundRectangle2D.Double(1, 2, 6, 4, 2, 2);
            shape.setRoundRect(1.0, 1.0, 1.0, 1.0, 1.0, 1.0);
        assertEquals("java.awt.geom.Rectangle2D$Double[x=1.0,y=1.0,w=1.0,h=1.0]", shape.getBounds2D().toString());
    }

    @Test
    void checkRoundRectangle2DFloat() throws Exception {
        RoundRectangle2D.Float shape = new RoundRectangle2D.Float(1, 2, 6, 4, 2, 2);
        assertEquals(1.0f, shape.x);
        assertEquals(2.0f, shape.y);
        assertEquals(6.0f, shape.width);
        assertEquals(4.0f, shape.height);
        assertEquals(1.0d, shape.getX());
        assertEquals(2.0d, shape.getY());
        assertEquals(6.0d, shape.getWidth());
        assertEquals(4.0d, shape.getHeight());
        assertEquals(2.0d, shape.getArcWidth());
        assertEquals(2.0d, shape.getArcHeight());
        assertEquals(false, shape.isEmpty());
        assertEquals("java.awt.geom.Rectangle2D$Float[x=1.0,y=2.0,w=6.0,h=4.0]", shape.getBounds2D().toString());
    }
}
