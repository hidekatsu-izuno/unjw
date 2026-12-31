// SPDX-License-Identifier: Apache-2.0

package others;

import java.util.*;
import javax.sql.*;
import javax.sql.rowset.*;
import java.sql.*;

import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings({"unchecked", "rawtypes", "deprecation", "removal"})
class RowSetParameterTest {

    @Test
    void getUrl49690() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertNull(value.getUrl());
        }
    }

    @Test
    void getDataSourceName49692() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertNull(value.getDataSourceName());
        }
    }

    @Test
    void setUsername49695() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            value.setUsername("sample");
            assertEquals("sample", value.getUsername());
        }
    }

    @Test
    void getTransactionIsolation49698() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertEquals(2, value.getTransactionIsolation());
        }
    }

    @Test
    void setTransactionIsolation49699() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            value.setTransactionIsolation(Connection.TRANSACTION_SERIALIZABLE);
            assertEquals(8, value.getTransactionIsolation());
        }
    }

    @Test
    void getCommand49702() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertNull(value.getCommand());
        }
    }

    @Test
    void isReadOnly49704() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertEquals(true, value.isReadOnly());
        }
    }

    @Test
    void setReadOnly49705() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            value.setReadOnly(true);
            assertEquals(true, value.isReadOnly());
        }
    }

    @Test
    void getMaxFieldSize49706() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertEquals(0, value.getMaxFieldSize());
        }
    }

    @Test
    void getMaxRows49708() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertEquals(0, value.getMaxRows());
        }
    }

    @Test
    void getEscapeProcessing49710() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertEquals(true, value.getEscapeProcessing());
        }
    }

    @Test
    void setType49714() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            value.setType(ResultSet.TYPE_SCROLL_INSENSITIVE);
            assertEquals(1004, value.getType());
        }
    }

    @Test
    void setConcurrency49715() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            value.setConcurrency(ResultSet.CONCUR_READ_ONLY);
            assertEquals(1007, value.getConcurrency());
        }
    }

    @Test
    void setNull49717() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setNull("sample", Types.VARCHAR); });
        }
    }

    @Test
    void setNull49718() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            value.setNull(1, Types.VARCHAR, "sample");
            assertEquals("[[null, 12, sample]]", java.util.Arrays.deepToString(new Object[]{((BaseRowSet) rows).getParams()[0]}));
        }
    }

    @Test
    void setNull49719() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setNull("sample", Types.VARCHAR, "sample"); });
        }
    }

    @Test
    void setBoolean49720() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            value.setBoolean(1, true);
            assertEquals(true, ((BaseRowSet) rows).getParams()[0]);
        }
    }

    @Test
    void setBoolean49721() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setBoolean("sample", true); });
        }
    }

    @Test
    void setByte49722() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            value.setByte(1, (byte) 2);
            assertEquals((byte) 2, ((BaseRowSet) rows).getParams()[0]);
        }
    }

    @Test
    void setByte49723() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setByte("sample", (byte) 2); });
        }
    }

    @Test
    void setShort49724() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            value.setShort(1, (short) 2);
            assertEquals((short) 2, ((BaseRowSet) rows).getParams()[0]);
        }
    }

    @Test
    void setShort49725() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setShort("sample", (short) 2); });
        }
    }

    @Test
    void setInt49727() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setInt("sample", 23); });
        }
    }

    @Test
    void setLong49728() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            value.setLong(1, 2L);
            assertEquals(2L, ((BaseRowSet) rows).getParams()[0]);
        }
    }

    @Test
    void setLong49729() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setLong("sample", 2L); });
        }
    }

    @Test
    void setFloat49730() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            value.setFloat(1, 2.5f);
            assertEquals(2.5f, ((BaseRowSet) rows).getParams()[0]);
        }
    }

    @Test
    void setFloat49731() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setFloat("sample", 2.5f); });
        }
    }

    @Test
    void setDouble49732() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            value.setDouble(1, 2.5d);
            assertEquals(2.5d, ((BaseRowSet) rows).getParams()[0]);
        }
    }

    @Test
    void setDouble49733() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setDouble("sample", 2.5d); });
        }
    }

    @Test
    void setBigDecimal49734() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            value.setBigDecimal(1, java.math.BigDecimal.TEN);
            assertEquals("10", ((BaseRowSet) rows).getParams()[0].toString());
        }
    }

    @Test
    void setBigDecimal49735() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setBigDecimal("sample", java.math.BigDecimal.TEN); });
        }
    }

    @Test
    void setString49737() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setString("sample", "sample"); });
        }
    }

    @Test
    void setBytes49738() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            value.setBytes(1, new byte[]{(byte) 2, (byte) 2, (byte) 2});
            assertEquals("[[2, 2, 2]]", java.util.Arrays.deepToString(new Object[]{((BaseRowSet) rows).getParams()[0]}));
        }
    }

    @Test
    void setBytes49739() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setBytes("sample", new byte[]{(byte) 2, (byte) 2, (byte) 2}); });
        }
    }

    @Test
    void setDate49740() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            value.setDate(1, java.sql.Date.valueOf("2024-02-29"));
            assertEquals("2024-02-29", ((BaseRowSet) rows).getParams()[0].toString());
        }
    }

    @Test
    void setTime49741() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            value.setTime(1, java.sql.Time.valueOf("12:34:56"));
            assertEquals("12:34:56", ((BaseRowSet) rows).getParams()[0].toString());
        }
    }

    @Test
    void setTimestamp49742() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            value.setTimestamp(1, java.sql.Timestamp.valueOf("2024-02-29 12:34:56"));
            assertEquals("2024-02-29 12:34:56.0", ((BaseRowSet) rows).getParams()[0].toString());
        }
    }

    @Test
    void setTimestamp49743() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setTimestamp("sample", java.sql.Timestamp.valueOf("2024-02-29 12:34:56")); });
        }
    }

    @Test
    void setAsciiStream49744() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            value.setAsciiStream(1, new java.io.ByteArrayInputStream(new byte[]{1,2,3,4}), 1);
            assertEquals(1, ((BaseRowSet) rows).getParams().length);
        }
    }

    @Test
    void setAsciiStream49745() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setAsciiStream("sample", new java.io.ByteArrayInputStream(new byte[]{1,2,3,4}), 1); });
        }
    }

    @Test
    void setBinaryStream49746() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            value.setBinaryStream(1, new java.io.ByteArrayInputStream(new byte[]{1,2,3,4}), 1);
            assertEquals(1, ((BaseRowSet) rows).getParams().length);
        }
    }

    @Test
    void setBinaryStream49747() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setBinaryStream("sample", new java.io.ByteArrayInputStream(new byte[]{1,2,3,4}), 1); });
        }
    }

    @Test
    void setCharacterStream49748() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            value.setCharacterStream(1, new java.io.StringReader("sample"), 1);
            assertEquals(1, ((BaseRowSet) rows).getParams().length);
        }
    }

    @Test
    void setCharacterStream49749() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setCharacterStream("sample", new java.io.StringReader("sample"), 1); });
        }
    }

    @Test
    void setAsciiStream49750() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setAsciiStream(1, new java.io.ByteArrayInputStream(new byte[]{1,2,3,4})); });
        }
    }

    @Test
    void setAsciiStream49751() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setAsciiStream("sample", new java.io.ByteArrayInputStream(new byte[]{1,2,3,4})); });
        }
    }

    @Test
    void setBinaryStream49752() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setBinaryStream(1, new java.io.ByteArrayInputStream(new byte[]{1,2,3,4})); });
        }
    }

    @Test
    void setBinaryStream49753() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setBinaryStream("sample", new java.io.ByteArrayInputStream(new byte[]{1,2,3,4})); });
        }
    }

    @Test
    void setCharacterStream49754() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setCharacterStream(1, new java.io.StringReader("sample")); });
        }
    }

    @Test
    void setCharacterStream49755() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setCharacterStream("sample", new java.io.StringReader("sample")); });
        }
    }

    @Test
    void setNCharacterStream49756() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setNCharacterStream(1, new java.io.StringReader("sample")); });
        }
    }

    @Test
    void setObject49758() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setObject("sample", "sample", Types.VARCHAR, 1); });
        }
    }

    @Test
    void setObject49760() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setObject("sample", "sample", Types.VARCHAR); });
        }
    }

    @Test
    void setObject49761() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setObject("sample", "sample"); });
        }
    }

    @Test
    void setObject49762() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            value.setObject(1, "sample");
            assertEquals("sample", ((BaseRowSet) rows).getParams()[0]);
        }
    }

    @Test
    void setRef49763() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLException.class, () -> { value.setRef(1, (Ref) null); });
        }
    }

    @Test
    void setBlob49765() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setBlob(1, new java.io.ByteArrayInputStream(new byte[]{1,2,3,4}), 2L); });
        }
    }

    @Test
    void setBlob49766() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setBlob(1, new java.io.ByteArrayInputStream(new byte[]{1,2,3,4})); });
        }
    }

    @Test
    void setBlob49767() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setBlob("sample", new java.io.ByteArrayInputStream(new byte[]{1,2,3,4}), 2L); });
        }
    }

    @Test
    void setBlob49768() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setBlob("sample", new javax.sql.rowset.serial.SerialBlob(new byte[]{1,2})); });
        }
    }

    @Test
    void setBlob49769() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setBlob("sample", new java.io.ByteArrayInputStream(new byte[]{1,2,3,4})); });
        }
    }

    @Test
    void setClob49770() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(javax.sql.rowset.serial.SerialException.class, () -> { value.setClob(1, new javax.sql.rowset.serial.SerialClob("text".toCharArray())); });
        }
    }

    @Test
    void setClob49771() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setClob(1, new java.io.StringReader("sample"), 2L); });
        }
    }

    @Test
    void setClob49772() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setClob(1, new java.io.StringReader("sample")); });
        }
    }

    @Test
    void setClob49773() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setClob("sample", new java.io.StringReader("sample"), 2L); });
        }
    }

    @Test
    void setClob49774() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setClob("sample", new javax.sql.rowset.serial.SerialClob("text".toCharArray())); });
        }
    }

    @Test
    void setClob49775() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setClob("sample", new java.io.StringReader("sample")); });
        }
    }

    @Test
    void setArray49776() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLException.class, () -> { value.setArray(1, (java.sql.Array) null); });
        }
    }

    @Test
    void setDate49777() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            value.setDate(1, java.sql.Date.valueOf("2024-02-29"), java.util.Calendar.getInstance(java.util.TimeZone.getTimeZone("UTC")));
            assertEquals(1, ((BaseRowSet) rows).getParams().length);
        }
    }

    @Test
    void setDate49778() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setDate("sample", java.sql.Date.valueOf("2024-02-29")); });
        }
    }

    @Test
    void setDate49779() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setDate("sample", java.sql.Date.valueOf("2024-02-29"), java.util.Calendar.getInstance(java.util.TimeZone.getTimeZone("UTC"))); });
        }
    }

    @Test
    void setTime49780() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            value.setTime(1, java.sql.Time.valueOf("12:34:56"), java.util.Calendar.getInstance(java.util.TimeZone.getTimeZone("UTC")));
            assertEquals(1, ((BaseRowSet) rows).getParams().length);
        }
    }

    @Test
    void setTime49781() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setTime("sample", java.sql.Time.valueOf("12:34:56")); });
        }
    }

    @Test
    void setTime49782() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setTime("sample", java.sql.Time.valueOf("12:34:56"), java.util.Calendar.getInstance(java.util.TimeZone.getTimeZone("UTC"))); });
        }
    }

    @Test
    void setTimestamp49783() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            value.setTimestamp(1, java.sql.Timestamp.valueOf("2024-02-29 12:34:56"), java.util.Calendar.getInstance(java.util.TimeZone.getTimeZone("UTC")));
            assertEquals(1, ((BaseRowSet) rows).getParams().length);
        }
    }

    @Test
    void setTimestamp49784() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setTimestamp("sample", java.sql.Timestamp.valueOf("2024-02-29 12:34:56"), java.util.Calendar.getInstance(java.util.TimeZone.getTimeZone("UTC"))); });
        }
    }

    @Test
    void setSQLXML49789() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setSQLXML(1, (SQLXML) null); });
        }
    }

    @Test
    void setSQLXML49790() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setSQLXML("sample", (SQLXML) null); });
        }
    }

    @Test
    void setRowId49791() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setRowId(1, (RowId) null); });
        }
    }

    @Test
    void setRowId49792() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setRowId("sample", (RowId) null); });
        }
    }

    @Test
    void setNString49793() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setNString(1, "sample"); });
        }
    }

    @Test
    void setNString49794() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setNString("sample", "sample"); });
        }
    }

    @Test
    void setNCharacterStream49795() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setNCharacterStream(1, new java.io.StringReader("sample"), 2L); });
        }
    }

    @Test
    void setNCharacterStream49796() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setNCharacterStream("sample", new java.io.StringReader("sample"), 2L); });
        }
    }

    @Test
    void setNCharacterStream49797() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setNCharacterStream("sample", new java.io.StringReader("sample")); });
        }
    }

    @Test
    void setNClob49798() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setNClob("sample", (NClob) null); });
        }
    }

    @Test
    void setNClob49799() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setNClob("sample", new java.io.StringReader("sample"), 2L); });
        }
    }

    @Test
    void setNClob49800() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setNClob("sample", new java.io.StringReader("sample")); });
        }
    }

    @Test
    void setNClob49801() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setNClob(1, new java.io.StringReader("sample"), 2L); });
        }
    }

    @Test
    void setNClob49802() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setNClob(1, (NClob) null); });
        }
    }

    @Test
    void setNClob49803() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setNClob(1, new java.io.StringReader("sample")); });
        }
    }

    @Test
    void setURL49804() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.RowSet value = rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setURL(1, java.net.URI.create("https://example.org/path").toURL()); });
        }
    }

    @Test
    void setUsername49885() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            value.setUsername("sample");
            assertEquals("sample", value.getUsername());
        }
    }

    @Test
    void setConcurrency49890() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            value.setConcurrency(ResultSet.CONCUR_READ_ONLY);
            assertEquals(1007, value.getConcurrency());
        }
    }

    @Test
    void setReadOnly49892() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            value.setReadOnly(true);
            assertEquals(true, value.isReadOnly());
        }
    }

    @Test
    void setTransactionIsolation49894() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            value.setTransactionIsolation(Connection.TRANSACTION_SERIALIZABLE);
            assertEquals(8, value.getTransactionIsolation());
        }
    }

    @Test
    void getTypeMap49895() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertNull(value.getTypeMap());
        }
    }

    @Test
    void setTypeMap49896() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            value.setTypeMap(new HashMap<>());
            assertEquals("{}", value.getTypeMap().toString());
        }
    }

    @Test
    void getMaxFieldSize49897() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertEquals(0, value.getMaxFieldSize());
        }
    }

    @Test
    void setMaxFieldSize49898() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            value.setMaxFieldSize(1);
            assertEquals(1, value.getMaxFieldSize());
        }
    }

    @Test
    void setEscapeProcessing49901() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            value.setEscapeProcessing(true);
            assertEquals(true, value.getEscapeProcessing());
        }
    }

    @Test
    void getQueryTimeout49902() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertEquals(0, value.getQueryTimeout());
        }
    }

    @Test
    void setQueryTimeout49903() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            value.setQueryTimeout(1);
            assertEquals(1, value.getQueryTimeout());
        }
    }

    @Test
    void setShowDeleted49905() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            value.setShowDeleted(true);
            assertEquals(true, value.getShowDeleted());
        }
    }

    @Test
    void setNull49913() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            value.setNull(1, Types.VARCHAR, "sample");
            assertEquals("[[null, 12, sample]]", java.util.Arrays.deepToString(new Object[]{((BaseRowSet) rows).getParams()[0]}));
        }
    }

    @Test
    void setBoolean49914() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            value.setBoolean(1, true);
            assertEquals(true, ((BaseRowSet) rows).getParams()[0]);
        }
    }

    @Test
    void setByte49915() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            value.setByte(1, (byte) 2);
            assertEquals((byte) 2, ((BaseRowSet) rows).getParams()[0]);
        }
    }

    @Test
    void setShort49916() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            value.setShort(1, (short) 2);
            assertEquals((short) 2, ((BaseRowSet) rows).getParams()[0]);
        }
    }

    @Test
    void setLong49918() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            value.setLong(1, 2L);
            assertEquals(2L, ((BaseRowSet) rows).getParams()[0]);
        }
    }

    @Test
    void setFloat49919() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            value.setFloat(1, 2.5f);
            assertEquals(2.5f, ((BaseRowSet) rows).getParams()[0]);
        }
    }

    @Test
    void setDouble49920() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            value.setDouble(1, 2.5d);
            assertEquals(2.5d, ((BaseRowSet) rows).getParams()[0]);
        }
    }

    @Test
    void setBigDecimal49921() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            value.setBigDecimal(1, java.math.BigDecimal.TEN);
            assertEquals("10", ((BaseRowSet) rows).getParams()[0].toString());
        }
    }

    @Test
    void setBytes49923() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            value.setBytes(1, new byte[]{(byte) 2, (byte) 2, (byte) 2});
            assertEquals("[[2, 2, 2]]", java.util.Arrays.deepToString(new Object[]{((BaseRowSet) rows).getParams()[0]}));
        }
    }

    @Test
    void setDate49924() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            value.setDate(1, java.sql.Date.valueOf("2024-02-29"));
            assertEquals("2024-02-29", ((BaseRowSet) rows).getParams()[0].toString());
        }
    }

    @Test
    void setTime49925() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            value.setTime(1, java.sql.Time.valueOf("12:34:56"));
            assertEquals("12:34:56", ((BaseRowSet) rows).getParams()[0].toString());
        }
    }

    @Test
    void setTimestamp49926() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            value.setTimestamp(1, java.sql.Timestamp.valueOf("2024-02-29 12:34:56"));
            assertEquals("2024-02-29 12:34:56.0", ((BaseRowSet) rows).getParams()[0].toString());
        }
    }

    @Test
    void setAsciiStream49927() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            value.setAsciiStream(1, new java.io.ByteArrayInputStream(new byte[]{1,2,3,4}), 1);
            assertEquals(1, ((BaseRowSet) rows).getParams().length);
        }
    }

    @Test
    void setAsciiStream49928() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setAsciiStream(1, new java.io.ByteArrayInputStream(new byte[]{1,2,3,4})); });
        }
    }

    @Test
    void setBinaryStream49930() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setBinaryStream(1, new java.io.ByteArrayInputStream(new byte[]{1,2,3,4})); });
        }
    }

    @Test
    void setUnicodeStream49931() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            value.setUnicodeStream(1, new java.io.ByteArrayInputStream(new byte[]{1,2,3,4}), 1);
            assertEquals(1, ((BaseRowSet) rows).getParams().length);
        }
    }

    @Test
    void setCharacterStream49932() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            value.setCharacterStream(1, new java.io.StringReader("sample"), 1);
            assertEquals(1, ((BaseRowSet) rows).getParams().length);
        }
    }

    @Test
    void setCharacterStream49933() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setCharacterStream(1, new java.io.StringReader("sample")); });
        }
    }

    @Test
    void setObject49935() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            value.setObject(1, "sample", Types.VARCHAR);
            assertEquals("[[sample, 12]]", java.util.Arrays.deepToString(new Object[]{((BaseRowSet) rows).getParams()[0]}));
        }
    }

    @Test
    void setObject49936() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            value.setObject(1, "sample");
            assertEquals("sample", ((BaseRowSet) rows).getParams()[0]);
        }
    }

    @Test
    void setRef49937() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLException.class, () -> { value.setRef(1, (Ref) null); });
        }
    }

    @Test
    void setClob49939() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(javax.sql.rowset.serial.SerialException.class, () -> { value.setClob(1, new javax.sql.rowset.serial.SerialClob("text".toCharArray())); });
        }
    }

    @Test
    void setArray49940() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLException.class, () -> { value.setArray(1, (java.sql.Array) null); });
        }
    }

    @Test
    void setDate49941() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            value.setDate(1, java.sql.Date.valueOf("2024-02-29"), java.util.Calendar.getInstance(java.util.TimeZone.getTimeZone("UTC")));
            assertEquals(1, ((BaseRowSet) rows).getParams().length);
        }
    }

    @Test
    void setTime49942() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            value.setTime(1, java.sql.Time.valueOf("12:34:56"), java.util.Calendar.getInstance(java.util.TimeZone.getTimeZone("UTC")));
            assertEquals(1, ((BaseRowSet) rows).getParams().length);
        }
    }

    @Test
    void setTimestamp49943() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            value.setTimestamp(1, java.sql.Timestamp.valueOf("2024-02-29 12:34:56"), java.util.Calendar.getInstance(java.util.TimeZone.getTimeZone("UTC")));
            assertEquals(1, ((BaseRowSet) rows).getParams().length);
        }
    }

    @Test
    void setNull49946() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setNull("sample", Types.VARCHAR); });
        }
    }

    @Test
    void setNull49947() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setNull("sample", Types.VARCHAR, "sample"); });
        }
    }

    @Test
    void setBoolean49948() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setBoolean("sample", true); });
        }
    }

    @Test
    void setByte49949() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setByte("sample", (byte) 2); });
        }
    }

    @Test
    void setShort49950() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setShort("sample", (short) 2); });
        }
    }

    @Test
    void setLong49952() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setLong("sample", 2L); });
        }
    }

    @Test
    void setFloat49953() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setFloat("sample", 2.5f); });
        }
    }

    @Test
    void setDouble49954() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setDouble("sample", 2.5d); });
        }
    }

    @Test
    void setBigDecimal49955() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setBigDecimal("sample", java.math.BigDecimal.TEN); });
        }
    }

    @Test
    void setString49956() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setString("sample", "sample"); });
        }
    }

    @Test
    void setBytes49957() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setBytes("sample", new byte[]{(byte) 2, (byte) 2, (byte) 2}); });
        }
    }

    @Test
    void setTimestamp49958() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setTimestamp("sample", java.sql.Timestamp.valueOf("2024-02-29 12:34:56")); });
        }
    }

    @Test
    void setAsciiStream49959() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setAsciiStream("sample", new java.io.ByteArrayInputStream(new byte[]{1,2,3,4}), 1); });
        }
    }

    @Test
    void setBinaryStream49960() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setBinaryStream("sample", new java.io.ByteArrayInputStream(new byte[]{1,2,3,4}), 1); });
        }
    }

    @Test
    void setCharacterStream49961() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setCharacterStream("sample", new java.io.StringReader("sample"), 1); });
        }
    }

    @Test
    void setAsciiStream49962() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setAsciiStream("sample", new java.io.ByteArrayInputStream(new byte[]{1,2,3,4})); });
        }
    }

    @Test
    void setBinaryStream49963() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setBinaryStream("sample", new java.io.ByteArrayInputStream(new byte[]{1,2,3,4})); });
        }
    }

    @Test
    void setCharacterStream49964() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setCharacterStream("sample", new java.io.StringReader("sample")); });
        }
    }

    @Test
    void setNCharacterStream49965() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setNCharacterStream(1, new java.io.StringReader("sample")); });
        }
    }

    @Test
    void setObject49966() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setObject("sample", "sample", Types.VARCHAR, 1); });
        }
    }

    @Test
    void setObject49967() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setObject("sample", "sample", Types.VARCHAR); });
        }
    }

    @Test
    void setObject49968() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setObject("sample", "sample"); });
        }
    }

    @Test
    void setBlob49969() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setBlob(1, new java.io.ByteArrayInputStream(new byte[]{1,2,3,4}), 2L); });
        }
    }

    @Test
    void setBlob49970() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setBlob(1, new java.io.ByteArrayInputStream(new byte[]{1,2,3,4})); });
        }
    }

    @Test
    void setBlob49971() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setBlob("sample", new java.io.ByteArrayInputStream(new byte[]{1,2,3,4}), 2L); });
        }
    }

    @Test
    void setBlob49972() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setBlob("sample", new javax.sql.rowset.serial.SerialBlob(new byte[]{1,2})); });
        }
    }

    @Test
    void setBlob49973() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setBlob("sample", new java.io.ByteArrayInputStream(new byte[]{1,2,3,4})); });
        }
    }

    @Test
    void setClob49974() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setClob(1, new java.io.StringReader("sample"), 2L); });
        }
    }

    @Test
    void setClob49975() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setClob(1, new java.io.StringReader("sample")); });
        }
    }

    @Test
    void setClob49976() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setClob("sample", new java.io.StringReader("sample"), 2L); });
        }
    }

    @Test
    void setClob49977() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setClob("sample", new javax.sql.rowset.serial.SerialClob("text".toCharArray())); });
        }
    }

    @Test
    void setClob49978() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setClob("sample", new java.io.StringReader("sample")); });
        }
    }

    @Test
    void setDate49979() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setDate("sample", java.sql.Date.valueOf("2024-02-29")); });
        }
    }

    @Test
    void setDate49980() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setDate("sample", java.sql.Date.valueOf("2024-02-29"), java.util.Calendar.getInstance(java.util.TimeZone.getTimeZone("UTC"))); });
        }
    }

    @Test
    void setTime49981() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setTime("sample", java.sql.Time.valueOf("12:34:56")); });
        }
    }

    @Test
    void setTime49982() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setTime("sample", java.sql.Time.valueOf("12:34:56"), java.util.Calendar.getInstance(java.util.TimeZone.getTimeZone("UTC"))); });
        }
    }

    @Test
    void setTimestamp49983() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setTimestamp("sample", java.sql.Timestamp.valueOf("2024-02-29 12:34:56"), java.util.Calendar.getInstance(java.util.TimeZone.getTimeZone("UTC"))); });
        }
    }

    @Test
    void setSQLXML49984() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setSQLXML(1, (SQLXML) null); });
        }
    }

    @Test
    void setSQLXML49985() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setSQLXML("sample", (SQLXML) null); });
        }
    }

    @Test
    void setRowId49986() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setRowId(1, (RowId) null); });
        }
    }

    @Test
    void setRowId49987() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setRowId("sample", (RowId) null); });
        }
    }

    @Test
    void setNString49988() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setNString(1, "sample"); });
        }
    }

    @Test
    void setNString49989() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setNString("sample", "sample"); });
        }
    }

    @Test
    void setNCharacterStream49990() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setNCharacterStream(1, new java.io.StringReader("sample"), 2L); });
        }
    }

    @Test
    void setNCharacterStream49991() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setNCharacterStream("sample", new java.io.StringReader("sample"), 2L); });
        }
    }

    @Test
    void setNCharacterStream49992() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setNCharacterStream("sample", new java.io.StringReader("sample")); });
        }
    }

    @Test
    void setNClob49993() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setNClob("sample", (NClob) null); });
        }
    }

    @Test
    void setNClob49994() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setNClob("sample", new java.io.StringReader("sample"), 2L); });
        }
    }

    @Test
    void setNClob49995() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setNClob("sample", new java.io.StringReader("sample")); });
        }
    }

    @Test
    void setNClob49996() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setNClob(1, new java.io.StringReader("sample"), 2L); });
        }
    }

    @Test
    void setNClob49997() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setNClob(1, (NClob) null); });
        }
    }

    @Test
    void setNClob49998() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setNClob(1, new java.io.StringReader("sample")); });
        }
    }

    @Test
    void setURL49999() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.BaseRowSet value = (BaseRowSet) rows;
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.setURL(1, java.net.URI.create("https://example.org/path").toURL()); });
        }
    }

    @Test
    void toCollection50014() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.CachedRowSet value = rows;
            assertEquals("[]", value.toCollection(1).toString());
        }
    }

    @Test
    void toCollection50015() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.CachedRowSet value = rows;
            assertThrows(java.lang.NullPointerException.class, () -> value.toCollection("sample"));
        }
    }

    @Test
    void nextPage50041() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.CachedRowSet value = rows;
            assertThrows(java.sql.SQLException.class, () -> value.nextPage());
        }
    }

    @Test
    void previousPage50042() throws Exception {
        try (CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet()) {
            javax.sql.rowset.CachedRowSet value = rows;
            assertThrows(java.sql.SQLException.class, () -> value.previousPage());
        }
    }
}
