// SPDX-License-Identifier: Apache-2.0

package others;

import java.util.*;

import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings({"unchecked", "rawtypes", "deprecation", "removal"})
class DesktopScenarioTest {

    @Test
    void caseColorGetBlue20731() throws Exception {
        java.awt.Color value = java.awt.Color.RED;
        assertEquals(0, value.getBlue());
    }

    @Test
    void caseDimensionGetWidth21344() throws Exception {
        java.awt.Dimension value = new java.awt.Dimension(2,4);
        assertEquals(2.0d, value.getWidth());
    }

    @Test
    void caseDimensionGetHeight21345() throws Exception {
        java.awt.Dimension value = new java.awt.Dimension(2,4);
        assertEquals(4.0d, value.getHeight());
    }

    @Test
    void caseFontIsPlain21559() throws Exception {
        java.awt.Font value = new java.awt.Font("Dialog",0,12);
        assertEquals(true, value.isPlain());
    }

    @Test
    void caseFontIsItalic21561() throws Exception {
        java.awt.Font value = new java.awt.Font("Dialog",0,12);
        assertEquals(false, value.isItalic());
    }

    @Test
    void caseFontGetBaselineFor21572() throws Exception {
        java.awt.Font value = new java.awt.Font("Dialog",0,12);
        assertEquals((byte) 0, value.getBaselineFor('A'));
    }

    @Test
    void caseFontMetricsGetLeading21609() throws Exception {
        java.awt.FontMetrics value = new java.awt.image.BufferedImage(1,1,2).createGraphics().getFontMetrics();
        assertEquals(0, value.getLeading());
    }

    @Test
    void caseGradientPaintGetTransparency21700() throws Exception {
        java.awt.GradientPaint value = new java.awt.GradientPaint(0,0,java.awt.Color.RED,3,3,java.awt.Color.BLUE);
        assertEquals(1, value.getTransparency());
    }

    @Test
    void caseJobAttributesGetCopies22015() throws Exception {
        java.awt.JobAttributes value = new java.awt.JobAttributes();
        assertEquals(1, value.getCopies());
    }

    @Test
    void caseJobAttributesSetFileName22025() throws Exception {
        java.awt.JobAttributes value = new java.awt.JobAttributes();
            value.setFileName("one");
        assertEquals("one", value.getFileName());
    }

    @Test
    void caseJobAttributesGetFromPage22026() throws Exception {
        java.awt.JobAttributes value = new java.awt.JobAttributes();
        assertEquals(1, value.getFromPage());
    }

    @Test
    void caseJobAttributesGetMaxPage22028() throws Exception {
        java.awt.JobAttributes value = new java.awt.JobAttributes();
        assertEquals(2147483647, value.getMaxPage());
    }

    @Test
    void caseJobAttributesGetMinPage22030() throws Exception {
        java.awt.JobAttributes value = new java.awt.JobAttributes();
        assertEquals(1, value.getMinPage());
    }

    @Test
    void caseJobAttributesGetToPage22042() throws Exception {
        java.awt.JobAttributes value = new java.awt.JobAttributes();
        assertEquals(1, value.getToPage());
    }

    @Test
    void casePolygonContains22727() throws Exception {
        java.awt.Polygon value = new java.awt.Polygon(new int[]{0,1,2},new int[]{0,1,0},3);
        assertEquals(false, value.contains(2.5d, 2.5d));
    }

    @Test
    void casePolygonContains22732() throws Exception {
        java.awt.Polygon value = new java.awt.Polygon(new int[]{0,1,2},new int[]{0,1,0},3);
        assertEquals(false, value.contains(new java.awt.Rectangle(1,2,3,4)));
    }

    @Test
    void caseRectangleGetX22780() throws Exception {
        java.awt.Rectangle value = new java.awt.Rectangle(1,2,4,8);
        assertEquals(1.0d, value.getX());
    }

    @Test
    void caseRectangleGetY22781() throws Exception {
        java.awt.Rectangle value = new java.awt.Rectangle(1,2,4,8);
        assertEquals(2.0d, value.getY());
    }

    @Test
    void caseRectangleGetHeight22783() throws Exception {
        java.awt.Rectangle value = new java.awt.Rectangle(1,2,4,8);
        assertEquals(8.0d, value.getHeight());
    }

