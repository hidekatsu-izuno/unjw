// SPDX-License-Identifier: Apache-2.0
package others;

import jakarta.json.*;
import jakarta.json.spi.JsonProvider;
import jakarta.json.stream.*;
import java.io.*;
import java.util.Map;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class JsonLocationTest {
    static class Documents extends JsonProvider {
        private final JsonProvider delegate = JsonProvider.provider();
        Documents() { super(); }
        public JsonParser createParser(Reader source) { return delegate.createParser(source); }
        public JsonParser createParser(InputStream source) { return delegate.createParser(source); }
        public JsonParserFactory createParserFactory(Map<String, ?> options) { return delegate.createParserFactory(options); }
        public JsonGenerator createGenerator(Writer out) { return delegate.createGenerator(out); }
        public JsonGenerator createGenerator(OutputStream out) { return delegate.createGenerator(out); }
        public JsonGeneratorFactory createGeneratorFactory(Map<String, ?> options) {
            return delegate.createGeneratorFactory(options);
        }
        public JsonReader createReader(Reader source) { return delegate.createReader(source); }
        public JsonReader createReader(InputStream source) { return delegate.createReader(source); }
        public JsonWriter createWriter(Writer out) { return delegate.createWriter(out); }
        public JsonWriter createWriter(OutputStream out) { return delegate.createWriter(out); }
        public JsonWriterFactory createWriterFactory(Map<String, ?> options) { return delegate.createWriterFactory(options); }
        public JsonReaderFactory createReaderFactory(Map<String, ?> options) { return delegate.createReaderFactory(options); }
        public JsonObjectBuilder createObjectBuilder() { return delegate.createObjectBuilder(); }
        public JsonArrayBuilder createArrayBuilder() { return delegate.createArrayBuilder(); }
        public JsonBuilderFactory createBuilderFactory(Map<String, ?> options) {
            return delegate.createBuilderFactory(options);
        }

        JsonObject readObject(String source) {
            try (var parser = createParser(new StringReader(source))) {
                if (parser.next() != JsonParser.Event.START_OBJECT)
                    throw new JsonParsingException("expected an object", parser.getLocation());
                return parser.getObject();
            }
        }
    }

    @Test void wrongRootReportsItsLineAndStreamOffsetEvenAfterTheParserCloses() {
        var documents = new Documents();
        var failure = assertThrows(JsonParsingException.class, () -> documents.readObject("\n  [1,2]"));
        assertEquals(2, failure.getLocation().getLineNumber());
        assertTrue(failure.getLocation().getStreamOffset() >= 3);
        assertTrue(failure.getMessage().contains("expected an object"));
        assertEquals(documents.createObjectBuilder().add("ok", true).build(), documents.readObject("{\"ok\":true}"));
    }
}
