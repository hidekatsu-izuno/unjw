// SPDX-License-Identifier: Apache-2.0

package others;

import jakarta.json.*;
import jakarta.json.spi.JsonProvider;
import jakarta.json.stream.JsonParser;
import java.io.*;
import java.math.BigDecimal;
import java.util.Map;
import javax.xml.datatype.*;
import org.junit.jupiter.api.Test;
import static java.math.BigInteger.*;
import static java.nio.charset.StandardCharsets.UTF_8;
import static org.junit.jupiter.api.Assertions.*;

class ProviderConversionTest {
    private final JsonProvider provider = JsonProvider.provider();

    @Test
    void generatedJsonRetainsNonAsciiValuesThroughBothFactories() {
        ByteArrayOutputStream output = new ByteArrayOutputStream();
        try (var generator = provider.createGenerator(output)) {
            generator.writeStartObject().write("city", "東京").writeEnd();
        }
        byte[] data = output.toByteArray();
        try (var parser = provider.createParser(new ByteArrayInputStream(data))) {
            assertEquals(JsonParser.Event.START_OBJECT, parser.next());
            assertEquals(JsonParser.Event.KEY_NAME, parser.next());
            assertEquals("city", parser.getString());
            assertEquals(JsonParser.Event.VALUE_STRING, parser.next());
            assertEquals("東京", parser.getString());
            assertEquals(JsonParser.Event.END_OBJECT, parser.next());
            assertFalse(parser.hasNext());
        }
        var parsers = provider.createParserFactory(Map.of());
        try (var parser = parsers.createParser(new ByteArrayInputStream(data))) {
            assertEquals(JsonParser.Event.START_OBJECT, parser.next());
            assertEquals("東京", parser.getObject().getString("city"));
        }
        var generators = provider.createGeneratorFactory(Map.of());
        output.reset();
        try (var generator = generators.createGenerator(output)) {
            generator.writeStartArray().write(42).writeEnd();
        }
        assertEquals("[42]", output.toString(UTF_8));
    }

    @Test
    void patchOperationsAreOrderedAndLeaveTheInputIntact() {
        JsonObject source = provider.createObjectBuilder().add("a", 1).build();
        var initial = provider.createPatchBuilder().replace("/a", 2).build().toJsonArray();
        JsonPatch first = provider.createPatch(initial);
        JsonPatch second = provider.createPatchBuilder(initial).copy("/b", "/a").remove("/a").build();
        assertEquals(1, source.getInt("a"));
        assertEquals(2, first.apply(source).getInt("a"));
        JsonObject result = second.apply(source);
        assertFalse(result.containsKey("a"));
        assertEquals(2, result.getInt("b"));
        assertEquals(1, initial.size());
        var bytes = new ByteArrayOutputStream();
        try (var writer = provider.createWriter(bytes)) { writer.writeObject(result); }
        try (var reader = provider.createReader(new ByteArrayInputStream(bytes.toByteArray()))) {
            assertEquals(result, reader.readObject());
        }
        bytes.reset();
        try (var writer = provider.createWriterFactory(Map.of()).createWriter(bytes)) {
            writer.writeArray(initial);
        }
        try (var reader = provider.createReaderFactory(Map.of()).createReader(new ByteArrayInputStream(bytes.toByteArray()))) {
            assertEquals(initial, reader.readArray());
        }
    }

    @Test
    void durationFieldsPreserveFractionalSecondsAndSign() {
        var factory = DatatypeFactory.newDefaultInstance();
        var duration = factory.newDuration(false, ONE, TWO, ONE, TWO, ONE, new BigDecimal("2.75"));
        assertEquals(-1, duration.getSign());
        assertEquals(ONE, duration.getField(DatatypeConstants.YEARS));
        assertEquals(TWO, duration.getField(DatatypeConstants.HOURS));
        assertEquals(ONE, duration.getField(DatatypeConstants.MINUTES));
        assertEquals(new BigDecimal("2.75"), duration.getField(DatatypeConstants.SECONDS));
        assertEquals("YEARS", DatatypeConstants.YEARS.toString());
        assertEquals("P1Y2M1DT2H1M2S", factory.newDuration(true, 1, 2, 1, 2, 1, 2).toString());
        assertEquals("-P1DT2H1M2S", factory.newDurationDayTime(false, ONE, TWO, ONE, TWO).toString());
        assertEquals("P1Y2M", factory.newDurationYearMonth(true, ONE, TWO).toString());
        assertEquals(0, factory.newDurationYearMonth(0L).getSign());
    }

    @Test
    void calendarTimeUpdatesPreserveDateAndZone() {
        var factory = DatatypeFactory.newDefaultInstance();
        var date = factory.newXMLGregorianCalendar();
        date.setYear(2024);
        date.setMonth(2);
        date.setDay(29);
        date.setTimezone(0);
        date.setTime(3, 4, 5);
        assertEquals("2024-02-29T03:04:05Z", date.toString());
        date.setTime(4, 5, 6, 123);
        assertEquals("2024-02-29T04:05:06.123Z", date.toString());
        assertEquals("03:04:05+09:00", factory.newXMLGregorianCalendarTime(3, 4, 5, 540).toString());
    }
}