    @Test
    void caseRectangleGetBounds22784() throws Exception {
        java.awt.Rectangle value = new java.awt.Rectangle(1,2,4,8);
        assertEquals("java.awt.Rectangle[x=1,y=2,width=4,height=8]", value.getBounds().toString());
    }

    @Test
    void caseRectangleGetBounds2D22785() throws Exception {
        java.awt.Rectangle value = new java.awt.Rectangle(1,2,4,8);
        assertEquals("java.awt.Rectangle[x=1,y=2,width=4,height=8]", value.getBounds2D().toString());
    }

    @Test
    void caseRectangleSetBounds22786() throws Exception {
        java.awt.Rectangle value = new java.awt.Rectangle(1,2,4,8);
            value.setBounds(new java.awt.Rectangle(1,2,4,8));
        assertEquals("java.awt.Rectangle[x=1,y=2,width=4,height=8]", value.getBounds().toString());
    }

    @Test
    void caseRectangleInside22803() throws Exception {
        java.awt.Rectangle value = new java.awt.Rectangle(1,2,4,8);
        assertEquals(false, value.inside(1, 1));
    }

    @Test
    void caseRectangleOutcode22812() throws Exception {
        java.awt.Rectangle value = new java.awt.Rectangle(1,2,4,8);
        assertEquals(0, value.outcode(2.5d, 2.5d));
    }

    @Test
    void caseRectangleCreateIntersection22813() throws Exception {
        java.awt.Rectangle value = new java.awt.Rectangle(1,2,4,8);
        assertEquals("java.awt.Rectangle[x=1,y=2,width=3,height=4]", value.createIntersection(new java.awt.Rectangle(1,2,3,4)).toString());
    }

    @Test
    void caseRectangleCreateUnion22814() throws Exception {
        java.awt.Rectangle value = new java.awt.Rectangle(1,2,4,8);
        assertEquals("java.awt.Rectangle[x=1,y=2,width=4,height=8]", value.createUnion(new java.awt.Rectangle(1,2,3,4)).toString());
    }

    @Test
    void caseRenderingHintsKeySet22877() throws Exception {
        java.awt.RenderingHints value = new java.awt.RenderingHints(java.awt.RenderingHints.KEY_ANTIALIASING,java.awt.RenderingHints.VALUE_ANTIALIAS_ON);
        assertEquals(1, value.keySet().size());
    }

    @Test
    void caseBookGetNumberOfPages26832() throws Exception {
        java.awt.print.Book value = new java.awt.print.Book();
        assertEquals(0, value.getNumberOfPages());
    }

    @Test
    void caseBookGetPageFormat26833() throws Exception {
        java.awt.print.Book value = new java.awt.print.Book();
        assertThrows(java.lang.ArrayIndexOutOfBoundsException.class, () -> value.getPageFormat(1));
    }

    @Test
    void casePaperGetImageableX26867() throws Exception {
        java.awt.print.Paper value = new java.awt.print.Paper();
        assertEquals(72.0d, value.getImageableX());
    }

    @Test
    void casePaperGetImageableY26868() throws Exception {
        java.awt.print.Paper value = new java.awt.print.Paper();
        assertEquals(72.0d, value.getImageableY());
    }

    @Test
    void casePropertyEditorSupportGetValue27155() throws Exception {
        java.beans.PropertyEditorSupport value = new java.beans.PropertyEditorSupport();
        assertNull(value.getValue());
    }

    @Test
    void casePropertyEditorSupportIsPaintable27156() throws Exception {
        java.beans.PropertyEditorSupport value = new java.beans.PropertyEditorSupport();
        assertEquals(false, value.isPaintable());
    }

    @Test
    void casePropertyEditorSupportGetJavaInitializationString27158() throws Exception {
        java.beans.PropertyEditorSupport value = new java.beans.PropertyEditorSupport();
        assertEquals("???", value.getJavaInitializationString());
    }

    @Test
    void casePropertyEditorSupportGetAsText27159() throws Exception {
        java.beans.PropertyEditorSupport value = new java.beans.PropertyEditorSupport();
        assertNull(value.getAsText());
    }

    @Test
    void casePropertyEditorSupportSetAsText27160() throws Exception {
        java.beans.PropertyEditorSupport value = new java.beans.PropertyEditorSupport();
        assertThrows(java.lang.IllegalArgumentException.class, () -> { value.setAsText("one"); });
    }

