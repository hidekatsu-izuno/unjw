// SPDX-License-Identifier: Apache-2.0

package others;

import java.util.*;
import java.sql.*;

import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings({"unchecked", "rawtypes", "deprecation", "removal"})
class JdbcMutationTest {

    @Test
    void registerOutParameter48386() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.registerOutParameter(0, Types.INTEGER); }).getSQLState());
        }
    }

    @Test
    void registerOutParameter48387() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.registerOutParameter(0, Types.INTEGER, 1); }).getSQLState());
        }
    }

    @Test
    void registerOutParameter48412() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.registerOutParameter(0, Types.INTEGER, "ab"); }).getSQLState());
        }
    }

    @Test
    void registerOutParameter48413() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.registerOutParameter("MISSING", Types.INTEGER); }).getSQLState());
        }
    }

    @Test
    void registerOutParameter48414() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.registerOutParameter("MISSING", Types.INTEGER, 1); }).getSQLState());
        }
    }

    @Test
    void registerOutParameter48415() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.registerOutParameter("MISSING", Types.INTEGER, "ab"); }).getSQLState());
        }
    }

    @Test
    void setURL48417() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("HYC00", assertThrows(java.sql.SQLException.class, () -> { value.setURL("MISSING", java.net.URI.create("https://example.org").toURL()); }).getSQLState());
        }
    }

    @Test
    void setNull48418() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setNull("MISSING", Types.INTEGER); }).getSQLState());
        }
    }

    @Test
    void setBoolean48419() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setBoolean("MISSING", true); }).getSQLState());
        }
    }

    @Test
    void setByte48420() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setByte("MISSING", (byte) 2); }).getSQLState());
        }
    }

    @Test
    void setShort48421() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setShort("MISSING", (short) 2); }).getSQLState());
        }
    }

    @Test
    void setInt48422() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setInt("MISSING", Types.INTEGER); }).getSQLState());
        }
    }

    @Test
    void setLong48423() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setLong("MISSING", 2L); }).getSQLState());
        }
    }

    @Test
    void setFloat48424() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setFloat("MISSING", 2.5f); }).getSQLState());
        }
    }

    @Test
    void setDouble48425() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setDouble("MISSING", 2.5d); }).getSQLState());
        }
    }

    @Test
    void setBigDecimal48426() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setBigDecimal("MISSING", java.math.BigDecimal.TEN); }).getSQLState());
        }
    }

    @Test
    void setString48427() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setString("MISSING", "ab"); }).getSQLState());
        }
    }

    @Test
    void setBytes48428() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setBytes("MISSING", new byte[]{(byte) 2, (byte) 2, (byte) 2}); }).getSQLState());
        }
    }

    @Test
    void setDate48429() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setDate("MISSING", java.sql.Date.valueOf("2024-02-29")); }).getSQLState());
        }
    }

    @Test
    void setTime48430() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setTime("MISSING", java.sql.Time.valueOf("12:34:56")); }).getSQLState());
        }
    }

    @Test
    void setTimestamp48431() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setTimestamp("MISSING", java.sql.Timestamp.valueOf("2024-02-29 12:34:56")); }).getSQLState());
        }
    }

    @Test
    void setAsciiStream48432() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setAsciiStream("MISSING", new java.io.ByteArrayInputStream(new byte[]{1,2,3,4}), 1); }).getSQLState());
        }
    }

    @Test
    void setBinaryStream48433() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setBinaryStream("MISSING", new java.io.ByteArrayInputStream(new byte[]{1,2,3,4}), 1); }).getSQLState());
        }
    }

    @Test
    void setObject48434() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setObject("MISSING", "ab", 1, 1); }).getSQLState());
        }
    }

    @Test
    void setObject48435() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setObject("MISSING", "ab", 1); }).getSQLState());
        }
    }

    @Test
    void setObject48436() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setObject("MISSING", "ab"); }).getSQLState());
        }
    }

    @Test
    void setCharacterStream48437() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setCharacterStream("MISSING", new java.io.StringReader("sample"), 1); }).getSQLState());
        }
    }

    @Test
    void setDate48438() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setDate("MISSING", java.sql.Date.valueOf("2024-02-29"), java.util.Calendar.getInstance(java.util.TimeZone.getTimeZone("UTC"))); }).getSQLState());
        }
    }

    @Test
    void setTime48439() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setTime("MISSING", java.sql.Time.valueOf("12:34:56"), java.util.Calendar.getInstance(java.util.TimeZone.getTimeZone("UTC"))); }).getSQLState());
        }
    }

    @Test
    void setTimestamp48440() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setTimestamp("MISSING", java.sql.Timestamp.valueOf("2024-02-29 12:34:56"), java.util.Calendar.getInstance(java.util.TimeZone.getTimeZone("UTC"))); }).getSQLState());
        }
    }

    @Test
    void setNull48441() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setNull("MISSING", Types.INTEGER, "ab"); }).getSQLState());
        }
    }

    @Test
    void getString48442() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getString("MISSING")).getSQLState());
        }
    }

    @Test
    void getBoolean48443() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getBoolean("MISSING")).getSQLState());
        }
    }

    @Test
    void getByte48444() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getByte("MISSING")).getSQLState());
        }
    }

    @Test
    void getShort48445() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getShort("MISSING")).getSQLState());
        }
    }

    @Test
    void getInt48446() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getInt("MISSING")).getSQLState());
        }
    }

    @Test
    void getLong48447() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getLong("MISSING")).getSQLState());
        }
    }

    @Test
    void getFloat48448() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getFloat("MISSING")).getSQLState());
        }
    }

    @Test
    void getDouble48449() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getDouble("MISSING")).getSQLState());
        }
    }

    @Test
    void getBytes48450() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getBytes("MISSING")).getSQLState());
        }
    }

    @Test
    void getDate48451() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getDate("MISSING")).getSQLState());
        }
    }

    @Test
    void getTime48452() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getTime("MISSING")).getSQLState());
        }
    }

    @Test
    void getTimestamp48453() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getTimestamp("MISSING")).getSQLState());
        }
    }

    @Test
    void getObject48454() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getObject("MISSING")).getSQLState());
        }
    }

    @Test
    void getBigDecimal48455() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getBigDecimal("MISSING")).getSQLState());
        }
    }

    @Test
    void getObject48456() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("HYC00", assertThrows(java.sql.SQLException.class, () -> value.getObject("MISSING", java.util.Map.of())).getSQLState());
        }
    }

    @Test
    void getRef48457() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("HYC00", assertThrows(java.sql.SQLException.class, () -> value.getRef("MISSING")).getSQLState());
        }
    }

    @Test
    void getBlob48458() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getBlob("MISSING")).getSQLState());
        }
    }

    @Test
    void getClob48459() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getClob("MISSING")).getSQLState());
        }
    }

    @Test
    void getArray48460() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getArray("MISSING")).getSQLState());
        }
    }

    @Test
    void getDate48461() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getDate("MISSING", java.util.Calendar.getInstance(java.util.TimeZone.getTimeZone("UTC")))).getSQLState());
        }
    }

    @Test
    void getTime48462() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getTime("MISSING", java.util.Calendar.getInstance(java.util.TimeZone.getTimeZone("UTC")))).getSQLState());
        }
    }

    @Test
    void getTimestamp48463() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getTimestamp("MISSING", java.util.Calendar.getInstance(java.util.TimeZone.getTimeZone("UTC")))).getSQLState());
        }
    }

    @Test
    void getURL48464() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("HYC00", assertThrows(java.sql.SQLException.class, () -> value.getURL("MISSING")).getSQLState());
        }
    }

    @Test
    void getRowId48466() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("HYC00", assertThrows(java.sql.SQLException.class, () -> value.getRowId("MISSING")).getSQLState());
        }
    }

    @Test
    void setRowId48467() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("HYC00", assertThrows(java.sql.SQLException.class, () -> { value.setRowId("MISSING", (RowId) null); }).getSQLState());
        }
    }

    @Test
    void setNString48468() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setNString("MISSING", "ab"); }).getSQLState());
        }
    }

    @Test
    void setNCharacterStream48469() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setNCharacterStream("MISSING", new java.io.StringReader("sample"), 2L); }).getSQLState());
        }
    }

    @Test
    void setNClob48470() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setNClob("MISSING", db.createNClob()); }).getSQLState());
        }
    }

    @Test
    void setClob48471() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setClob("MISSING", new java.io.StringReader("sample"), 2L); }).getSQLState());
        }
    }

    @Test
    void setBlob48472() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setBlob("MISSING", new java.io.ByteArrayInputStream(new byte[]{1,2,3,4}), 2L); }).getSQLState());
        }
    }

    @Test
    void setNClob48473() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setNClob("MISSING", new java.io.StringReader("sample"), 2L); }).getSQLState());
        }
    }

    @Test
    void getNClob48475() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getNClob("MISSING")).getSQLState());
        }
    }

    @Test
    void setSQLXML48476() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setSQLXML("MISSING", db.createSQLXML()); }).getSQLState());
        }
    }

    @Test
    void getSQLXML48478() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getSQLXML("MISSING")).getSQLState());
        }
    }

    @Test
    void getNString48480() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getNString("MISSING")).getSQLState());
        }
    }

    @Test
    void getNCharacterStream48482() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getNCharacterStream("MISSING")).getSQLState());
        }
    }

    @Test
    void getCharacterStream48484() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getCharacterStream("MISSING")).getSQLState());
        }
    }

    @Test
    void setBlob48485() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setBlob("MISSING", db.createBlob()); }).getSQLState());
        }
    }

    @Test
    void setClob48486() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setClob("MISSING", db.createClob()); }).getSQLState());
        }
    }

    @Test
    void setAsciiStream48487() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setAsciiStream("MISSING", new java.io.ByteArrayInputStream(new byte[]{1,2,3,4}), 2L); }).getSQLState());
        }
    }

    @Test
    void setBinaryStream48488() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setBinaryStream("MISSING", new java.io.ByteArrayInputStream(new byte[]{1,2,3,4}), 2L); }).getSQLState());
        }
    }

    @Test
    void setCharacterStream48489() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setCharacterStream("MISSING", new java.io.StringReader("sample"), 2L); }).getSQLState());
        }
    }

    @Test
    void setAsciiStream48490() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setAsciiStream("MISSING", new java.io.ByteArrayInputStream(new byte[]{1,2,3,4})); }).getSQLState());
        }
    }

    @Test
    void setBinaryStream48491() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setBinaryStream("MISSING", new java.io.ByteArrayInputStream(new byte[]{1,2,3,4})); }).getSQLState());
        }
    }

    @Test
    void setCharacterStream48492() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setCharacterStream("MISSING", new java.io.StringReader("sample")); }).getSQLState());
        }
    }

    @Test
    void setNCharacterStream48493() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setNCharacterStream("MISSING", new java.io.StringReader("sample")); }).getSQLState());
        }
    }

    @Test
    void setClob48494() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setClob("MISSING", new java.io.StringReader("sample")); }).getSQLState());
        }
    }

    @Test
    void setBlob48495() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setBlob("MISSING", new java.io.ByteArrayInputStream(new byte[]{1,2,3,4})); }).getSQLState());
        }
    }

    @Test
    void setNClob48496() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setNClob("MISSING", new java.io.StringReader("sample")); }).getSQLState());
        }
    }

    @Test
    void getObject48498() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getObject("MISSING", String.class)).getSQLState());
        }
    }

    @Test
    void setObject48499() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setObject("MISSING", "ab", JDBCType.VARCHAR, 1); }).getSQLState());
        }
    }

    @Test
    void setObject48500() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setObject("MISSING", "ab", JDBCType.VARCHAR); }).getSQLState());
        }
    }

    @Test
    void registerOutParameter48501() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.registerOutParameter(0, JDBCType.VARCHAR); });
        }
    }

    @Test
    void registerOutParameter48502() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.registerOutParameter(0, JDBCType.VARCHAR, 1); });
        }
    }

    @Test
    void registerOutParameter48503() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.registerOutParameter(0, JDBCType.VARCHAR, "ab"); });
        }
    }

    @Test
    void registerOutParameter48504() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.registerOutParameter("MISSING", JDBCType.VARCHAR); });
        }
    }

    @Test
    void registerOutParameter48505() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.registerOutParameter("MISSING", JDBCType.VARCHAR, 1); });
        }
    }

    @Test
    void registerOutParameter48506() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             CallableStatement value = db.prepareCall("{? = call ABS(?)}")) {
            assertThrows(java.sql.SQLFeatureNotSupportedException.class, () -> { value.registerOutParameter("MISSING", JDBCType.VARCHAR, "ab"); });
        }
    }

    @Test
    void prepareCall48536() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:")) {
            Connection value = db;
            assertEquals(1003, value.prepareCall("select 1").getResultSetType());
        }
    }

    @Test
    void setTransactionIsolation48549() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:")) {
            Connection value = db;
            value.setTransactionIsolation(Connection.TRANSACTION_SERIALIZABLE);
            assertEquals(8, value.getTransactionIsolation());
        }
    }

    @Test
    void createStatement48553() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:")) {
            Connection value = db;
            assertEquals(1004, value.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_READ_ONLY).getResultSetType());
        }
    }

    @Test
    void prepareStatement48554() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:")) {
            Connection value = db;
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.prepareStatement("select 1", ResultSet.CONCUR_READ_ONLY, ResultSet.HOLD_CURSORS_OVER_COMMIT).getResultSetType()).getSQLState());
        }
    }

    @Test
    void prepareCall48555() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:")) {
            Connection value = db;
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.prepareCall("select 1", ResultSet.CONCUR_READ_ONLY, ResultSet.HOLD_CURSORS_OVER_COMMIT).getResultSetType()).getSQLState());
        }
    }

    @Test
    void setHoldability48558() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:")) {
            Connection value = db;
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setHoldability(ResultSet.CONCUR_READ_ONLY); }).getSQLState());
        }
    }

    @Test
    void createStatement48564() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:")) {
            Connection value = db;
            assertEquals(1004, value.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_READ_ONLY, ResultSet.HOLD_CURSORS_OVER_COMMIT).getResultSetType());
        }
    }

    @Test
    void prepareStatement48565() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:")) {
            Connection value = db;
            assertEquals(1004, value.prepareStatement("select 1", ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_READ_ONLY, ResultSet.HOLD_CURSORS_OVER_COMMIT).getResultSetType());
        }
    }

    @Test
    void prepareCall48566() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:")) {
            Connection value = db;
            assertEquals(1004, value.prepareCall("select 1", ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_READ_ONLY, ResultSet.HOLD_CURSORS_OVER_COMMIT).getResultSetType());
        }
    }

    @Test
    void prepareStatement48567() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:")) {
            Connection value = db;
            assertEquals(1003, value.prepareStatement("select 1", ResultSet.CONCUR_READ_ONLY).getResultSetType());
        }
    }

    @Test
    void prepareStatement48568() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:")) {
            Connection value = db;
            assertEquals(1003, value.prepareStatement("select 1", new int[]{ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.TYPE_SCROLL_INSENSITIVE}).getResultSetType());
        }
    }

    @Test
    void prepareStatement48569() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:")) {
            Connection value = db;
            assertEquals(1003, value.prepareStatement("select 1", new java.lang.String[]{"ab", "ab", "ab"}).getResultSetType());
        }
    }

    @Test
    void setSchema48581() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:")) {
            Connection value = db;
            value.setSchema("PUBLIC");
            assertEquals("PUBLIC", value.getSchema());
        }
    }

    @Test
    void setNetworkTimeout48584() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:")) {
            Connection value = db;
            value.setNetworkTimeout(Runnable::run, ResultSet.CONCUR_READ_ONLY);
            assertEquals(0, value.getNetworkTimeout());
        }
    }

    @Test
    void setBoolean48962() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             PreparedStatement value = db.prepareStatement("select cast(? as varchar)")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setBoolean(0, true); }).getSQLState());
        }
    }

    @Test
    void setByte48963() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             PreparedStatement value = db.prepareStatement("select cast(? as varchar)")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setByte(0, (byte) 2); }).getSQLState());
        }
    }

    @Test
    void setShort48964() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             PreparedStatement value = db.prepareStatement("select cast(? as varchar)")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setShort(0, (short) 2); }).getSQLState());
        }
    }

    @Test
    void setInt48965() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             PreparedStatement value = db.prepareStatement("select cast(? as varchar)")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setInt(0, 1); }).getSQLState());
        }
    }

    @Test
    void setLong48966() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             PreparedStatement value = db.prepareStatement("select cast(? as varchar)")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setLong(0, 2L); }).getSQLState());
        }
    }

    @Test
    void setFloat48967() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             PreparedStatement value = db.prepareStatement("select cast(? as varchar)")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setFloat(0, 2.5f); }).getSQLState());
        }
    }

    @Test
    void setDouble48968() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             PreparedStatement value = db.prepareStatement("select cast(? as varchar)")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setDouble(0, 2.5d); }).getSQLState());
        }
    }

    @Test
    void setBigDecimal48969() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             PreparedStatement value = db.prepareStatement("select cast(? as varchar)")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setBigDecimal(0, java.math.BigDecimal.TEN); }).getSQLState());
        }
    }

    @Test
    void setString48970() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             PreparedStatement value = db.prepareStatement("select cast(? as varchar)")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setString(0, "ab"); }).getSQLState());
        }
    }

    @Test
    void setBytes48971() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             PreparedStatement value = db.prepareStatement("select cast(? as varchar)")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setBytes(0, new byte[]{(byte) 2, (byte) 2, (byte) 2}); }).getSQLState());
        }
    }

    @Test
    void setDate48972() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             PreparedStatement value = db.prepareStatement("select cast(? as varchar)")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setDate(0, java.sql.Date.valueOf("2024-02-29")); }).getSQLState());
        }
    }

    @Test
    void setTime48973() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             PreparedStatement value = db.prepareStatement("select cast(? as varchar)")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setTime(0, java.sql.Time.valueOf("12:34:56")); }).getSQLState());
        }
    }

    @Test
    void setTimestamp48974() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             PreparedStatement value = db.prepareStatement("select cast(? as varchar)")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setTimestamp(0, java.sql.Timestamp.valueOf("2024-02-29 12:34:56")); }).getSQLState());
        }
    }

    @Test
    void setAsciiStream48975() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             PreparedStatement value = db.prepareStatement("select cast(? as varchar)")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setAsciiStream(0, new java.io.ByteArrayInputStream(new byte[]{1,2,3,4}), 1); }).getSQLState());
        }
    }

    @Test
    void setUnicodeStream48976() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             PreparedStatement value = db.prepareStatement("select cast(? as varchar)")) {
            assertEquals("HYC00", assertThrows(java.sql.SQLException.class, () -> { value.setUnicodeStream(0, new java.io.ByteArrayInputStream(new byte[]{1,2,3,4}), 1); }).getSQLState());
        }
    }

    @Test
    void setBinaryStream48977() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             PreparedStatement value = db.prepareStatement("select cast(? as varchar)")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setBinaryStream(0, new java.io.ByteArrayInputStream(new byte[]{1,2,3,4}), 1); }).getSQLState());
        }
    }

    @Test
    void setObject48979() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             PreparedStatement value = db.prepareStatement("select cast(? as varchar)")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setObject(0, "ab", 1); }).getSQLState());
        }
    }

    @Test
    void setCharacterStream48983() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             PreparedStatement value = db.prepareStatement("select cast(? as varchar)")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setCharacterStream(0, new java.io.StringReader("sample"), 1); }).getSQLState());
        }
    }

    @Test
    void setRef48984() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             PreparedStatement value = db.prepareStatement("select cast(? as varchar)")) {
            assertEquals("HYC00", assertThrows(java.sql.SQLException.class, () -> { value.setRef(0, (Ref) null); }).getSQLState());
        }
    }

    @Test
    void setBlob48985() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             PreparedStatement value = db.prepareStatement("select cast(? as varchar)")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setBlob(0, db.createBlob()); }).getSQLState());
        }
    }

    @Test
    void setClob48986() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             PreparedStatement value = db.prepareStatement("select cast(? as varchar)")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setClob(0, db.createClob()); }).getSQLState());
        }
    }

    @Test
    void setArray48987() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             PreparedStatement value = db.prepareStatement("select cast(? as varchar)")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setArray(0, db.createArrayOf("INTEGER", new Object[]{1, 2})); }).getSQLState());
        }
    }

    @Test
    void setDate48989() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             PreparedStatement value = db.prepareStatement("select cast(? as varchar)")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setDate(0, java.sql.Date.valueOf("2024-02-29"), java.util.Calendar.getInstance(java.util.TimeZone.getTimeZone("UTC"))); }).getSQLState());
        }
    }

    @Test
    void setTime48990() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             PreparedStatement value = db.prepareStatement("select cast(? as varchar)")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setTime(0, java.sql.Time.valueOf("12:34:56"), java.util.Calendar.getInstance(java.util.TimeZone.getTimeZone("UTC"))); }).getSQLState());
        }
    }

    @Test
    void setTimestamp48991() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             PreparedStatement value = db.prepareStatement("select cast(? as varchar)")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setTimestamp(0, java.sql.Timestamp.valueOf("2024-02-29 12:34:56"), java.util.Calendar.getInstance(java.util.TimeZone.getTimeZone("UTC"))); }).getSQLState());
        }
    }

    @Test
    void setNull48992() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             PreparedStatement value = db.prepareStatement("select cast(? as varchar)")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setNull(0, 1, "ab"); }).getSQLState());
        }
    }

    @Test
    void setURL48993() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             PreparedStatement value = db.prepareStatement("select cast(? as varchar)")) {
            assertEquals("HYC00", assertThrows(java.sql.SQLException.class, () -> { value.setURL(0, java.net.URI.create("https://example.org").toURL()); }).getSQLState());
        }
    }

    @Test
    void setRowId48995() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             PreparedStatement value = db.prepareStatement("select cast(? as varchar)")) {
            assertEquals("HYC00", assertThrows(java.sql.SQLException.class, () -> { value.setRowId(0, (RowId) null); }).getSQLState());
        }
    }

    @Test
    void setNString48996() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             PreparedStatement value = db.prepareStatement("select cast(? as varchar)")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setNString(0, "ab"); }).getSQLState());
        }
    }

    @Test
    void setNCharacterStream48997() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             PreparedStatement value = db.prepareStatement("select cast(? as varchar)")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setNCharacterStream(0, new java.io.StringReader("sample"), 2L); }).getSQLState());
        }
    }

    @Test
    void setNClob48998() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             PreparedStatement value = db.prepareStatement("select cast(? as varchar)")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setNClob(0, db.createNClob()); }).getSQLState());
        }
    }

    @Test
    void setClob48999() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             PreparedStatement value = db.prepareStatement("select cast(? as varchar)")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setClob(0, new java.io.StringReader("sample"), 2L); }).getSQLState());
        }
    }

    @Test
    void setBlob49000() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             PreparedStatement value = db.prepareStatement("select cast(? as varchar)")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setBlob(0, new java.io.ByteArrayInputStream(new byte[]{1,2,3,4}), 2L); }).getSQLState());
        }
    }

    @Test
    void setNClob49001() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             PreparedStatement value = db.prepareStatement("select cast(? as varchar)")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setNClob(0, new java.io.StringReader("sample"), 2L); }).getSQLState());
        }
    }

    @Test
    void setSQLXML49002() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             PreparedStatement value = db.prepareStatement("select cast(? as varchar)")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setSQLXML(0, db.createSQLXML()); }).getSQLState());
        }
    }

    @Test
    void setObject49003() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             PreparedStatement value = db.prepareStatement("select cast(? as varchar)")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setObject(0, "ab", 1, 1); }).getSQLState());
        }
    }

    @Test
    void setAsciiStream49004() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             PreparedStatement value = db.prepareStatement("select cast(? as varchar)")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setAsciiStream(0, new java.io.ByteArrayInputStream(new byte[]{1,2,3,4}), 2L); }).getSQLState());
        }
    }

    @Test
    void setBinaryStream49005() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             PreparedStatement value = db.prepareStatement("select cast(? as varchar)")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setBinaryStream(0, new java.io.ByteArrayInputStream(new byte[]{1,2,3,4}), 2L); }).getSQLState());
        }
    }

    @Test
    void setCharacterStream49006() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             PreparedStatement value = db.prepareStatement("select cast(? as varchar)")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setCharacterStream(0, new java.io.StringReader("sample"), 2L); }).getSQLState());
        }
    }

    @Test
    void setAsciiStream49007() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             PreparedStatement value = db.prepareStatement("select cast(? as varchar)")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setAsciiStream(0, new java.io.ByteArrayInputStream(new byte[]{1,2,3,4})); }).getSQLState());
        }
    }

    @Test
    void setBinaryStream49008() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             PreparedStatement value = db.prepareStatement("select cast(? as varchar)")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setBinaryStream(0, new java.io.ByteArrayInputStream(new byte[]{1,2,3,4})); }).getSQLState());
        }
    }

    @Test
    void setCharacterStream49009() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             PreparedStatement value = db.prepareStatement("select cast(? as varchar)")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setCharacterStream(0, new java.io.StringReader("sample")); }).getSQLState());
        }
    }

    @Test
    void setNCharacterStream49010() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             PreparedStatement value = db.prepareStatement("select cast(? as varchar)")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setNCharacterStream(0, new java.io.StringReader("sample")); }).getSQLState());
        }
    }

    @Test
    void setClob49011() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             PreparedStatement value = db.prepareStatement("select cast(? as varchar)")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setClob(0, new java.io.StringReader("sample")); }).getSQLState());
        }
    }

    @Test
    void setBlob49012() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             PreparedStatement value = db.prepareStatement("select cast(? as varchar)")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setBlob(0, new java.io.ByteArrayInputStream(new byte[]{1,2,3,4})); }).getSQLState());
        }
    }

    @Test
    void setNClob49013() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             PreparedStatement value = db.prepareStatement("select cast(? as varchar)")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setNClob(0, new java.io.StringReader("sample")); }).getSQLState());
        }
    }

    @Test
    void setObject49014() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             PreparedStatement value = db.prepareStatement("select cast(? as varchar)")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setObject(0, "ab", JDBCType.VARCHAR, 1); }).getSQLState());
        }
    }

    @Test
    void setObject49015() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             PreparedStatement value = db.prepareStatement("select cast(? as varchar)")) {
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> { value.setObject(0, "ab", JDBCType.VARCHAR); }).getSQLState());
        }
    }

    @Test
    void updateByte49109() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateByte(2, (byte) 2); value.updateRow();
            assertEquals("2", value.getString(2));
            }
        }
    }

    @Test
    void updateBytes49117() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varbinary(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateBytes(2, new byte[]{(byte) 2, (byte) 2, (byte) 2}); value.updateRow();
            assertEquals("\u0002\u0002\u0002", value.getString(2));
            }
        }
    }

    @Test
    void updateAsciiStream49121() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateAsciiStream(2, new java.io.ByteArrayInputStream(new byte[]{1,2,3,4}), 1); value.updateRow();
            assertEquals("\u0001", value.getString(2));
            }
        }
    }

    @Test
    void updateBinaryStream49122() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varbinary(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateBinaryStream(2, new java.io.ByteArrayInputStream(new byte[]{1,2,3,4}), 1); value.updateRow();
            assertEquals("\u0001", value.getString(2));
            }
        }
    }

    @Test
    void updateCharacterStream49123() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateCharacterStream(2, new java.io.StringReader("sample"), 1); value.updateRow();
            assertEquals("s", value.getString(2));
            }
        }
    }

    @Test
    void updateObject49125() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateObject(2, "ab"); value.updateRow();
            assertEquals("ab", value.getString(2));
            }
        }
    }

    @Test
    void updateNull49126() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateNull("VAL"); value.updateRow();
            assertNull(value.getString(2));
            }
        }
    }

    @Test
    void updateBoolean49127() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateBoolean("VAL", true); value.updateRow();
            assertEquals("TRUE", value.getString(2));
            }
        }
    }

    @Test
    void updateByte49128() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateByte("VAL", (byte) 2); value.updateRow();
            assertEquals("2", value.getString(2));
            }
        }
    }

    @Test
    void updateShort49129() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateShort("VAL", (short) 2); value.updateRow();
            assertEquals("2", value.getString(2));
            }
        }
    }

    @Test
    void updateInt49130() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateInt("VAL", 1); value.updateRow();
            assertEquals("1", value.getString(2));
            }
        }
    }

    @Test
    void updateLong49131() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateLong("VAL", 2L); value.updateRow();
            assertEquals("2", value.getString(2));
            }
        }
    }

    @Test
    void updateFloat49132() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateFloat("VAL", 2.5f); value.updateRow();
            assertEquals("2.5", value.getString(2));
            }
        }
    }

    @Test
    void updateDouble49133() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateDouble("VAL", 2.5d); value.updateRow();
            assertEquals("2.5", value.getString(2));
            }
        }
    }

    @Test
    void updateBigDecimal49134() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateBigDecimal("VAL", java.math.BigDecimal.TEN); value.updateRow();
            assertEquals("10", value.getString(2));
            }
        }
    }

    @Test
    void updateBytes49136() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varbinary(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateBytes("VAL", new byte[]{(byte) 2, (byte) 2, (byte) 2}); value.updateRow();
            assertEquals("\u0002\u0002\u0002", value.getString(2));
            }
        }
    }

    @Test
    void updateDate49137() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateDate("VAL", java.sql.Date.valueOf("2024-02-29")); value.updateRow();
            assertEquals("2024-02-29", value.getString(2));
            }
        }
    }

    @Test
    void updateTime49138() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateTime("VAL", java.sql.Time.valueOf("12:34:56")); value.updateRow();
            assertEquals("12:34:56", value.getString(2));
            }
        }
    }

    @Test
    void updateTimestamp49139() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateTimestamp("VAL", java.sql.Timestamp.valueOf("2024-02-29 12:34:56")); value.updateRow();
            assertEquals("2024-02-29 12:34:56", value.getString(2));
            }
        }
    }

    @Test
    void updateAsciiStream49140() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateAsciiStream("VAL", new java.io.ByteArrayInputStream(new byte[]{1,2,3,4}), 1); value.updateRow();
            assertEquals("\u0001", value.getString(2));
            }
        }
    }

    @Test
    void updateBinaryStream49141() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varbinary(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateBinaryStream("VAL", new java.io.ByteArrayInputStream(new byte[]{1,2,3,4}), 1); value.updateRow();
            assertEquals("\u0001", value.getString(2));
            }
        }
    }

    @Test
    void updateCharacterStream49142() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateCharacterStream("VAL", new java.io.StringReader("sample"), 1); value.updateRow();
            assertEquals("s", value.getString(2));
            }
        }
    }

    @Test
    void updateObject49144() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateObject("VAL", "ab"); value.updateRow();
            assertEquals("ab", value.getString(2));
            }
        }
    }

    @Test
    void updateRef49171() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            assertEquals("HYC00", assertThrows(java.sql.SQLException.class, () -> { value.updateRef(2, (Ref) null); value.updateRow(); }).getSQLState());
            }
        }
    }

    @Test
    void updateRef49172() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            assertEquals("HYC00", assertThrows(java.sql.SQLException.class, () -> { value.updateRef("VAL", (Ref) null); value.updateRow(); }).getSQLState());
            }
        }
    }

    @Test
    void updateBlob49173() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varbinary(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateBlob(2, db.createBlob()); value.updateRow();
            assertEquals("", value.getString(2));
            }
        }
    }

    @Test
    void updateBlob49174() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varbinary(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateBlob("VAL", db.createBlob()); value.updateRow();
            assertEquals("", value.getString(2));
            }
        }
    }

    @Test
    void updateClob49175() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateClob(2, db.createClob()); value.updateRow();
            assertEquals("", value.getString(2));
            }
        }
    }

    @Test
    void updateClob49176() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateClob("VAL", db.createClob()); value.updateRow();
            assertEquals("", value.getString(2));
            }
        }
    }

    @Test
    void updateArray49177() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateArray(2, db.createArrayOf("INTEGER", new Object[]{1, 2})); value.updateRow();
            assertEquals("[1, 2]", value.getString(2));
            }
        }
    }

    @Test
    void updateArray49178() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateArray("VAL", db.createArrayOf("INTEGER", new Object[]{1, 2})); value.updateRow();
            assertEquals("[1, 2]", value.getString(2));
            }
        }
    }

    @Test
    void updateRowId49181() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            assertEquals("HYC00", assertThrows(java.sql.SQLException.class, () -> { value.updateRowId(2, (RowId) null); value.updateRow(); }).getSQLState());
            }
        }
    }

    @Test
    void updateRowId49182() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            assertEquals("HYC00", assertThrows(java.sql.SQLException.class, () -> { value.updateRowId("VAL", (RowId) null); value.updateRow(); }).getSQLState());
            }
        }
    }

    @Test
    void updateNString49185() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateNString(2, "ab"); value.updateRow();
            assertEquals("ab", value.getString(2));
            }
        }
    }

    @Test
    void updateNString49186() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateNString("VAL", "ab"); value.updateRow();
            assertEquals("ab", value.getString(2));
            }
        }
    }

    @Test
    void updateNClob49187() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateNClob(2, db.createNClob()); value.updateRow();
            assertEquals("", value.getString(2));
            }
        }
    }

    @Test
    void updateNClob49188() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateNClob("VAL", db.createNClob()); value.updateRow();
            assertEquals("", value.getString(2));
            }
        }
    }

    @Test
    void updateSQLXML49193() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateSQLXML(2, db.createSQLXML()); value.updateRow();
            assertEquals("", value.getString(2));
            }
        }
    }

    @Test
    void updateSQLXML49194() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateSQLXML("VAL", db.createSQLXML()); value.updateRow();
            assertEquals("", value.getString(2));
            }
        }
    }

    @Test
    void updateNCharacterStream49199() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateNCharacterStream(2, new java.io.StringReader("sample"), 2L); value.updateRow();
            assertEquals("sa", value.getString(2));
            }
        }
    }

    @Test
    void updateNCharacterStream49200() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateNCharacterStream("VAL", new java.io.StringReader("sample"), 2L); value.updateRow();
            assertEquals("sa", value.getString(2));
            }
        }
    }

    @Test
    void updateAsciiStream49201() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateAsciiStream(2, new java.io.ByteArrayInputStream(new byte[]{1,2,3,4}), 2L); value.updateRow();
            assertEquals("\u0001\u0002", value.getString(2));
            }
        }
    }

    @Test
    void updateBinaryStream49202() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varbinary(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateBinaryStream(2, new java.io.ByteArrayInputStream(new byte[]{1,2,3,4}), 2L); value.updateRow();
            assertEquals("\u0001\u0002", value.getString(2));
            }
        }
    }

    @Test
    void updateCharacterStream49203() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateCharacterStream(2, new java.io.StringReader("sample"), 2L); value.updateRow();
            assertEquals("sa", value.getString(2));
            }
        }
    }

    @Test
    void updateAsciiStream49204() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateAsciiStream("VAL", new java.io.ByteArrayInputStream(new byte[]{1,2,3,4}), 2L); value.updateRow();
            assertEquals("\u0001\u0002", value.getString(2));
            }
        }
    }

    @Test
    void updateBinaryStream49205() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varbinary(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateBinaryStream("VAL", new java.io.ByteArrayInputStream(new byte[]{1,2,3,4}), 2L); value.updateRow();
            assertEquals("\u0001\u0002", value.getString(2));
            }
        }
    }

    @Test
    void updateCharacterStream49206() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateCharacterStream("VAL", new java.io.StringReader("sample"), 2L); value.updateRow();
            assertEquals("sa", value.getString(2));
            }
        }
    }

    @Test
    void updateBlob49207() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varbinary(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateBlob(2, new java.io.ByteArrayInputStream(new byte[]{1,2,3,4}), 2L); value.updateRow();
            assertEquals("\u0001\u0002", value.getString(2));
            }
        }
    }

    @Test
    void updateBlob49208() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varbinary(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateBlob("VAL", new java.io.ByteArrayInputStream(new byte[]{1,2,3,4}), 2L); value.updateRow();
            assertEquals("\u0001\u0002", value.getString(2));
            }
        }
    }

    @Test
    void updateClob49209() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateClob(2, new java.io.StringReader("sample"), 2L); value.updateRow();
            assertEquals("sa", value.getString(2));
            }
        }
    }

    @Test
    void updateClob49210() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateClob("VAL", new java.io.StringReader("sample"), 2L); value.updateRow();
            assertEquals("sa", value.getString(2));
            }
        }
    }

    @Test
    void updateNClob49211() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateNClob(2, new java.io.StringReader("sample"), 2L); value.updateRow();
            assertEquals("sa", value.getString(2));
            }
        }
    }

    @Test
    void updateNClob49212() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateNClob("VAL", new java.io.StringReader("sample"), 2L); value.updateRow();
            assertEquals("sa", value.getString(2));
            }
        }
    }

    @Test
    void updateNCharacterStream49213() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateNCharacterStream(2, new java.io.StringReader("sample")); value.updateRow();
            assertEquals("sample", value.getString(2));
            }
        }
    }

    @Test
    void updateNCharacterStream49214() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateNCharacterStream("VAL", new java.io.StringReader("sample")); value.updateRow();
            assertEquals("sample", value.getString(2));
            }
        }
    }

    @Test
    void updateAsciiStream49215() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateAsciiStream(2, new java.io.ByteArrayInputStream(new byte[]{1,2,3,4})); value.updateRow();
            assertEquals("\u0001\u0002\u0003\u0004", value.getString(2));
            }
        }
    }

    @Test
    void updateBinaryStream49216() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varbinary(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateBinaryStream(2, new java.io.ByteArrayInputStream(new byte[]{1,2,3,4})); value.updateRow();
            assertEquals("\u0001\u0002\u0003\u0004", value.getString(2));
            }
        }
    }

    @Test
    void updateCharacterStream49217() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateCharacterStream(2, new java.io.StringReader("sample")); value.updateRow();
            assertEquals("sample", value.getString(2));
            }
        }
    }

    @Test
    void updateAsciiStream49218() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateAsciiStream("VAL", new java.io.ByteArrayInputStream(new byte[]{1,2,3,4})); value.updateRow();
            assertEquals("\u0001\u0002\u0003\u0004", value.getString(2));
            }
        }
    }

    @Test
    void updateBinaryStream49219() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varbinary(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateBinaryStream("VAL", new java.io.ByteArrayInputStream(new byte[]{1,2,3,4})); value.updateRow();
            assertEquals("\u0001\u0002\u0003\u0004", value.getString(2));
            }
        }
    }

    @Test
    void updateCharacterStream49220() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateCharacterStream("VAL", new java.io.StringReader("sample")); value.updateRow();
            assertEquals("sample", value.getString(2));
            }
        }
    }

    @Test
    void updateBlob49221() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varbinary(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateBlob(2, new java.io.ByteArrayInputStream(new byte[]{1,2,3,4})); value.updateRow();
            assertEquals("\u0001\u0002\u0003\u0004", value.getString(2));
            }
        }
    }

    @Test
    void updateBlob49222() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varbinary(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateBlob("VAL", new java.io.ByteArrayInputStream(new byte[]{1,2,3,4})); value.updateRow();
            assertEquals("\u0001\u0002\u0003\u0004", value.getString(2));
            }
        }
    }

    @Test
    void updateClob49223() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateClob(2, new java.io.StringReader("sample")); value.updateRow();
            assertEquals("sample", value.getString(2));
            }
        }
    }

    @Test
    void updateClob49224() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateClob("VAL", new java.io.StringReader("sample")); value.updateRow();
            assertEquals("sample", value.getString(2));
            }
        }
    }

    @Test
    void updateNClob49225() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateNClob(2, new java.io.StringReader("sample")); value.updateRow();
            assertEquals("sample", value.getString(2));
            }
        }
    }

    @Test
    void updateNClob49226() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateNClob("VAL", new java.io.StringReader("sample")); value.updateRow();
            assertEquals("sample", value.getString(2));
            }
        }
    }

    @Test
    void updateObject49229() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateObject(2, "ab", JDBCType.VARCHAR, 1); value.updateRow();
            assertEquals("ab", value.getString(2));
            }
        }
    }

    @Test
    void updateObject49230() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateObject("VAL", "ab", JDBCType.VARCHAR, 1); value.updateRow();
            assertEquals("ab", value.getString(2));
            }
        }
    }

    @Test
    void updateObject49231() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateObject(2, "ab", JDBCType.VARCHAR); value.updateRow();
            assertEquals("ab", value.getString(2));
            }
        }
    }

    @Test
    void updateObject49232() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_UPDATABLE)) {
            stmt.execute("create table sample(id int primary key, val varchar(40))");
            stmt.execute("insert into sample values(1, 'old')");
            try (ResultSet value = stmt.executeQuery("select * from sample")) {
                assertTrue(value.next());
            value.updateObject("VAL", "ab", JDBCType.VARCHAR); value.updateRow();
            assertEquals("ab", value.getString(2));
            }
        }
    }

    @Test
    void setMaxFieldSize49513() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement value = db.createStatement()) {
            value.setMaxFieldSize(1);
            assertEquals(0, value.getMaxFieldSize());
        }
    }

    @Test
    void setMaxRows49515() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement value = db.createStatement()) {
            value.setMaxRows(1);
            assertEquals(1, value.getMaxRows());
        }
    }

    @Test
    void setQueryTimeout49518() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement value = db.createStatement()) {
            value.setQueryTimeout(1);
            assertEquals(1, value.getQueryTimeout());
        }
    }

    @Test
    void setFetchDirection49527() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement value = db.createStatement()) {
            value.setFetchDirection(1);
            assertEquals(1000, value.getFetchDirection());
        }
    }

    @Test
    void setFetchSize49529() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement value = db.createStatement()) {
            value.setFetchSize(1);
            assertEquals(1, value.getFetchSize());
        }
    }

    @Test
    void setPoolable49547() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement value = db.createStatement()) {
            value.setPoolable(true);
            assertEquals(false, value.isPoolable());
        }
    }

    @Test
    void setLargeMaxRows49552() throws Exception {
        try (Connection db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement value = db.createStatement()) {
            value.setLargeMaxRows(2L);
            assertEquals(2L, value.getLargeMaxRows());
        }
    }
}
