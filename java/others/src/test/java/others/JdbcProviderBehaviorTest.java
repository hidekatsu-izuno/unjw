// SPDX-License-Identifier: Apache-2.0
package others;

import java.sql.*;
import java.util.*;
import javax.sql.CommonDataSource;
import javax.sql.RowSetInternal;
import javax.sql.rowset.*;
import javax.sql.rowset.serial.*;
import org.h2.jdbcx.JdbcDataSource;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class JdbcProviderBehaviorTest {
    @Test void connectionSettingsDoNotSwitchCatalogAndUnsupportedShardingLeavesItUsable() throws Exception {
        String url = "jdbc:h2:mem:settings";
        Driver driver = DriverManager.getDriver(url);
        assertTrue(driver.jdbcCompliant());
        assertNull(driver.getParentLogger());
        CommonDataSource source = new JdbcDataSource();
        assertNull(source.getParentLogger());
        try (Connection db = DriverManager.getConnection(url)) {
            String catalog = db.getCatalog();
            db.setCatalog("somewhere_else");
            assertEquals(catalog, db.getCatalog());
            db.setReadOnly(true);
            assertFalse(db.isReadOnly()); // H2 ignores the JDBC read-only hint.
            db.setTypeMap(Map.of());
            assertThrows(SQLFeatureNotSupportedException.class, () -> db.setTypeMap(Map.of("x", String.class)));
            ShardingKey key = new ShardingKey() {};
            assertThrows(SQLFeatureNotSupportedException.class, () -> db.setShardingKey(key));
            assertThrows(SQLFeatureNotSupportedException.class, () -> db.setShardingKey(key, key));
            assertThrows(SQLFeatureNotSupportedException.class, () -> db.setShardingKeyIfValid(key, 1));
            assertThrows(SQLFeatureNotSupportedException.class, () -> db.setShardingKeyIfValid(key, key, 1));
            assertTrue(db.isValid(1));
        }
    }

    @Test void clientInfoBelongsToOneConnectionAndIsCopiedOnRead() throws Exception {
        String url = "jdbc:h2:mem:client_settings;MODE=MySQL";
        try (Connection first = DriverManager.getConnection(url);
             Connection second = DriverManager.getConnection(url)) {
            first.setClientInfo("theme", "red");
            assertEquals("red", first.getClientInfo("theme"));
            assertNull(second.getClientInfo("theme"));
            Properties update = new Properties();
            update.setProperty("theme", "blue");
            first.setClientInfo(update);
            first.getClientInfo().setProperty("theme", "green");
            assertEquals("blue", first.getClientInfo("theme"));
        }
    }

    @Test void unsupportedUrlReadsDoNotChangeResultCursor() throws Exception {
        try (var db = DriverManager.getConnection("jdbc:h2:mem:");
             Statement statement = db.createStatement()) {
            statement.cancel();
            statement.setCursorName("local");
            try (ResultSet rows = statement.executeQuery("SELECT 'text' AS label")) {
                assertTrue(rows.next());
                assertThrows(SQLFeatureNotSupportedException.class, rows::getCursorName);
                assertThrows(SQLFeatureNotSupportedException.class, () -> rows.getURL(1));
                assertThrows(SQLFeatureNotSupportedException.class, () -> rows.getURL("label"));
                assertEquals("text", rows.getString("label"));
            }
        }
    }

    @Test void connectedRowSetChangesAreVisibleOnlyAfterCommit() throws Exception {
        String url = "jdbc:h2:mem:rowset_commit";
        try (var db = DriverManager.getConnection(url);
             var query = db.createStatement();
             JdbcRowSet rows = RowSetProvider.newFactory().createJdbcRowSet()) {
            query.execute("CREATE TABLE entries(id INT PRIMARY KEY, amount INT)");
            query.execute("INSERT INTO entries VALUES(1, 5)");
            rows.setUrl(url);
            rows.setCommand("SELECT id, amount FROM entries");
            rows.setAutoCommit(false);
            rows.execute();
            assertNull(rows.getRowSetWarnings());
            assertTrue(rows.next());
            rows.updateInt(2, 7);
            rows.updateRow();
            try (var result = query.executeQuery("SELECT amount FROM entries")) {
                assertTrue(result.next());
                assertEquals(5, result.getInt(1));
            }
            rows.commit();
            rows.execute();
            assertTrue(rows.next());
            assertEquals(7, rows.getInt(2));
            rows.updateInt(2, 9);
            rows.updateRow();
            rows.rollback();
            try (var result = query.executeQuery("SELECT amount FROM entries")) {
                assertTrue(result.next());
                assertEquals(7, result.getInt(1));
            }
        }
    }

    @Test void detachedOriginalRetainsOldValuesWhileSharedViewSeesEdits() throws Exception {
        try (var db = DriverManager.getConnection("jdbc:h2:mem:");
             var statement = db.createStatement();
             var source = statement.executeQuery("SELECT 1 AS id, 'red' AS color");
             var rows = RowSetProvider.newFactory().createCachedRowSet()) {
            rows.populate(source);
            assertTrue(rows.next());
            RowSetInternal internal = (RowSetInternal) rows;
            rows.setInt(1, 8);
            assertArrayEquals(new Object[]{8}, internal.getParams());
            rows.updateString(2, "blue");
            rows.updateRow();
            try (var before = internal.getOriginalRow(); var initial = internal.getOriginal();
                 var shared = rows.createShared()) {
                assertTrue(before.next());
                assertTrue(initial.next());
                assertEquals("red", before.getString(2));
                assertEquals("red", initial.getString(2));
                assertTrue(shared.first());
                assertEquals("blue", shared.getString(2));
            }
        }
    }

    @Test void detachedLargeObjectSearchesHonorTheStartPosition() throws Exception {
        Blob bytes = new SerialBlob(new byte[]{1, 2, 1, 2});
        Clob text = new SerialClob("abab".toCharArray());
        assertEquals(3, bytes.position(new SerialBlob(new byte[]{1, 2}), 2));
        assertEquals(3, text.position(new SerialClob("ab".toCharArray()), 2));
        assertEquals(-1, text.position(new SerialClob("ab".toCharArray()), 4));
        var detached = new SerialClob("abc".toCharArray());
        assertThrows(SerialException.class, () -> detached.setAsciiStream(1));
        assertThrows(SerialException.class, () -> detached.setCharacterStream(1));
    }

    @Test void timestampComparisonPreservesSubMillisecondOrder() {
        Timestamp earlier = Timestamp.valueOf("2025-01-01 12:00:00.000000001");
        Timestamp later = Timestamp.valueOf("2025-01-01 12:00:00.000000002");
        assertEquals(earlier.getTime(), later.getTime());
        assertTrue(earlier.compareTo(later) < 0);
        assertTrue(later.compareTo(earlier) > 0);
    }
}
