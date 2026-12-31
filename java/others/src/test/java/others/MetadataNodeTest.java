// SPDX-License-Identifier: Apache-2.0

package others;

import java.awt.image.BufferedImage;
import java.util.List;
import javax.imageio.IIOImage;
import javax.imageio.metadata.IIOMetadataNode;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.function.Executable;
import org.w3c.dom.DOMException;
import static org.junit.jupiter.api.Assertions.*;

class MetadataNodeTest {
    @Test
    void imageDataSwitchesBetweenRasterAndRenderedImage() {
        BufferedImage source = new BufferedImage(4, 3, BufferedImage.TYPE_INT_RGB);
        BufferedImage preview = new BufferedImage(2, 1, BufferedImage.TYPE_INT_RGB);
        class Frame extends IIOImage {
            Frame() { super(source, List.of(preview), null); }

            void verifyStorage() {
                assertSame(source, image);
                assertSame(preview, thumbnails.getFirst());
                assertNull(metadata);
                assertNull(raster);
                setRaster(source.getRaster());
                assertNull(image);
                assertSame(source.getRaster(), raster);
                setRenderedImage(preview);
                assertSame(preview, image);
                assertNull(raster);
            }
        }
        new Frame().verifyStorage();
    }

    @Test
    void namespaceOperationsUseTheLocalAttributeName() {
        var root = new IIOMetadataNode("root");
        var child = new IIOMetadataNode();
        root.appendChild(child);
        root.normalize();
        assertSame(child, root.getFirstChild());
        root.setPrefix("prefix");
        assertNull(root.getPrefix());
        root.setAttribute("version", "v1");
        var version = root.removeAttributeNode(root.getAttributeNode("version"));
        assertNull(root.setAttributeNodeNS(version));
        assertEquals("v1", root.getAttribute("version"));
        root.removeAttributeNS("urn:sample", "version");
        assertFalse(root.hasAttribute("version"));
    }

    private static void unsupported(Executable operation) {
        DOMException failure = assertThrows(DOMException.class, operation);
        assertEquals(DOMException.NOT_SUPPORTED_ERR, failure.code);
    }

    @Test
    void unsupportedDomOperationsReportTheDocumentedErrorCode() {
        var node = new IIOMetadataNode("item");
        node.setAttribute("id", "1");
        var id = node.getAttributeNode("id");
        unsupported(() -> node.setIdAttribute("id", true));
        unsupported(() -> node.setIdAttributeNS(null, "id", true));
        unsupported(() -> node.setIdAttributeNode(id, true));
        unsupported(node::getSchemaTypeInfo);
        unsupported(() -> node.setUserData("key", "value", null));
        unsupported(() -> node.getUserData("key"));
        unsupported(() -> node.getFeature("Core", "3.0"));
        unsupported(() -> node.isSameNode(node));
        unsupported(() -> node.isEqualNode(node));
        unsupported(() -> node.lookupNamespaceURI("p"));
        unsupported(() -> node.isDefaultNamespace("urn:example"));
        unsupported(() -> node.lookupPrefix("urn:example"));
        unsupported(() -> node.setTextContent("value"));
        unsupported(() -> node.compareDocumentPosition(node));
        unsupported(node::getBaseURI);
        assertEquals("1", node.getAttribute("id"));
    }
}