    @Test
    void casePropertyEditorSupportGetTags27161() throws Exception {
        java.beans.PropertyEditorSupport value = new java.beans.PropertyEditorSupport();
        assertNull(value.getTags());
    }

    @Test
    void casePropertyEditorSupportGetCustomEditor27162() throws Exception {
        java.beans.PropertyEditorSupport value = new java.beans.PropertyEditorSupport();
        assertNull(value.getCustomEditor());
    }

    @Test
    void casePropertyEditorSupportSupportsCustomEditor27163() throws Exception {
        java.beans.PropertyEditorSupport value = new java.beans.PropertyEditorSupport();
        assertEquals(false, value.supportsCustomEditor());
    }

    @Test
    void caseVetoableChangeSupportGetVetoableChangeListeners27200() throws Exception {
        java.beans.VetoableChangeSupport value = new java.beans.VetoableChangeSupport("source");
        assertEquals("[[]]", java.util.Arrays.deepToString(new Object[]{value.getVetoableChangeListeners()}));
    }

    @Test
    void caseVetoableChangeSupportGetVetoableChangeListeners27203() throws Exception {
        java.beans.VetoableChangeSupport value = new java.beans.VetoableChangeSupport("source");
        assertEquals("[[]]", java.util.Arrays.deepToString(new Object[]{value.getVetoableChangeListeners("one")}));
    }

    @Test
    void caseVetoableChangeSupportHasListeners27208() throws Exception {
        java.beans.VetoableChangeSupport value = new java.beans.VetoableChangeSupport("source");
        assertEquals(false, value.hasListeners("one"));
    }

    @Test
    void caseBeanContextChildSupportIsDelegated27270() throws Exception {
        java.beans.beancontext.BeanContextChildSupport value = new java.beans.beancontext.BeanContextChildSupport();
        assertEquals(false, value.isDelegated());
    }

    @Test
    void caseBeanContextSupportIsEmpty27390() throws Exception {
        java.beans.beancontext.BeanContextSupport value = new java.beans.beancontext.BeanContextSupport();
        assertEquals(true, value.isEmpty());
    }

    @Test
    void caseBeanContextSupportContainsKey27392() throws Exception {
        java.beans.beancontext.BeanContextSupport value = new java.beans.beancontext.BeanContextSupport();
        assertEquals(false, value.containsKey("one"));
    }

    @Test
    void caseBeanContextSupportIterator27393() throws Exception {
        java.beans.beancontext.BeanContextSupport value = new java.beans.beancontext.BeanContextSupport();
        assertEquals(false, value.iterator().hasNext());
    }

    @Test
    void caseBeanContextSupportToArray27394() throws Exception {
        java.beans.beancontext.BeanContextSupport value = new java.beans.beancontext.BeanContextSupport();
        assertEquals("[[]]", java.util.Arrays.deepToString(new Object[]{value.toArray()}));
    }

    @Test
    void caseBeanContextSupportToArray27395() throws Exception {
        java.beans.beancontext.BeanContextSupport value = new java.beans.beancontext.BeanContextSupport();
        assertEquals("[[null, one, one]]", java.util.Arrays.deepToString(new Object[]{value.toArray(new java.lang.Object[]{"one", "one", "one"})}));
    }

    @Test
    void caseBeanContextSupportContainsAll27400() throws Exception {
        java.beans.beancontext.BeanContextSupport value = new java.beans.beancontext.BeanContextSupport();
        assertEquals(true, value.containsAll(java.util.List.of()));
    }

    @Test
    void caseBeanContextSupportAddAll27401() throws Exception {
        java.beans.beancontext.BeanContextSupport value = new java.beans.beancontext.BeanContextSupport();
        assertThrows(java.lang.UnsupportedOperationException.class, () -> value.addAll(java.util.List.of()));
    }

    @Test
    void caseBeanContextSupportRemoveAll27402() throws Exception {
        java.beans.beancontext.BeanContextSupport value = new java.beans.beancontext.BeanContextSupport();
        assertThrows(java.lang.UnsupportedOperationException.class, () -> value.removeAll(java.util.List.of()));
    }

    @Test
    void caseBeanContextSupportRetainAll27403() throws Exception {
        java.beans.beancontext.BeanContextSupport value = new java.beans.beancontext.BeanContextSupport();
        assertThrows(java.lang.UnsupportedOperationException.class, () -> value.retainAll(java.util.List.of()));
    }

