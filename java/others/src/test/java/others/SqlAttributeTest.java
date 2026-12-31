// SPDX-License-Identifier: Apache-2.0

package others;

import java.util.*;
import java.sql.*;
import javax.sql.rowset.serial.*;

import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings({"unchecked", "rawtypes", "deprecation", "removal"})
class SqlAttributeTest {

    @Test
    void checkSQLInputreadBigDecimal49327() throws Exception {
        SQLInput value = new SQLInputImpl(new Object[]{java.math.BigDecimal.TEN}, Map.of());
        assertEquals("10", value.readBigDecimal().toString());
    }

    @Test
    void checkSQLInputreadDate49329() throws Exception {
        SQLInput value = new SQLInputImpl(new Object[]{java.sql.Date.valueOf("2024-02-29")}, Map.of());
        assertEquals("2024-02-29", value.readDate().toString());
    }

    @Test
    void checkSQLInputreadTime49330() throws Exception {
        SQLInput value = new SQLInputImpl(new Object[]{Time.valueOf("12:34:56")}, Map.of());
        assertEquals("12:34:56", value.readTime().toString());
    }

    @Test
    void checkSQLInputreadTimestamp49331() throws Exception {
        SQLInput value = new SQLInputImpl(new Object[]{Timestamp.valueOf("2024-02-29 12:34:56")}, Map.of());
        assertEquals("2024-02-29 12:34:56.0", value.readTimestamp().toString());
    }

    @Test
    void checkSQLInputreadCharacterStream49332() throws Exception {
        SQLInput value = new SQLInputImpl(new Object[]{new java.io.StringReader("ab")}, Map.of());
        assertEquals(97, value.readCharacterStream().read());
    }

    @Test
    void checkSQLInputreadAsciiStream49333() throws Exception {
        SQLInput value = new SQLInputImpl(new Object[]{new java.io.ByteArrayInputStream(new byte[]{65,66})}, Map.of());
        assertEquals(65, value.readAsciiStream().read());
    }

    @Test
    void checkSQLInputreadBinaryStream49334() throws Exception {
        SQLInput value = new SQLInputImpl(new Object[]{new java.io.ByteArrayInputStream(new byte[]{65,66})}, Map.of());
        assertEquals(65, value.readBinaryStream().read());
    }

    @Test
    void checkSQLInputreadObject49335() throws Exception {
        SQLInput value = new SQLInputImpl(new Object[]{null}, Map.of());
        assertNull(value.readObject());
    }

    @Test
    void checkSQLInputreadRef49336() throws Exception {
        SQLInput value = new SQLInputImpl(new Object[]{null}, Map.of());
        assertNull(value.readRef());
    }

    @Test
    void checkSQLInputreadBlob49337() throws Exception {
        SQLInput value = new SQLInputImpl(new Object[]{new SerialBlob(new byte[]{1,2})}, Map.of());
        assertEquals(2L, value.readBlob().length());
    }

    @Test
    void checkSQLInputreadClob49338() throws Exception {
        SQLInput value = new SQLInputImpl(new Object[]{new SerialClob("abc".toCharArray())}, Map.of());
        assertEquals(3L, value.readClob().length());
    }

    @Test
    void checkSQLInputreadArray49339() throws Exception {
        SQLInput value = new SQLInputImpl(new Object[]{null}, Map.of());
        assertNull(value.readArray());
    }

    @Test
    void checkSQLInputreadURL49341() throws Exception {
        SQLInput value = new SQLInputImpl(new Object[]{java.net.URI.create("https://example.org/path").toURL()}, Map.of());
        assertEquals("https://example.org/path", value.readURL().toExternalForm());
    }

    @Test
    void checkSQLInputreadNClob49342() throws Exception {
        SQLInput value = new SQLInputImpl(new Object[]{null}, Map.of());
        assertNull(value.readNClob());
    }

    @Test
    void checkSQLInputreadSQLXML49344() throws Exception {
        SQLInput value = new SQLInputImpl(new Object[]{null}, Map.of());
        assertNull(value.readSQLXML());
    }

