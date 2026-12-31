// SPDX-License-Identifier: Apache-2.0
package others;

import java.awt.image.BufferedImage;
import java.util.*;
import javax.imageio.*;
import javax.imageio.metadata.*;
import javax.imageio.plugins.bmp.BMPImageWriteParam;
import javax.imageio.plugins.jpeg.JPEGImageWriteParam;
import javax.imageio.plugins.tiff.*;
import static javax.imageio.plugins.tiff.TIFFTag.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

public class ImageMetadataBehaviorTest {
    public static class Labels extends ListResourceBundle {
        protected Object[][] getContents() {
            return new Object[][]{{"entry", "Palette entry"}, {"entry/index", "Color index"}};
        }
    }

    public static class Palette extends IIOMetadataFormatImpl {
        public static IIOMetadataFormat getInstance() { return new Palette(); }
        Palette() {
            super("palette", 1, 256);
            setResourceBaseName(Labels.class.getName());
            addElement("entry", "palette", CHILD_POLICY_SOME);
            addAttribute("entry", "index", DATATYPE_INTEGER, true, "0");
            addElement("color", "entry", CHILD_POLICY_EMPTY);
            addElement("alternate", "entry", CHILD_POLICY_SOME);
            addChildElement("color", "alternate");
            addObjectValue("color", byte.class, 3, 4);
            addObjectValue("entry", String.class, false, "untitled");
        }
        public boolean canNodeAppear(String name, ImageTypeSpecifier image) {
            return image.getColorModel() instanceof java.awt.image.IndexColorModel;
        }
    }

    @Test void paletteDescribesSharedNodesAndLocalizedAttributes() {
        IIOMetadataFormatImpl palette = new Palette();
        assertTrue(palette.canNodeAppear("entry",
                ImageTypeSpecifier.createFromBufferedImageType(BufferedImage.TYPE_BYTE_INDEXED)));
        assertFalse(palette.canNodeAppear("entry",
                ImageTypeSpecifier.createFromBufferedImageType(BufferedImage.TYPE_INT_RGB)));
        assertEquals("Palette entry", palette.getElementDescription("entry", Locale.ROOT));
        assertEquals("Color index", palette.getAttributeDescription("entry", "index", Locale.ROOT));
        assertArrayEquals(new String[]{"color"}, palette.getChildNames("alternate"));
        assertEquals(3, palette.getObjectArrayMinLength("color"));
        assertEquals(4, palette.getObjectArrayMaxLength("color"));
        assertEquals("untitled", palette.getObjectDefaultValue("entry"));
        assertThrows(IllegalArgumentException.class, () -> palette.getObjectArrayMaxLength("entry"));
    }

    @Test void metadataControllerEditsTheTreeAndCanBeDetached() throws Exception {
        var writer = ImageIO.getImageWritersByFormatName("png").next();
        try {
            var type = ImageTypeSpecifier.createFromBufferedImageType(BufferedImage.TYPE_INT_RGB);
            var metadata = writer.getDefaultImageMetadata(type, writer.getDefaultWriteParam());
            assertNull(metadata.getDefaultController());
            var format = metadata.getNativeMetadataFormatName();
            var bad = new IIOMetadataNode("other");
            var error = assertThrows(IIOInvalidTreeException.class, () -> metadata.mergeTree(format, bad));
            assertSame(bad, error.getOffendingNode());
            IIOMetadataController edit = target -> {
                var root = new IIOMetadataNode(format);
                var text = new IIOMetadataNode("tEXt");
                var entry = new IIOMetadataNode("tEXtEntry");
                entry.setAttribute("keyword", "Author");
                entry.setAttribute("value", "Tester");
                text.appendChild(entry);
                root.appendChild(text);
                try {
                    target.mergeTree(format, root);
                    return true;
                } catch (IIOInvalidTreeException invalid) {
                    throw new AssertionError(invalid);
                }
            };
            IIOMetadataController writable = target -> !target.isReadOnly() && edit.activate(target);
            metadata.setController(writable);
            assertSame(writable, metadata.getController());
            assertTrue(metadata.hasController());
            assertTrue(metadata.activateController());
            var tree = (IIOMetadataNode) metadata.getAsTree(format);
            var entry = (IIOMetadataNode) tree.getElementsByTagName("tEXtEntry").item(0);
            assertEquals("Tester", entry.getAttribute("value"));
            metadata.setController(null);
            assertThrows(IllegalStateException.class, metadata::activateController);
        } finally {
            writer.dispose();
        }
    }

    private TIFFField field(int type, Object data) {
        var tag = new TIFFTag("Sample", 60001, 1 << type, 2);
        return new TIFFField(tag, type, 2, data);
    }

