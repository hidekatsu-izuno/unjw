// SPDX-License-Identifier: Apache-2.0
package others;

import java.awt.*;
import java.awt.geom.*;
import java.awt.image.*;
import java.awt.image.renderable.*;
import java.util.List;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class RenderablePipelineTest {
    private static final int RED = 0xffff0000;
    private static final int BLUE = 0xff0000ff;

    // A leaf renders a pair of pixels. A parent receives its already-rendered
    // source from RenderableImageOp and returns it without any further scaling.
    private static class Strip implements ContextualRenderedImageFactory {
        int mapped;
        public Rectangle2D getBounds2D(ParameterBlock params) { return new Rectangle(0, 0, 2, 1); }
        public boolean isDynamic() { return false; }
        public String[] getPropertyNames() { return new String[]{"label"}; }
        public Object getProperty(ParameterBlock params, String name) {
            return "label".equals(name) ? params.getObjectParameter(0) : Image.UndefinedProperty;
        }
        public RenderContext mapRenderContext(int index, RenderContext context,
                                              ParameterBlock params, RenderableImage owner) {
            assertSame(owner.getSources().get(index), params.getRenderableSource(index));
            mapped++;
            return (RenderContext) context.clone();
        }
        public RenderedImage create(RenderContext context, ParameterBlock params) {
            if (params.getNumSources() > 0) return params.getRenderedSource(0);
            var transform = context.getTransform();
            int w = (int) Math.round(2 * transform.getScaleX());
            int h = (int) Math.round(transform.getScaleY());
            var image = new BufferedImage(w, h, BufferedImage.TYPE_INT_ARGB);
            for (int y = 0; y < h; y++)
                for (int x = 0; x < w; x++)
                    image.setRGB(x, y, x < w / 2 ? RED : BLUE);
            return image;
        }
        public RenderedImage create(ParameterBlock params, RenderingHints hints) {
            return create(new RenderContext(new AffineTransform(), hints), params);
        }
    }

    @Test void renderingUsesOriginalParametersUntilExplicitReplacement() {
        ContextualRenderedImageFactory factory = new Strip();
        var params = new ParameterBlock().add("before");
        RenderableImageOp operation = new RenderableImageOp(factory, params);
        RenderableImage image = operation;
        params.set("after", 0);
        assertEquals("before", image.getProperty("label"));
        assertEquals("after", factory.getProperty(params, "label"));
        assertSame(Image.UndefinedProperty, image.getProperty("missing"));
        assertArrayEquals(factory.getPropertyNames(), image.getPropertyNames());
        assertFalse(factory.isDynamic());
        assertFalse(image.isDynamic());
        var bounds = factory.getBounds2D(params);
        assertEquals(bounds.getWidth(), image.getWidth());
        assertEquals(bounds.getHeight(), image.getHeight());
        assertEquals(bounds.getMinX(), image.getMinX());
        assertEquals(bounds.getMinY(), image.getMinY());
        assertEquals("before", operation.setParameterBlock(params).getObjectParameter(0));
        assertEquals("after", image.getProperty("label"));
    }

    @Test void nestedOperationMapsTheContextOncePerSourceAndPreservesTheScale() {
        var factory = new Strip();
        var leaf = new RenderableImageOp(factory, new ParameterBlock().add("leaf"));
        var params = new ParameterBlock().addSource(leaf).add("parent");
        RenderableImage parent = new RenderableImageOp(factory, params);
        assertEquals(List.of(leaf), parent.getSources());
        var scale = new RenderContext(AffineTransform.getScaleInstance(3, 2));
        var rendered = (BufferedImage) parent.createRendering(scale);
        assertEquals(1, factory.mapped);
        assertEquals(6, rendered.getWidth());
        assertEquals(2, rendered.getHeight());
        assertEquals(RED, rendered.getRGB(2, 1));
        assertEquals(BLUE, rendered.getRGB(3, 1));
        assertEquals(2, parent.createDefaultRendering().getWidth());
        assertEquals(2, factory.mapped);
        var scaled = parent.createScaledRendering(8, 4, null);
        assertEquals(8, scaled.getWidth());
        assertEquals(4, scaled.getHeight());
        assertSame(leaf, params.getSource(0));
    }

    @Test void factoryAndOperationAgreeForIdentityAndScaledTransforms() {
        ContextualRenderedImageFactory factory = new Strip();
        var params = new ParameterBlock().add("leaf");
        var leaf = new RenderableImageOp(factory, params);
        var direct = ((RenderedImageFactory) factory).create(params, null);
        var defaultImage = leaf.createDefaultRendering();
        assertEquals(direct.getData().getSample(0, 0, 0), defaultImage.getData().getSample(0, 0, 0));
        var parent = new ParameterBlock().addSource(leaf);
        var scale = new RenderContext(AffineTransform.getScaleInstance(2, 2));
        var mapped = factory.mapRenderContext(0, scale, parent, new RenderableImageOp(factory, parent));
        assertNotSame(scale, mapped);
        var expected = factory.create(mapped, params);
        var rendered = leaf.createRendering(scale);
        assertEquals(expected.getWidth(), rendered.getWidth());
        assertEquals(expected.getHeight(), rendered.getHeight());
        assertArrayEquals((int[]) expected.getData().getDataElements(0, 0, 4, 2, null),
                (int[]) rendered.getData().getDataElements(0, 0, 4, 2, null));
    }

    @Test void producerDeliversPixelsInOrderToAnAsynchronousConsumer() throws Exception {
        var leaf = new RenderableImageOp(new Strip(), new ParameterBlock().add("leaf"));
        var producer = new RenderableImageProducer(leaf, new RenderContext(new AffineTransform()));
        int[] pixels = new int[2];
        var complete = new CountDownLatch(1);
        var grabber = new PixelGrabber(producer, 0, 0, 2, 1, pixels, 0, 2) {
            @Override public void imageComplete(int status) {
                super.imageComplete(status);
                complete.countDown();
            }
        };
        producer.startProduction(grabber);
        assertTrue(complete.await(3, TimeUnit.SECONDS));
        assertTrue((grabber.getStatus() & ImageObserver.ALLBITS) != 0);
        assertArrayEquals(new int[]{RED, BLUE}, pixels);
        producer.removeConsumer(grabber);
        producer.requestTopDownLeftRightResend(grabber);
        assertFalse(producer.isConsumer(grabber));
    }
}
