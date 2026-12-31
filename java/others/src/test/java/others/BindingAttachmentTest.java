// SPDX-License-Identifier: Apache-2.0
package others;

import jakarta.activation.DataHandler;
import jakarta.mail.util.ByteArrayDataSource;
import jakarta.xml.bind.*;
import jakarta.xml.bind.annotation.*;
import jakarta.xml.bind.attachment.*;
import java.io.*;
import java.util.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

public class BindingAttachmentTest {
    @XmlRootElement
    public static class Transfer {
        @XmlAttachmentRef public DataHandler receipt;
        @XmlMimeType("application/octet-stream") public DataHandler payload;
        @XmlInlineBinaryData public byte[] inline;
    }

    static class Outgoing extends AttachmentMarshaller {
        final Map<String, DataHandler> parts = new LinkedHashMap<>();
        Outgoing() { super(); }
        public boolean isXOPPackage() { return true; }
        public String addMtomAttachment(DataHandler data, String namespace, String name) {
            String id = "cid:mtom-" + name;
            parts.put(id, data);
            return id;
        }
        public String addMtomAttachment(byte[] data, int offset, int length, String type, String ns, String name) {
            return addMtomAttachment(new DataHandler(new ByteArrayDataSource(
                    Arrays.copyOfRange(data, offset, offset + length), type)), ns, name);
        }
        public String addSwaRefAttachment(DataHandler data) {
            String id = "cid:receipt";
            parts.put(id, data);
            return id;
        }
    }

    static class Incoming extends AttachmentUnmarshaller {
        final Map<String, DataHandler> parts;
        Incoming(Map<String, DataHandler> parts) { super(); this.parts = parts; }
        public boolean isXOPPackage() { return true; }
        public DataHandler getAttachmentAsDataHandler(String id) {
            var part = parts.get(id);
            if (part == null) throw new IllegalArgumentException(id);
            return part;
        }
        public byte[] getAttachmentAsByteArray(String id) {
            try (var input = getAttachmentAsDataHandler(id).getInputStream()) {
                return input.readAllBytes();
            } catch (IOException e) { throw new UncheckedIOException(e); }
        }
    }

    @Test void swaAndMtomResolveSeparateContentIdsAndInlineDataStaysInXml() throws Exception {
        var model = new BindingAnnotations();
        var context = model.context(Transfer.class);
        var type = model.used(XmlMimeType.class).value();
        var source = new Transfer();
        source.receipt = new DataHandler(new ByteArrayDataSource(new byte[]{10}, "text/plain"));
        source.payload = new DataHandler(new ByteArrayDataSource(new byte[]{42, 43}, type));
        source.inline = new byte[]{1, 2, 3};
        var outgoing = new Outgoing();
        var writer = context.createMarshaller();
        writer.setAttachmentMarshaller(outgoing);
        var data = new StringWriter();
        writer.marshal(source, data);
        String xml = data.toString();
        model.used(XmlAttachmentRef.class);
        assertTrue(xml.contains(">cid:receipt<"), xml);
        assertTrue(xml.contains("href=\"cid:mtom-payload\""), xml);
        model.used(XmlInlineBinaryData.class);
        assertTrue(xml.contains(">AQID<"), xml);
        assertEquals(Set.of("cid:receipt", "cid:mtom-payload"), outgoing.parts.keySet());
        var reader = context.createUnmarshaller();
        AttachmentUnmarshaller incoming = new Incoming(outgoing.parts);
        reader.setAttachmentUnmarshaller(incoming);
        Transfer copy = (Transfer) reader.unmarshal(new StringReader(xml));
        assertArrayEquals(source.inline, copy.inline);
        assertEquals(type, copy.payload.getContentType());
        try (var payload = copy.payload.getInputStream(); var receipt = copy.receipt.getInputStream()) {
            assertArrayEquals(new byte[]{42, 43}, payload.readAllBytes());
            assertArrayEquals(new byte[]{10}, receipt.readAllBytes());
        }
        assertThrows(IllegalArgumentException.class, () -> incoming.getAttachmentAsDataHandler("cid:missing"));
    }

    @Test void byteArraySliceAndHandlerAttachmentsCanBeReadIndependently() throws Exception {
        var outgoing = new Outgoing();
        AttachmentMarshaller writer = outgoing;
        String slice = writer.addMtomAttachment(new byte[]{9, 1, 2, 9}, 1, 2, "application/octet-stream", "", "slice");
        var data = new DataHandler(new ByteArrayDataSource(new byte[]{4}, "application/octet-stream"));
        String object = writer.addMtomAttachment(data, "", "object");
        String link = writer.addSwaRefAttachment(data);
        AttachmentUnmarshaller reader = new Incoming(outgoing.parts);
        assertArrayEquals(new byte[]{1, 2}, reader.getAttachmentAsByteArray(slice));
        assertNotEquals(link, object);
        assertSame(data, reader.getAttachmentAsDataHandler(object));
        assertSame(data, reader.getAttachmentAsDataHandler(link));
    }
}