    @Test void signedAndFloatingPointFieldsKeepPrecisionAndSign() {
        var shorts = (short[]) TIFFField.createArrayForType(TIFF_SSHORT, 2);
        shorts[0] = -120;
        var signed = field(TIFF_SSHORT, shorts);
        assertSame(shorts, signed.getData());
        assertArrayEquals(new short[]{-120, 0}, signed.getAsShorts());
        var floats = field(TIFF_FLOAT, new float[]{1.5f, -0.5f});
        assertArrayEquals(new float[]{1.5f, -0.5f}, floats.getAsFloats());
        var doubles = field(TIFF_DOUBLE, new double[]{Math.PI, -0.25});
        assertArrayEquals(new double[]{Math.PI, -0.25}, doubles.getAsDoubles());
        var ratios = field(TIFF_SRATIONAL, new int[][]{{-3, 2}, {5, 4}});
        assertArrayEquals(new int[]{-3, 2}, ratios.getAsSRational(0));
        assertArrayEquals(new int[]{5, 4}, ratios.getAsSRationals()[1]);
        assertEquals(-1.5, ratios.getAsDouble(0));
        assertThrows(ClassCastException.class, ratios::getAsFloats);
    }

    @Test void directoryCopyKeepsTagsAndClonedFieldValues() throws Exception {
        var data = field(TIFF_SSHORT, new short[]{1, 2});
        var tags = new TIFFTagSet(List.of(data.getTag()));
        var directory = new TIFFDirectory(new TIFFTagSet[]{tags}, null);
        directory.addTIFFField(data);
        var copy = directory.clone();
        assertNotSame(directory, copy);
        copy.removeTagSet(tags);
        assertEquals(1, directory.getTagSets().length);
        assertEquals(0, copy.getTagSets().length);
        data.getAsShorts()[0] = 42;
        assertArrayEquals(new short[]{1, 2}, copy.getTIFFField(60001).getAsShorts());
    }

    @Test void compressionResetAndBitmapOrientationAreIndependent() {
        var jpeg = new JPEGImageWriteParam(Locale.JAPAN);
        jpeg.setCompressionMode(ImageWriteParam.MODE_EXPLICIT);
        float original = jpeg.getCompressionQuality();
        jpeg.setCompressionQuality(0.25f);
        jpeg.unsetCompression();
        assertEquals(original, jpeg.getCompressionQuality());
        var bmp = new BMPImageWriteParam(Locale.JAPAN);
        assertEquals(Locale.JAPAN, bmp.getLocale());
        assertFalse(bmp.isTopDown());
        bmp.setTopDown(true);
        assertTrue(bmp.isTopDown());
    }

    private static class SparseMetadata extends IIOMetadata {
        private String note;
        SparseMetadata() { super(); }
        public boolean isReadOnly() { return false; }
        public void reset() { note = null; }
        public IIOMetadataNode getAsTree(String name) {
            if (!"javax_imageio_1.0".equals(name)) throw new IllegalArgumentException(name);
            return getStandardTree();
        }
        public void mergeTree(String name, org.w3c.dom.Node node) throws IIOInvalidTreeException {
            if (!"TextEntry".equals(node.getNodeName())) throw new IIOInvalidTreeException("TextEntry required", node);
            note = node.getAttributes().getNamedItem("value").getNodeValue();
        }
        protected IIOMetadataNode getStandardTextNode() {
            if (note == null) return super.getStandardTextNode();
            var text = new IIOMetadataNode("Text");
            var child = new IIOMetadataNode("TextEntry");
            child.setAttribute("value", note);
            text.appendChild(child);
            return text;
        }
        void checkMissingSections() {
            assertNull(getStandardChromaNode());
            assertNull(getStandardCompressionNode());
            assertNull(getStandardDataNode());
            assertNull(getStandardDimensionNode());
            assertNull(getStandardDocumentNode());
            assertNull(getStandardTileNode());
            assertNull(getStandardTransparencyNode());
        }
    }

    @Test void onlyPopulatedSectionsAppearInTheStandardTreeUntilReset() throws Exception {
        var metadata = new SparseMetadata();
        String name = "javax_imageio_1.0";
        metadata.checkMissingSections();
        assertFalse(metadata.getAsTree(name).hasChildNodes());
        var item = new IIOMetadataNode("TextEntry");
        item.setAttribute("value", "draft");
        metadata.mergeTree(name, item);
        var snapshot = metadata.getAsTree(name);
        assertEquals(name, snapshot.getNodeName());
        assertEquals(1, snapshot.getLength());
        assertEquals("Text", snapshot.item(0).getNodeName());
        var invalid = new IIOMetadataNode("other");
        var failure = assertThrows(IIOInvalidTreeException.class, () -> metadata.mergeTree(name, invalid));
        assertSame(invalid, failure.getOffendingNode());
        assertTrue(metadata.getAsTree(name).hasChildNodes());
        metadata.reset();
        assertFalse(metadata.getAsTree(name).hasChildNodes());
        assertEquals("draft", ((IIOMetadataNode) snapshot.item(0).getFirstChild()).getAttribute("value"));
    }

