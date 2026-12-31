// SPDX-License-Identifier: Apache-2.0

package others;

import java.sql.*;
import java.util.*;
import javax.sql.rowset.serial.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class JdbcLifecycleTest {
    private static final String URL = "jdbc:h2:mem:";

    @Test
    void driverAndDatabaseMetadataAgree() throws SQLException {
        Driver driver = DriverManager.getDriver(URL);
        assertTrue(DriverManager.drivers().anyMatch(d -> d == driver));
        assertTrue(driver.acceptsURL(URL));
        assertFalse(driver.acceptsURL("jdbc:missing:sample"));
        assertNull(driver.connect("jdbc:missing:sample", new Properties()));
        assertNotNull(driver.getPropertyInfo(URL, new Properties()));
        Connection connection = driver.connect(URL, new Properties());
        try {
            DatabaseMetaData metadata = connection.getMetaData();
            assertSame(connection, metadata.getConnection());
            assertEquals(URL, metadata.getURL());
            assertEquals(driver.getMajorVersion(), metadata.getDriverMajorVersion());
            assertEquals(driver.getMinorVersion(), metadata.getDriverMinorVersion());
            assertEquals(driver.getMajorVersion(), metadata.getDatabaseMajorVersion());
            assertEquals(driver.getMinorVersion(), metadata.getDatabaseMinorVersion());
            assertTrue(metadata.getDatabaseProductVersion().startsWith(driver.getMajorVersion() + "."));
            assertTrue(metadata.getDriverVersion().startsWith(driver.getMajorVersion() + "."));
            assertNotNull(metadata.getSystemFunctions());
            Wrapper wrapper = connection;
            assertTrue(wrapper.isWrapperFor(Connection.class));
            assertSame(connection, wrapper.unwrap(Connection.class));
            assertThrows(SQLException.class, () -> wrapper.unwrap(String.class));
        } finally {
            connection.close();
        }
        assertTrue(connection.isClosed());
    }

    @Test
    void preparedBatchesAndSavepointRollbackAffectOnlySelectedRows() throws Exception {
        try (Connection db = DriverManager.getConnection(URL);
             Statement statement = db.createStatement()) {
            assertSame(db, statement.getConnection());
            statement.setEscapeProcessing(true);
            statement.clearWarnings();
            db.clearWarnings();
            db.beginRequest();
            statement.execute("create table items(id integer primary key)");
            db.setAutoCommit(false);
            statement.addBatch("insert into items values (99)");
            statement.clearBatch();
            assertEquals(0, statement.executeBatch().length);
            try (PreparedStatement insert = db.prepareStatement("insert into items values (?)")) {
                insert.setInt(1, 1);
                insert.addBatch();
                insert.clearParameters();
                assertThrows(SQLException.class, insert::executeUpdate);
                insert.setInt(1, 2);
                insert.addBatch();
                assertArrayEquals(new int[]{1, 1}, insert.executeBatch());
            }
            Savepoint point = db.setSavepoint("two_rows");
            assertEquals("two_rows", point.getSavepointName());
            assertThrows(SQLException.class, point::getSavepointId);
            statement.executeUpdate("delete from items");
            db.rollback(point);
            db.commit();
            try (var query = db.prepareStatement("select id from items order by id")) {
                assertEquals(1, query.getMetaData().getColumnCount());
                Statement closer = query;
                closer.closeOnCompletion();
                try (var rows = query.executeQuery()) {
                    assertSame(query, rows.getStatement());
                    rows.setFetchDirection(ResultSet.FETCH_FORWARD);
                    rows.setFetchSize(2);
                    rows.clearWarnings();
                    assertTrue(rows.next());
                    assertEquals(1, rows.getInt(1));
                    assertTrue(rows.next());
                    assertEquals(2, rows.getInt(1));
                    assertFalse(rows.next());
                }
                assertTrue(query.isClosed());
            }
            db.endRequest();
        }
    }

    @Test
    void detachedArrayKeepsElementsAfterTheJdbcArrayIsReleased() throws Exception {
        try (Connection connection = DriverManager.getConnection(URL)) {
            Array original = connection.createArrayOf("INTEGER", new Object[]{1, 2, 3});
            SerialArray values = new SerialArray(original);
            original.free();
            assertThrows(SQLException.class, original::getArray);
            assertEquals(Types.INTEGER, values.getBaseType());
            assertEquals("INTEGER", values.getBaseTypeName());
            assertArrayEquals(new Object[]{1, 2, 3}, (Object[]) values.getArray(Map.of()));
            // OpenJDK 25 SerialArray uses the offset directly in System.arraycopy.
            assertArrayEquals(new Object[]{2, 3}, (Object[]) values.getArray(1, 2, Map.of()));
            assertInstanceOf(UnsupportedOperationException.class,
                    assertThrows(javax.sql.rowset.serial.SerialException.class, values::getResultSet).getCause());
            assertInstanceOf(UnsupportedOperationException.class,
                    assertThrows(javax.sql.rowset.serial.SerialException.class, () -> values.getResultSet(Map.of())).getCause());
            assertInstanceOf(UnsupportedOperationException.class,
                    assertThrows(javax.sql.rowset.serial.SerialException.class, () -> values.getResultSet(1, 1)).getCause());
            assertInstanceOf(UnsupportedOperationException.class,
                    assertThrows(javax.sql.rowset.serial.SerialException.class, () -> values.getResultSet(1, 1, Map.of())).getCause());
        }
    }

    @Test
    void serialCopiesOfLargeObjectsSurviveFreeAndSupportSearch() throws Exception {
        try (Connection connection = DriverManager.getConnection(URL)) {
            Blob binary = connection.createBlob();
            binary.setBytes(1, new byte[]{1, 2, 3, 4});
            SerialBlob detached = new SerialBlob(binary);
            binary.free();
            assertThrows(SQLException.class, binary::length);
            assertEquals(2, detached.position(new SerialBlob(new byte[]{2, 3}), 1));
            Blob blob = detached;
            blob.truncate(2);
            assertEquals(2, blob.length());
            Clob text = connection.createClob();
            text.setString(1, "ABCD");
            SerialClob copy = new SerialClob(text);
            text.free();
            assertThrows(SQLException.class, text::length);
            assertEquals(2, copy.position(new SerialClob("BC".toCharArray()), 1));
            Clob clob = copy;
            clob.truncate(3);
            assertEquals("ABC", clob.getSubString(1, 3));
        }
    }
}