    @Test
    void checkSQLInputreadRowId49345() throws Exception {
        SQLInput value = new SQLInputImpl(new Object[]{null}, Map.of());
        assertNull(value.readRowId());
    }

    @Test
    void checkSQLInputreadObject49346() throws Exception {
        SQLInput value = new SQLInputImpl(new Object[]{null}, Map.of());
        assertNull(value.readObject());
    }

    @Test
    void checkSQLOutputwriteBigDecimal49392() throws Exception {
        Vector<Object> attributes = new Vector<>();
        SQLOutput value = new SQLOutputImpl(attributes, Map.of());
            value.writeBigDecimal(java.math.BigDecimal.TEN);
        assertEquals("10", attributes.get(0).toString());
    }

    @Test
    void checkSQLOutputwriteDate49394() throws Exception {
        Vector<Object> attributes = new Vector<>();
        SQLOutput value = new SQLOutputImpl(attributes, Map.of());
            value.writeDate(java.sql.Date.valueOf("2024-02-29"));
        assertEquals("2024-02-29", attributes.get(0).toString());
    }

    @Test
    void checkSQLOutputwriteTime49395() throws Exception {
        Vector<Object> attributes = new Vector<>();
        SQLOutput value = new SQLOutputImpl(attributes, Map.of());
            value.writeTime(Time.valueOf("12:34:56"));
        assertEquals("12:34:56", attributes.get(0).toString());
    }

    @Test
    void checkSQLOutputwriteTimestamp49396() throws Exception {
        Vector<Object> attributes = new Vector<>();
        SQLOutput value = new SQLOutputImpl(attributes, Map.of());
            value.writeTimestamp(Timestamp.valueOf("2024-02-29 12:34:56"));
        assertEquals("2024-02-29 12:34:56.0", attributes.get(0).toString());
    }

    @Test
    void checkSQLOutputwriteAsciiStream49398() throws Exception {
        Vector<Object> attributes = new Vector<>();
        SQLOutput value = new SQLOutputImpl(attributes, Map.of());
            value.writeAsciiStream(new java.io.ByteArrayInputStream(new byte[]{65,66}));
        assertEquals("AB", attributes.get(0));
    }

    @Test
    void checkSQLOutputwriteBinaryStream49399() throws Exception {
        Vector<Object> attributes = new Vector<>();
        SQLOutput value = new SQLOutputImpl(attributes, Map.of());
            value.writeBinaryStream(new java.io.ByteArrayInputStream(new byte[]{65,66}));
        assertEquals("AB", attributes.get(0));
    }

    @Test
    void checkSQLOutputwriteObject49400() throws Exception {
        Vector<Object> attributes = new Vector<>();
        SQLOutput value = new SQLOutputImpl(attributes, Map.of());
            value.writeObject(null);
        assertNull(attributes.get(0));
    }

    @Test
    void checkSQLOutputwriteRef49401() throws Exception {
        Vector<Object> attributes = new Vector<>();
        SQLOutput value = new SQLOutputImpl(attributes, Map.of());
            value.writeRef(null);
        assertNull(attributes.get(0));
    }

    @Test
    void checkSQLOutputwriteBlob49402() throws Exception {
        Vector<Object> attributes = new Vector<>();
        SQLOutput value = new SQLOutputImpl(attributes, Map.of());
            value.writeBlob(new SerialBlob(new byte[]{1,2}));
        assertEquals(1, attributes.size());
    }

    @Test
    void checkSQLOutputwriteClob49403() throws Exception {
        Vector<Object> attributes = new Vector<>();
        SQLOutput value = new SQLOutputImpl(attributes, Map.of());
        assertThrows(javax.sql.rowset.serial.SerialException.class, () -> { value.writeClob(new SerialClob("abc".toCharArray())); });
    }

    @Test
    void checkSQLOutputwriteStruct49404() throws Exception {
        Vector<Object> attributes = new Vector<>();
        SQLOutput value = new SQLOutputImpl(attributes, Map.of());
        assertThrows(java.lang.NullPointerException.class, () -> { value.writeStruct(null); });
    }

    @Test
    void checkSQLOutputwriteArray49405() throws Exception {
        Vector<Object> attributes = new Vector<>();
        SQLOutput value = new SQLOutputImpl(attributes, Map.of());
            value.writeArray(null);
        assertNull(attributes.get(0));
    }