    @Test void controllerDelegatesCanCancelOrApplySubsampling() {
        var param = new ImageReadParam();
        IIOParamController apply = input -> {
            input.setSourceSubsampling(2, 3, 0, 1);
            return true;
        };
        param.setController(input -> input.getSourceRegion() != null && apply.activate(input));
        assertFalse(param.activateController());
        assertEquals(1, param.getSourceYSubsampling());
        param.setSourceRegion(new java.awt.Rectangle(10, 10));
        assertTrue(param.activateController());
        assertEquals(2, param.getSourceXSubsampling());
        assertEquals(3, param.getSourceYSubsampling());
        assertEquals(1, param.getSubsamplingYOffset());
    }

    public static class SecondaryFormat extends IIOMetadataFormatImpl {
        private SecondaryFormat() { super("indexed", CHILD_POLICY_EMPTY); }
        public static IIOMetadataFormat getInstance() { return new SecondaryFormat(); }
        public boolean canNodeAppear(String name, ImageTypeSpecifier type) { return true; }
    }

    @Test void providerResolvesMetadataClassesByDomainAndFormatName() {
        class Indexed extends javax.imageio.spi.ImageReaderWriterSpi {
            Indexed() {
                super();
                names = new String[]{"Indexed"};
                suffixes = new String[]{"idx"};
                MIMETypes = new String[]{"image/x-indexed"};
                pluginClassName = Indexed.class.getName();
                supportsStandardStreamMetadataFormat = false;
                nativeStreamMetadataFormatName = "palette";
                nativeStreamMetadataFormatClassName = Palette.class.getName();
                extraStreamMetadataFormatNames = new String[]{"indexed"};
                extraStreamMetadataFormatClassNames = new String[]{SecondaryFormat.class.getName()};
                supportsStandardImageMetadataFormat = true;
                nativeImageMetadataFormatName = "indexed";
                nativeImageMetadataFormatClassName = SecondaryFormat.class.getName();
                extraImageMetadataFormatNames = new String[]{"palette"};
                extraImageMetadataFormatClassNames = new String[]{Palette.class.getName()};
            }
            public String getDescription(Locale locale) { return "indexed"; }
        }
        var provider = new Indexed();
        assertEquals("Indexed", provider.getFormatNames()[0]);
        assertEquals("idx", provider.getFileSuffixes()[0]);
        assertEquals("image/x-indexed", provider.getMIMETypes()[0]);
        assertEquals(Indexed.class.getName(), provider.getPluginClassName());
        assertEquals("palette", provider.getStreamMetadataFormat("palette").getRootName());
        assertEquals("indexed", provider.getStreamMetadataFormat("indexed").getRootName());
        assertEquals("indexed", provider.getImageMetadataFormat("indexed").getRootName());
        assertEquals(256, provider.getImageMetadataFormat("palette").getElementMaxChildren("palette"));
        assertSame(IIOMetadataFormatImpl.getStandardFormatInstance(),
                provider.getImageMetadataFormat("javax_imageio_1.0"));
        assertThrows(IllegalArgumentException.class, () -> provider.getStreamMetadataFormat("javax_imageio_1.0"));
    }

    @Test void replacingAControllerDoesNotReplaceTheMetadataDefault() {
        class Editable extends SparseMetadata {
            Editable() {
                standardFormatSupported = true;
                nativeMetadataFormatName = "palette";
                nativeMetadataFormatClassName = Palette.class.getName();
                extraMetadataFormatNames = new String[]{"indexed"};
                extraMetadataFormatClassNames = new String[]{SecondaryFormat.class.getName()};
                defaultController = target -> { target.reset(); return true; };
                controller = defaultController;
            }
        }
        var metadata = new Editable();
        assertEquals("palette", metadata.getMetadataFormat("palette").getRootName());
        assertEquals("indexed", metadata.getMetadataFormat("indexed").getRootName());
        assertTrue(metadata.isStandardMetadataFormatSupported());
        assertTrue(metadata.activateController());
        metadata.setController(target -> false);
        assertFalse(metadata.activateController());
        metadata.setController(metadata.getDefaultController());
        assertTrue(metadata.activateController());
    }
}