    @Test
    void caseBeanContextSupportIsDesignTime27410() throws Exception {
        java.beans.beancontext.BeanContextSupport value = new java.beans.beancontext.BeanContextSupport();
        assertEquals(false, value.isDesignTime());
    }

    @Test
    void caseBeanContextSupportNeedsGui27413() throws Exception {
        java.beans.beancontext.BeanContextSupport value = new java.beans.beancontext.BeanContextSupport();
        assertEquals(false, value.needsGui());
    }

    @Test
    void caseBeanContextSupportAvoidingGui27416() throws Exception {
        java.beans.beancontext.BeanContextSupport value = new java.beans.beancontext.BeanContextSupport();
        assertEquals(false, value.avoidingGui());
    }

    @Test
    void caseBeanContextSupportIsSerializing27417() throws Exception {
        java.beans.beancontext.BeanContextSupport value = new java.beans.beancontext.BeanContextSupport();
        assertEquals(false, value.isSerializing());
    }

    @Test
    void caseSimpleDocGetDocFlavor29440() throws Exception {
        javax.print.SimpleDoc value = new javax.print.SimpleDoc("sample",javax.print.DocFlavor.STRING.TEXT_PLAIN,null);
        assertEquals("text/plain; charset=\"utf-16\"; class=\"java.lang.String\"", value.getDocFlavor().toString());
    }

    @Test
    void caseSimpleDocGetStreamForBytes29444() throws Exception {
        javax.print.SimpleDoc value = new javax.print.SimpleDoc("sample",javax.print.DocFlavor.STRING.TEXT_PLAIN,null);
        assertNull(value.getStreamForBytes());
    }

    @Test
    void caseAttributeSetAdd29468() throws Exception {
        javax.print.attribute.AttributeSet value = new javax.print.attribute.HashAttributeSet();
        assertEquals(true, value.add(new javax.print.attribute.standard.Copies(2)));
    }

    @Test
    void caseAttributeSetRemove29469() throws Exception {
        javax.print.attribute.AttributeSet value = new javax.print.attribute.HashAttributeSet();
        assertThrows(java.lang.ClassCastException.class, () -> value.remove(String.class));
    }

    @Test
    void caseHashAttributeSetGet29523() throws Exception {
        javax.print.attribute.HashAttributeSet value = new javax.print.attribute.HashAttributeSet();
        assertThrows(java.lang.ClassCastException.class, () -> value.get(String.class));
    }

    @Test
    void caseHashAttributeSetRemove29525() throws Exception {
        javax.print.attribute.HashAttributeSet value = new javax.print.attribute.HashAttributeSet();
        assertThrows(java.lang.ClassCastException.class, () -> value.remove(String.class));
    }

    @Test
    void caseHashAttributeSetRemove29526() throws Exception {
        javax.print.attribute.HashAttributeSet value = new javax.print.attribute.HashAttributeSet();
        assertEquals(false, value.remove(new javax.print.attribute.standard.Copies(2)));
    }

    @Test
    void caseHashAttributeSetContainsKey29527() throws Exception {
        javax.print.attribute.HashAttributeSet value = new javax.print.attribute.HashAttributeSet();
        assertThrows(java.lang.ClassCastException.class, () -> value.containsKey(String.class));
    }

    @Test
    void caseHashAttributeSetContainsValue29528() throws Exception {
        javax.print.attribute.HashAttributeSet value = new javax.print.attribute.HashAttributeSet();
        assertEquals(false, value.containsValue(new javax.print.attribute.standard.Copies(2)));
    }

    @Test
    void caseHashAttributeSetAddAll29529() throws Exception {
        javax.print.attribute.HashAttributeSet value = new javax.print.attribute.HashAttributeSet();
        assertEquals(false, value.addAll(new javax.print.attribute.HashAttributeSet()));
    }

    @Test
    void caseHashAttributeSetSize29530() throws Exception {
        javax.print.attribute.HashAttributeSet value = new javax.print.attribute.HashAttributeSet();
        assertEquals(0, value.size());
    }

    @Test
    void caseHashAttributeSetToArray29531() throws Exception {
        javax.print.attribute.HashAttributeSet value = new javax.print.attribute.HashAttributeSet();
        assertEquals("[[]]", java.util.Arrays.deepToString(new Object[]{value.toArray()}));
    }