    @Test
    void checkSQLOutputwriteURL49406() throws Exception {
        Vector<Object> attributes = new Vector<>();
        SQLOutput value = new SQLOutputImpl(attributes, Map.of());
            value.writeURL(java.net.URI.create("https://example.org/path").toURL());
        assertEquals(1, attributes.size());
    }

    @Test
    void checkSQLOutputwriteNClob49408() throws Exception {
        Vector<Object> attributes = new Vector<>();
        SQLOutput value = new SQLOutputImpl(attributes, Map.of());
            value.writeNClob(null);
        assertNull(attributes.get(0));
    }

    @Test
    void checkSQLOutputwriteRowId49409() throws Exception {
        Vector<Object> attributes = new Vector<>();
        SQLOutput value = new SQLOutputImpl(attributes, Map.of());
            value.writeRowId(null);
        assertNull(attributes.get(0));
    }

    @Test
    void checkSQLOutputwriteSQLXML49410() throws Exception {
        Vector<Object> attributes = new Vector<>();
        SQLOutput value = new SQLOutputImpl(attributes, Map.of());
            value.writeSQLXML(null);
        assertNull(attributes.get(0));
    }

    @Test
    void checkSQLInputImplreadString50162() throws Exception {
        SQLInputImpl value = new SQLInputImpl(new Object[]{"sample"}, Map.of());
        assertEquals("sample", value.readString());
    }

    @Test
    void checkSQLInputImplreadBoolean50163() throws Exception {
        SQLInputImpl value = new SQLInputImpl(new Object[]{true}, Map.of());
        assertEquals(true, value.readBoolean());
    }

    @Test
    void checkSQLInputImplreadByte50164() throws Exception {
        SQLInputImpl value = new SQLInputImpl(new Object[]{(byte) 2}, Map.of());
        assertEquals((byte) 2, value.readByte());
    }

    @Test
    void checkSQLInputImplreadShort50165() throws Exception {
        SQLInputImpl value = new SQLInputImpl(new Object[]{(short) 2}, Map.of());
        assertEquals((short) 2, value.readShort());
    }

    @Test
    void checkSQLInputImplreadInt50166() throws Exception {
        SQLInputImpl value = new SQLInputImpl(new Object[]{7}, Map.of());
        assertEquals(7, value.readInt());
    }

    @Test
    void checkSQLInputImplreadLong50167() throws Exception {
        SQLInputImpl value = new SQLInputImpl(new Object[]{9L}, Map.of());
        assertEquals(9L, value.readLong());
    }

    @Test
    void checkSQLInputImplreadFloat50168() throws Exception {
        SQLInputImpl value = new SQLInputImpl(new Object[]{1.5f}, Map.of());
        assertEquals(1.5f, value.readFloat());
    }

    @Test
    void checkSQLInputImplreadDouble50169() throws Exception {
        SQLInputImpl value = new SQLInputImpl(new Object[]{-3.25}, Map.of());
        assertEquals(-3.25d, value.readDouble());
    }

    @Test
    void checkSQLInputImplreadBigDecimal50170() throws Exception {
        SQLInputImpl value = new SQLInputImpl(new Object[]{java.math.BigDecimal.TEN}, Map.of());
        assertEquals("10", value.readBigDecimal().toString());
    }

    @Test
    void checkSQLInputImplreadBytes50171() throws Exception {
        SQLInputImpl value = new SQLInputImpl(new Object[]{new byte[]{1,2}}, Map.of());
        assertEquals("[[1, 2]]", java.util.Arrays.deepToString(new Object[]{value.readBytes()}));
    }

    @Test
    void checkSQLInputImplreadDate50172() throws Exception {
        SQLInputImpl value = new SQLInputImpl(new Object[]{java.sql.Date.valueOf("2024-02-29")}, Map.of());
        assertEquals("2024-02-29", value.readDate().toString());
    }

    @Test
    void checkSQLInputImplreadTime50173() throws Exception {
        SQLInputImpl value = new SQLInputImpl(new Object[]{Time.valueOf("12:34:56")}, Map.of());
        assertEquals("12:34:56", value.readTime().toString());
    }

