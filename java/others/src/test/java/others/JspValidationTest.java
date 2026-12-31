// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import java.util.*;
import javax.xml.parsers.DocumentBuilderFactory;
import jakarta.servlet.jsp.*;
import jakarta.servlet.jsp.tagext.*;
import org.junit.jupiter.api.Test;
import static java.nio.charset.StandardCharsets.UTF_8;
import static org.junit.jupiter.api.Assertions.*;

class JspValidationTest {
    static class Library extends TagLibraryInfo {
        Library(String prefix, String uri) { super(prefix, uri); }
        public TagLibraryInfo[] getTagLibraryInfos() { return new TagLibraryInfo[0]; }
    }

    static class LiteralOnly extends TagExtraInfo {
        LiteralOnly() { super(); }
        public boolean isValid(TagData data) {
            return super.isValid(data) && data.getAttribute("label") instanceof String;
        }
    }

    @Test void invalidRuntimeAttributeReportsTheTagIdAndCanBeCorrected() {
        TagExtraInfo rule = new LiteralOnly();
        var info = new TagInfo("badge", "example.Badge", TagInfo.BODY_CONTENT_EMPTY, "display",
                null, rule, new TagAttributeInfo[0]);
        var library = new Library("ui", "urn:ui");
        info.setTagLibrary(library);
        assertSame(info, rule.getTagInfo());
        assertEquals("urn:ui", rule.getTagInfo().getTagLibrary().getURI());
        var data = new TagData(new Object[][]{{"id", "tag-7"}, {"label", TagData.REQUEST_TIME_VALUE}});
        assertFalse(rule.isValid(data));
        var messages = info.validate(data);
        assertEquals(1, messages.length);
        assertEquals("tag-7", messages[0].getId());
        data.setAttribute("label", "ready");
        assertTrue(info.isValid(data));
        assertNull(info.validate(data));
    }

    static class Document extends PageData {
        final String xml;
        Document(String xml) { super(); this.xml = xml; }
        public InputStream getInputStream() { return new ByteArrayInputStream(xml.getBytes(UTF_8)); }
    }

    static class RequiredLabel extends TagLibraryValidator {
        RequiredLabel() { super(); }
        public ValidationMessage[] validate(String prefix, String uri, PageData page) {
            try (var source = page.getInputStream()) {
                var parser = DocumentBuilderFactory.newNSInstance().newDocumentBuilder();
                var elements = parser.parse(source).getElementsByTagNameNS(uri, "badge");
                var messages = new ArrayList<ValidationMessage>();
                for (int i = 0; i < elements.getLength(); i++) {
                    var attributes = elements.item(i).getAttributes();
                    if (attributes.getNamedItem((String) getInitParameters().get("required")) == null)
                        messages.add(new ValidationMessage(attributes.getNamedItem("id").getNodeValue(),
                                prefix + ":badge needs a label"));
                }
                return messages.toArray(ValidationMessage[]::new);
            } catch (Exception e) {
                throw new AssertionError(e);
            }
        }
    }

    @Test void validatorUsesNamespaceAndIgnoresUnrelatedTagsWithTheSameLocalName() {
        var page = new Document("""
                <root xmlns:x="urn:ui" xmlns:y="urn:other">
                    <x:badge id="ok" label="visible"/><x:badge id="missing"/><y:badge id="other"/>
                </root>""");
        TagLibraryValidator validator = new RequiredLabel();
        validator.setInitParameters(Map.of("required", "label"));
        try {
            var messages = validator.validate("ui", "urn:ui", page);
            assertEquals(1, messages.length);
            assertEquals("missing", messages[0].getId());
            assertEquals("ui:badge needs a label", messages[0].getMessage());
            assertEquals("other", validator.validate("foreign", "urn:other", page)[0].getId());
        } finally {
            validator.release();
        }
    }
}