    @Test
    void caseHashAttributeSetIsEmpty29533() throws Exception {
        javax.print.attribute.HashAttributeSet value = new javax.print.attribute.HashAttributeSet();
        assertEquals(true, value.isEmpty());
    }

    @Test
    void caseHashAttributeSetEquals29534() throws Exception {
        javax.print.attribute.HashAttributeSet value = new javax.print.attribute.HashAttributeSet();
        assertEquals(false, value.equals("one"));
    }

    @Test
    void caseJobStateReasonsGetCategory29879() throws Exception {
        javax.print.attribute.standard.JobStateReasons value = new javax.print.attribute.standard.JobStateReasons();
        assertEquals(javax.print.attribute.standard.JobStateReasons.class, value.getCategory());
    }

    @Test
    void caseMediaPrintableAreaGetX29900() throws Exception {
        javax.print.attribute.standard.MediaPrintableArea value = new javax.print.attribute.standard.MediaPrintableArea(0,0,100,200,1000);
        assertEquals(0.0f, value.getX(1));
    }

    @Test
    void caseMediaPrintableAreaGetY29901() throws Exception {
        javax.print.attribute.standard.MediaPrintableArea value = new javax.print.attribute.standard.MediaPrintableArea(0,0,100,200,1000);
        assertEquals(0.0f, value.getY(1));
    }

    @Test
    void caseMediaPrintableAreaGetWidth29902() throws Exception {
        javax.print.attribute.standard.MediaPrintableArea value = new javax.print.attribute.standard.MediaPrintableArea(0,0,100,200,1000);
        assertEquals(100000.0f, value.getWidth(1));
    }

    @Test
    void caseMediaPrintableAreaGetHeight29903() throws Exception {
        javax.print.attribute.standard.MediaPrintableArea value = new javax.print.attribute.standard.MediaPrintableArea(0,0,100,200,1000);
        assertEquals(200000.0f, value.getHeight(1));
    }

    @Test
    void caseMediaPrintableAreaEquals29904() throws Exception {
        javax.print.attribute.standard.MediaPrintableArea value = new javax.print.attribute.standard.MediaPrintableArea(0,0,100,200,1000);
        assertEquals(false, value.equals("one"));
    }

    @Test
    void caseMediaPrintableAreaGetCategory29905() throws Exception {
        javax.print.attribute.standard.MediaPrintableArea value = new javax.print.attribute.standard.MediaPrintableArea(0,0,100,200,1000);
        assertEquals(javax.print.attribute.standard.MediaPrintableArea.class, value.getCategory());
    }

    @Test
    void caseMediaPrintableAreaGetName29906() throws Exception {
        javax.print.attribute.standard.MediaPrintableArea value = new javax.print.attribute.standard.MediaPrintableArea(0,0,100,200,1000);
        assertEquals("media-printable-area", value.getName());
    }

    @Test
    void caseMediaSizeGetCategory29919() throws Exception {
        javax.print.attribute.standard.MediaSize value = javax.print.attribute.standard.MediaSize.ISO.A4;
        assertEquals(javax.print.attribute.standard.MediaSize.class, value.getCategory());
    }

    @Test
    void caseMediaSizeGetName29920() throws Exception {
        javax.print.attribute.standard.MediaSize value = javax.print.attribute.standard.MediaSize.ISO.A4;
        assertEquals("media-size", value.getName());
    }

    @Test
    void casePageRangesGetCategory30188() throws Exception {
        javax.print.attribute.standard.PageRanges value = new javax.print.attribute.standard.PageRanges(1,3);
        assertEquals(javax.print.attribute.standard.PageRanges.class, value.getCategory());
    }

    @Test
    void casePageRangesGetName30189() throws Exception {
        javax.print.attribute.standard.PageRanges value = new javax.print.attribute.standard.PageRanges(1,3);
        assertEquals("page-ranges", value.getName());
    }

    @Test
    void casePrinterStateReasonsGetCategory30326() throws Exception {
        javax.print.attribute.standard.PrinterStateReasons value = new javax.print.attribute.standard.PrinterStateReasons();
        assertEquals(javax.print.attribute.standard.PrinterStateReasons.class, value.getCategory());
    }
}