    @Test
    void checkSQLInputImplreadTimestamp50174() throws Exception {
        SQLInputImpl value = new SQLInputImpl(new Object[]{Timestamp.valueOf("2024-02-29 12:34:56")}, Map.of());
        assertEquals("2024-02-29 12:34:56.0", value.readTimestamp().toString());
    }

    @Test
    void checkSQLInputImplreadCharacterStream50175() throws Exception {
        SQLInputImpl value = new SQLInputImpl(new Object[]{new java.io.StringReader("ab")}, Map.of());
        assertEquals(97, value.readCharacterStream().read());
    }

    @Test
    void checkSQLInputImplreadAsciiStream50176() throws Exception {
        SQLInputImpl value = new SQLInputImpl(new Object[]{new java.io.ByteArrayInputStream(new byte[]{65,66})}, Map.of());
        assertEquals(65, value.readAsciiStream().read());
    }

    @Test
    void checkSQLInputImplreadBinaryStream50177() throws Exception {
        SQLInputImpl value = new SQLInputImpl(new Object[]{new java.io.ByteArrayInputStream(new byte[]{65,66})}, Map.of());
        assertEquals(65, value.readBinaryStream().read());
    }

    @Test
    void checkSQLInputImplreadRef50179() throws Exception {
        SQLInputImpl value = new SQLInputImpl(new Object[]{null}, Map.of());
        assertNull(value.readRef());
    }

    @Test
    void checkSQLInputImplreadBlob50180() throws Exception {
        SQLInputImpl value = new SQLInputImpl(new Object[]{new SerialBlob(new byte[]{1,2})}, Map.of());
        assertEquals(2L, value.readBlob().length());
    }

    @Test
    void checkSQLInputImplreadClob50181() throws Exception {
        SQLInputImpl value = new SQLInputImpl(new Object[]{new SerialClob("abc".toCharArray())}, Map.of());
        assertEquals(3L, value.readClob().length());
    }

    @Test
    void checkSQLInputImplreadArray50182() throws Exception {
        SQLInputImpl value = new SQLInputImpl(new Object[]{null}, Map.of());
        assertNull(value.readArray());
    }

    @Test
    void checkSQLInputImplwasNull50183() throws Exception {
        SQLInputImpl value = new SQLInputImpl(new Object[]{null}, Map.of());
        value.readString();
        assertEquals(true, value.wasNull());
    }

    @Test
    void checkSQLInputImplreadURL50184() throws Exception {
        SQLInputImpl value = new SQLInputImpl(new Object[]{java.net.URI.create("https://example.org/path").toURL()}, Map.of());
        assertEquals("https://example.org/path", value.readURL().toExternalForm());
    }

    @Test
    void checkSQLInputImplreadNClob50185() throws Exception {
        SQLInputImpl value = new SQLInputImpl(new Object[]{null}, Map.of());
        assertNull(value.readNClob());
    }

    @Test
    void checkSQLInputImplreadNString50186() throws Exception {
        SQLInputImpl value = new SQLInputImpl(new Object[]{"value"}, Map.of());
        assertEquals("value", value.readNString());
    }

    @Test
    void checkSQLInputImplreadSQLXML50187() throws Exception {
        SQLInputImpl value = new SQLInputImpl(new Object[]{null}, Map.of());
        assertNull(value.readSQLXML());
    }

    @Test
    void checkSQLInputImplreadRowId50188() throws Exception {
        SQLInputImpl value = new SQLInputImpl(new Object[]{null}, Map.of());
        assertNull(value.readRowId());
    }

    @Test
    void checkSQLOutputImplwriteString50191() throws Exception {
        Vector<Object> attributes = new Vector<>();
        SQLOutputImpl value = new SQLOutputImpl(attributes, Map.of());
            value.writeString("sample");
        assertEquals("sample", attributes.get(0));
    }

    @Test
    void checkSQLOutputImplwriteBoolean50192() throws Exception {
        Vector<Object> attributes = new Vector<>();
        SQLOutputImpl value = new SQLOutputImpl(attributes, Map.of());
            value.writeBoolean(true);
        assertEquals(true, attributes.get(0));
    }

