// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import java.nio.charset.StandardCharsets;
import java.sql.*;
import javax.xml.transform.dom.DOMResult;
import javax.xml.transform.dom.DOMSource;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class SqlXmlTest {
    private static final String XML = "<item>本&amp;A</item>";

    @Test
    void byteWriterAndCharacterReaderPreserveUnicode() throws Exception {
        try (var db = DriverManager.getConnection("jdbc:h2:mem:")) {
            SQLXML xml = db.createSQLXML();
            try (var out = xml.setBinaryStream()) {
                out.write(XML.getBytes(StandardCharsets.UTF_8));
            }
            try (var in = xml.getCharacterStream()) {
                var text = new StringWriter();
                in.transferTo(text);
                assertEquals(XML, text.toString());
            }
            xml.free();
            assertThrows(SQLException.class, xml::getString);
        }
    }

    @Test
    void characterWriterProducesUtf8Bytes() throws Exception {
        try (var db = DriverManager.getConnection("jdbc:h2:mem:")) {
            SQLXML xml = db.createSQLXML();
            try (var writer = xml.setCharacterStream()) {
                writer.write(XML);
            }
            try (var in = xml.getBinaryStream()) {
                assertArrayEquals(XML.getBytes(StandardCharsets.UTF_8), in.readAllBytes());
            }
            xml.free();
        }
    }

    @Test
    void domRoundTripDecodesEntities() throws Exception {
        try (var db = DriverManager.getConnection("jdbc:h2:mem:")) {
            SQLXML input = db.createSQLXML();
            input.setString(XML);
            var node = input.getSource(DOMSource.class).getNode();
            assertEquals("本&A", node.getFirstChild().getTextContent());
            SQLXML output = db.createSQLXML();
            output.setResult(DOMResult.class).setNode(node);
            assertTrue(output.getString().endsWith(XML));
            output.free();
            input.free();
        }
    }
}
