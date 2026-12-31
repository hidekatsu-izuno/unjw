// SPDX-License-Identifier: Apache-2.0
package others;

import java.awt.*;
import java.awt.color.*;
import java.awt.font.*;
import java.awt.geom.*;
import java.awt.image.BufferedImage;
import java.io.*;
import java.nio.file.Path;
import java.text.AttributedString;
import java.util.Locale;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import static org.junit.jupiter.api.Assertions.*;

class DesktopTextTest {
    private static final Font FONT = new Font("Dialog", Font.PLAIN, 18);
    private static final FontRenderContext CONTEXT = new FontRenderContext(null, false, true);

    private static AttributedString text(String input) {
        var string = new AttributedString(input);
        string.addAttribute(TextAttribute.FONT, FONT);
        return string;
    }

    @Test void incrementalMeasurementAgreesWithFreshLayoutAndKeepsPrefixWidth() {
        var source = text("red fox");
        var measurer = new TextMeasurer(source.getIterator(), CONTEXT);
        float prefix = measurer.getAdvanceBetween(0, 4);
        float original = measurer.getAdvanceBetween(0, 7);
        var expanded = text("red fox!");
        measurer.insertChar(expanded.getIterator(), 7);
        assertEquals(prefix, measurer.getAdvanceBetween(0, 4), 0.001);
        assertTrue(measurer.getAdvanceBetween(0, 8) > original);
        assertEquals(new TextLayout(expanded.getIterator(), CONTEXT).getAdvance(),
                measurer.getLayout(0, 8).getAdvance(), 0.001);
        measurer.deleteChar(source.getIterator(), 7);
        assertEquals(original, measurer.getAdvanceBetween(0, 7), 0.001);
        assertEquals("TextHitInfo[3T]", TextHitInfo.trailing(3).toString());
        assertEquals("TextHitInfo[4L]", TextHitInfo.trailing(3).getOtherHit().toString());
    }

    @Test void graphicOriginDeterminesBaselineMetricsAndPixelPlacement() {
        var source = new BufferedImage(7, 5, BufferedImage.TYPE_INT_ARGB);
        source.setRGB(0, 0, Color.BLUE.getRGB());
        var image = new ImageGraphicAttribute(source, GraphicAttribute.ROMAN_BASELINE, 2, 3);
        assertEquals(3, image.getAscent());
        assertEquals(2, image.getDescent());
        assertEquals(5, image.getAdvance());
        assertEquals(new Rectangle2D.Float(-2, -3, 7, 5), image.getBounds());
        var page = new BufferedImage(20, 20, BufferedImage.TYPE_INT_ARGB);
        Graphics2D graphics = page.createGraphics();
        try {
            GraphicAttribute graphic = image;
            graphic.draw(graphics, 10, 11);
            assertEquals(Color.BLUE.getRGB(), page.getRGB(8, 8));
            assertEquals(0, page.getRGB(10, 11));
        } finally {
            graphics.dispose();
        }
    }

    private static Object copy(Object value) throws Exception {
        var method = value.getClass().getDeclaredMethod("clone");
        method.setAccessible(true);
        Object result = method.invoke(value);
        InvocationEvidence.record(method);
        assertNotSame(value, result);
        return result;
    }

    private static Object resolve(Class<?> type, Object value) throws Exception {
        var method = type.getDeclaredMethod("readResolve");
        method.setAccessible(true);
        var result = method.invoke(value);
        InvocationEvidence.record(method);
        return result;
    }

    private static Object roundTrip(Object value) throws Exception {
        var bytes = new ByteArrayOutputStream();
        try (var output = new ObjectOutputStream(bytes)) { output.writeObject(value); }
        try (var input = new ObjectInputStream(new ByteArrayInputStream(bytes.toByteArray()))) {
            return input.readObject();
        }
    }

    public static void main(String[] args) throws Exception {
        var environment = GraphicsEnvironment.getLocalGraphicsEnvironment();
        environment.preferLocaleFonts();
        environment.preferProportionalFonts();
        assertTrue(environment.getAvailableFontFamilyNames(Locale.ROOT).length > 0);
        String key = "others.display.font";
        assertNull(Font.getFont(key));
        System.setProperty(key, "Dialog-BOLDITALIC-17");
        var chosen = Font.getFont(key);
        assertTrue(chosen.isBold() && chosen.isItalic());
        assertEquals(17, chosen.getSize());
        assertTrue(chosen.toString().contains("style=bolditalic,size=17"));

        var original = new TextMeasurer(text("one two").getIterator(), CONTEXT);
        float width = original.getAdvanceBetween(0, 7);
        var edited = (TextMeasurer) copy(original);
        edited.insertChar(text("one two!").getIterator(), 7);
        assertTrue(edited.getAdvanceBetween(0, 8) > width);
        assertEquals(width, original.getAdvanceBetween(0, 7));
        var layout = original.getLayout(0, 7);
        var duplicate = (TextLayout) copy(layout);
        assertEquals(layout.getBounds(), duplicate.getBounds());
        assertEquals(layout.getCharacterCount(), duplicate.getCharacterCount());
        assertArrayEquals(layout.getCaretInfo(TextHitInfo.leading(3)), duplicate.getCaretInfo(TextHitInfo.leading(3)));
        assertEquals(layout.toString(), duplicate.toString());
        var hook = TextLayout.class.getDeclaredMethod("handleJustify", float.class);
        hook.setAccessible(true);
        hook.invoke(duplicate, width + 20);
        InvocationEvidence.record(hook);
        assertEquals(width, duplicate.getAdvance(), 0.01);
        assertEquals(width + 20, duplicate.getJustifiedLayout(width + 20).getAdvance(), 0.01);
        assertEquals(width, layout.getAdvance(), 0.01);

        var constructor = TextAttribute.class.getDeclaredConstructor(String.class);
        constructor.setAccessible(true);
        var custom = constructor.newInstance("others.test.label");
        InvocationEvidence.record(constructor);
        assertSame(custom, resolve(TextAttribute.class, custom));
        assertSame(custom, roundTrip(custom));
        assertSame(TextAttribute.FAMILY, roundTrip(TextAttribute.FAMILY));
        var profile = ICC_Profile.getInstance(ColorSpace.CS_sRGB);
        // The deserialization replacement is set by readObject only.
        assertNull(resolve(ICC_Profile.class, profile));
        assertSame(profile, roundTrip(profile));
        System.out.println("probe complete");
    }

    @Test void fontPreferencesCloningAndSerializationUseIsolatedRegistries(@TempDir Path dir) throws Exception {
        DesktopProbe.run(DesktopTextTest.class, dir, true);
    }
}