    @Test
    void checkSQLOutputImplwriteByte50193() throws Exception {
        Vector<Object> attributes = new Vector<>();
        SQLOutputImpl value = new SQLOutputImpl(attributes, Map.of());
            value.writeByte((byte) 2);
        assertEquals((byte) 2, attributes.get(0));
    }

    @Test
    void checkSQLOutputImplwriteShort50194() throws Exception {
        Vector<Object> attributes = new Vector<>();
        SQLOutputImpl value = new SQLOutputImpl(attributes, Map.of());
            value.writeShort((short) 2);
        assertEquals((short) 2, attributes.get(0));
    }

    @Test
    void checkSQLOutputImplwriteInt50195() throws Exception {
        Vector<Object> attributes = new Vector<>();
        SQLOutputImpl value = new SQLOutputImpl(attributes, Map.of());
            value.writeInt(7);
        assertEquals(7, attributes.get(0));
    }

    @Test
    void checkSQLOutputImplwriteLong50196() throws Exception {
        Vector<Object> attributes = new Vector<>();
        SQLOutputImpl value = new SQLOutputImpl(attributes, Map.of());
            value.writeLong(9L);
        assertEquals(9L, attributes.get(0));
    }

    @Test
    void checkSQLOutputImplwriteFloat50197() throws Exception {
        Vector<Object> attributes = new Vector<>();
        SQLOutputImpl value = new SQLOutputImpl(attributes, Map.of());
            value.writeFloat(1.5f);
        assertEquals(1.5f, attributes.get(0));
    }

    @Test
    void checkSQLOutputImplwriteDouble50198() throws Exception {
        Vector<Object> attributes = new Vector<>();
        SQLOutputImpl value = new SQLOutputImpl(attributes, Map.of());
            value.writeDouble(-3.25);
        assertEquals(-3.25d, attributes.get(0));
    }

    @Test
    void checkSQLOutputImplwriteBigDecimal50199() throws Exception {
        Vector<Object> attributes = new Vector<>();
        SQLOutputImpl value = new SQLOutputImpl(attributes, Map.of());
            value.writeBigDecimal(java.math.BigDecimal.TEN);
        assertEquals("10", attributes.get(0).toString());
    }

    @Test
    void checkSQLOutputImplwriteBytes50200() throws Exception {
        Vector<Object> attributes = new Vector<>();
        SQLOutputImpl value = new SQLOutputImpl(attributes, Map.of());
            value.writeBytes(new byte[]{1,2});
        assertEquals("[[1, 2]]", java.util.Arrays.deepToString(new Object[]{attributes.get(0)}));
    }

    @Test
    void checkSQLOutputImplwriteDate50201() throws Exception {
        Vector<Object> attributes = new Vector<>();
        SQLOutputImpl value = new SQLOutputImpl(attributes, Map.of());
            value.writeDate(java.sql.Date.valueOf("2024-02-29"));
        assertEquals("2024-02-29", attributes.get(0).toString());
    }

    @Test
    void checkSQLOutputImplwriteTime50202() throws Exception {
        Vector<Object> attributes = new Vector<>();
        SQLOutputImpl value = new SQLOutputImpl(attributes, Map.of());
            value.writeTime(Time.valueOf("12:34:56"));
        assertEquals("12:34:56", attributes.get(0).toString());
    }

    @Test
    void checkSQLOutputImplwriteTimestamp50203() throws Exception {
        Vector<Object> attributes = new Vector<>();
        SQLOutputImpl value = new SQLOutputImpl(attributes, Map.of());
            value.writeTimestamp(Timestamp.valueOf("2024-02-29 12:34:56"));
        assertEquals("2024-02-29 12:34:56.0", attributes.get(0).toString());
    }

    @Test
    void checkSQLOutputImplwriteCharacterStream50204() throws Exception {
        Vector<Object> attributes = new Vector<>();
        SQLOutputImpl value = new SQLOutputImpl(attributes, Map.of());
            value.writeCharacterStream(new java.io.StringReader("ab"));
        assertEquals("ab", attributes.get(0));
    }

