// SPDX-License-Identifier: Apache-2.0

package others;

import jakarta.xml.bind.DatatypeConverterInterface;
import java.math.BigDecimal;
import java.math.BigInteger;
import java.util.Calendar;
import java.util.TimeZone;
import javax.xml.namespace.QName;
import javax.xml.stream.XMLInputFactory;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class XmlConversionTest {
    private final DatatypeConverterInterface xml = org.glassfish.jaxb.runtime.DatatypeConverterImpl.theInstance;

    @Test
    void integerLimitsAndWhitespace() {
        assertEquals((byte) -128, xml.parseByte("-128"));
        assertEquals("-128", xml.printByte(Byte.MIN_VALUE));
        assertEquals(Short.MAX_VALUE, xml.parseShort("32767"));
        assertEquals("-32768", xml.printShort(Short.MIN_VALUE));
        assertEquals(42, xml.parseInt(" +42 "));
        assertEquals("-2147483648", xml.printInt(Integer.MIN_VALUE));
        assertEquals(Long.MAX_VALUE, xml.parseLong("9223372036854775807"));
        assertEquals("9223372036854775807", xml.printLong(Long.MAX_VALUE));
        assertEquals(65535, xml.parseUnsignedShort("65535"));
        assertEquals("65535", xml.printUnsignedShort(65535));
        assertEquals(4294967295L, xml.parseUnsignedInt("4294967295"));
        assertEquals("4294967295", xml.printUnsignedInt(4294967295L));
        BigInteger wide = BigInteger.ONE.shiftLeft(64);
        assertEquals(wide, xml.parseInteger("18446744073709551616"));
        assertEquals("18446744073709551616", xml.printInteger(wide));
    }

    @Test
    void numericLexicalForms() {
        assertEquals(new BigDecimal("-1.250"), xml.parseDecimal("-1.250"));
        assertEquals("1200", xml.printDecimal(new BigDecimal("1.2E+3")));
        assertTrue(xml.parseBoolean("1"));
        assertFalse(xml.parseBoolean("false"));
        assertEquals("true", xml.printBoolean(true));
        assertEquals(Float.NEGATIVE_INFINITY, xml.parseFloat("-INF"));
        assertEquals("INF", xml.printFloat(Float.POSITIVE_INFINITY));
        assertTrue(Double.isNaN(xml.parseDouble("NaN")));
        assertEquals("-INF", xml.printDouble(Double.NEGATIVE_INFINITY));
    }

    @Test
    void binaryRepresentationsPreserveLeadingZeroAndPadding() {
        byte[] payload = {0, 1, (byte) 254, (byte) 255};
        assertEquals("0001FEFF", xml.printHexBinary(payload));
        assertArrayEquals(payload, xml.parseHexBinary("0001feff"));
        assertThrows(IllegalArgumentException.class, () -> xml.parseHexBinary("f"));
        assertEquals("AAH+/w==", xml.printBase64Binary(payload));
        assertArrayEquals(payload, xml.parseBase64Binary("AAH+ /w=="));
    }

    @Test
    void lexicalDateTimeKeepsOriginalOffset() {
        Calendar time = xml.parseDateTime("2024-02-29T23:04:05+05:30");
        assertEquals(19800000, time.getTimeZone().getRawOffset());
        assertEquals("2024-02-29T23:04:05+05:30", xml.printDateTime(time));
        assertEquals("2024-02-29+05:30", xml.printDate(time));
        assertEquals("23:04:05+05:30", xml.printTime(time));
        assertEquals(29, xml.parseDate("2024-02-29Z").get(Calendar.DAY_OF_MONTH));
        assertEquals(23, xml.parseTime("23:04:05Z").get(Calendar.HOUR_OF_DAY));
        time.setTimeZone(TimeZone.getTimeZone("UTC"));
        assertEquals("2024-02-29T17:34:05Z", xml.printDateTime(time));
    }

    @Test
    void qualifiedNamesUseTheCurrentElementNamespace() throws Exception {
        var reader = XMLInputFactory.newFactory().createXMLStreamReader(
                new java.io.StringReader("<e xmlns:t='urn:sample'/>"));
        try {
            reader.nextTag();
            var context = reader.getNamespaceContext();
            QName name = xml.parseQName("t:item", context);
            assertEquals(new QName("urn:sample", "item"), name);
            assertEquals("t:item", xml.printQName(name, context));
            assertEquals(" a ", xml.parseString(" a "));
            assertEquals(" b ", xml.printString(" b "));
            assertEquals(" c ", xml.parseAnySimpleType(" c "));
            assertEquals(" d ", xml.printAnySimpleType(" d "));
        } finally {
            reader.close();
        }
    }
}