    @Test
    void checkSQLOutputImplwriteAsciiStream50205() throws Exception {
        Vector<Object> attributes = new Vector<>();
        SQLOutputImpl value = new SQLOutputImpl(attributes, Map.of());
            value.writeAsciiStream(new java.io.ByteArrayInputStream(new byte[]{65,66}));
        assertEquals("AB", attributes.get(0));
    }

    @Test
    void checkSQLOutputImplwriteBinaryStream50206() throws Exception {
        Vector<Object> attributes = new Vector<>();
        SQLOutputImpl value = new SQLOutputImpl(attributes, Map.of());
            value.writeBinaryStream(new java.io.ByteArrayInputStream(new byte[]{65,66}));
        assertEquals("AB", attributes.get(0));
    }

    @Test
    void checkSQLOutputImplwriteObject50207() throws Exception {
        Vector<Object> attributes = new Vector<>();
        SQLOutputImpl value = new SQLOutputImpl(attributes, Map.of());
            value.writeObject(null);
        assertNull(attributes.get(0));
    }

    @Test
    void checkSQLOutputImplwriteRef50208() throws Exception {
        Vector<Object> attributes = new Vector<>();
        SQLOutputImpl value = new SQLOutputImpl(attributes, Map.of());
            value.writeRef(null);
        assertNull(attributes.get(0));
    }

    @Test
    void checkSQLOutputImplwriteBlob50209() throws Exception {
        Vector<Object> attributes = new Vector<>();
        SQLOutputImpl value = new SQLOutputImpl(attributes, Map.of());
            value.writeBlob(new SerialBlob(new byte[]{1,2}));
        assertEquals(1, attributes.size());
    }

    @Test
    void checkSQLOutputImplwriteClob50210() throws Exception {
        Vector<Object> attributes = new Vector<>();
        SQLOutputImpl value = new SQLOutputImpl(attributes, Map.of());
        assertThrows(javax.sql.rowset.serial.SerialException.class, () -> { value.writeClob(new SerialClob("abc".toCharArray())); });
    }

    @Test
    void checkSQLOutputImplwriteStruct50211() throws Exception {
        Vector<Object> attributes = new Vector<>();
        SQLOutputImpl value = new SQLOutputImpl(attributes, Map.of());
        assertThrows(java.lang.NullPointerException.class, () -> { value.writeStruct(null); });
    }

    @Test
    void checkSQLOutputImplwriteArray50212() throws Exception {
        Vector<Object> attributes = new Vector<>();
        SQLOutputImpl value = new SQLOutputImpl(attributes, Map.of());
            value.writeArray(null);
        assertNull(attributes.get(0));
    }

    @Test
    void checkSQLOutputImplwriteURL50213() throws Exception {
        Vector<Object> attributes = new Vector<>();
        SQLOutputImpl value = new SQLOutputImpl(attributes, Map.of());
            value.writeURL(java.net.URI.create("https://example.org/path").toURL());
        assertEquals(1, attributes.size());
    }

    @Test
    void checkSQLOutputImplwriteNString50214() throws Exception {
        Vector<Object> attributes = new Vector<>();
        SQLOutputImpl value = new SQLOutputImpl(attributes, Map.of());
            value.writeNString("value");
        assertEquals("value", attributes.get(0));
    }

    @Test
    void checkSQLOutputImplwriteNClob50215() throws Exception {
        Vector<Object> attributes = new Vector<>();
        SQLOutputImpl value = new SQLOutputImpl(attributes, Map.of());
            value.writeNClob(null);
        assertNull(attributes.get(0));
    }

    @Test
    void checkSQLOutputImplwriteRowId50216() throws Exception {
        Vector<Object> attributes = new Vector<>();
        SQLOutputImpl value = new SQLOutputImpl(attributes, Map.of());
            value.writeRowId(null);
        assertNull(attributes.get(0));
    }

    @Test
    void checkSQLOutputImplwriteSQLXML50217() throws Exception {
        Vector<Object> attributes = new Vector<>();
        SQLOutputImpl value = new SQLOutputImpl(attributes, Map.of());
            value.writeSQLXML(null);
        assertNull(attributes.get(0));
    }
}
