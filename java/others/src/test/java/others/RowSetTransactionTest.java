// SPDX-License-Identifier: Apache-2.0
package others;

import java.sql.*;
import java.util.*;
import javax.sql.*;
import javax.sql.rowset.*;
import javax.sql.rowset.spi.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class RowSetTransactionTest {
    private final RowSetFactory factory = RowSetProvider.newFactory();
    RowSetTransactionTest() throws SQLException {}

    private int amount(Connection db) throws SQLException {
        try (var statement = db.createStatement(); var result = statement.executeQuery("SELECT amount FROM orders")) {
            assertTrue(result.next());
            int value = result.getInt(1);
            assertFalse(result.next());
            return value;
        }
    }

    @Test void optimisticWriterRespectsCallerSavepointRollbackAndCommit() throws Exception {
        String url = "jdbc:h2:mem:rowset_writer";
        try (var db = DriverManager.getConnection(url); var observer = DriverManager.getConnection(url);
             var sql = db.createStatement(); var rows = factory.createCachedRowSet()) {
            sql.execute("CREATE TABLE orders(id INT PRIMARY KEY, amount INT)");
            sql.executeUpdate("INSERT INTO orders VALUES(1, 5)");
            db.setAutoCommit(false);
            rows.setCommand("SELECT id, amount FROM orders");
            rows.execute(db);
            rows.setTableName("ORDERS");
            rows.setKeyColumns(new int[]{1});
            var state = assertInstanceOf(RowSetInternal.class, rows);
            assertSame(db, state.getConnection());
            var baseline = db.setSavepoint();
            sql.executeUpdate("UPDATE orders SET amount=7");
            rows.rollback(baseline);
            assertEquals(5, amount(db));
            assertTrue(rows.first());
            rows.updateInt("AMOUNT", 20);
            rows.updateRow();

            RowSetWriter writer = rows.getSyncProvider().getRowSetWriter();
            var tx = assertInstanceOf(TransactionalWriter.class, writer);
            var point = db.setSavepoint();
            assertTrue(writer.writeData(state));
            assertEquals(20, amount(db));
            assertEquals(5, amount(observer));
            tx.rollback(point);
            assertEquals(5, amount(db));
            assertTrue(writer.writeData(state));
            tx.rollback();
            assertEquals(5, amount(db));
            assertTrue(writer.writeData(state));
            tx.commit();
            assertEquals(20, amount(observer));
            assertFalse(db.isClosed());
        }
    }

    @Test void connectedRowSetRollsBackOnlyTheChangesAfterTheSavepoint() throws Exception {
        String url = "jdbc:h2:mem:rowset_point";
        try (var db = DriverManager.getConnection(url); var sql = db.createStatement();
             JdbcRowSet rows = factory.createJdbcRowSet()) {
            sql.execute("CREATE TABLE orders(id INT PRIMARY KEY, amount INT)");
            sql.executeUpdate("INSERT INTO orders VALUES(1, 5)");
            rows.setUrl(url);
            rows.setCommand("SELECT id, amount FROM orders");
            rows.setAutoCommit(false);
            rows.execute();
            assertFalse(rows.getShowDeleted());
            rows.setShowDeleted(true);
            assertTrue(rows.getShowDeleted());
            assertTrue(rows.first());
            rows.updateInt(2, 10);
            rows.updateRow();
            var point = rows.getStatement().getConnection().setSavepoint();
            rows.updateInt(2, 12);
            rows.updateRow();
            rows.rollback(point);
            rows.commit();
            assertEquals(10, amount(db));
        }
    }

    @Test void providerReaderBindsParametersAndPopulationEventsRequireCompleteBatches() throws Exception {
        String url = "jdbc:h2:mem:batch_reader";
        try (var db = DriverManager.getConnection(url); var rows = factory.createCachedRowSet()) {
            rows.setUrl(url);
            rows.setUsername("");
            rows.setPassword("");
            rows.setCommand("SELECT X FROM SYSTEM_RANGE(1, 5) WHERE X > ? ORDER BY X");
            rows.setInt(1, 1);
            RowSetReader reader = rows.getSyncProvider().getRowSetReader();
            reader.readData((RowSetInternal) rows);
            assertEquals(List.of(2L, 3L, 4L, 5L), rows.toCollection(1));
            var events = new ArrayList<Object>();
            rows.addRowSetListener(new RowSetListener() {
                public void rowSetChanged(RowSetEvent e) { events.add(e.getSource()); }
                public void rowChanged(RowSetEvent e) { fail("unexpected row change"); }
                public void cursorMoved(RowSetEvent e) { fail("unexpected cursor move"); }
            });
            rows.setFetchSize(2);
            assertThrows(SQLException.class, () -> rows.setMaxRows(1));
            var event = new RowSetEvent(rows);
            assertThrows(SQLException.class, () -> rows.rowSetPopulated(event, 1));
            rows.rowSetPopulated(event, 3);
            assertTrue(events.isEmpty());
            rows.rowSetPopulated(event, 2);
            assertEquals(List.of(rows), events);
            // close() resets maxRows to zero before clearing the fetch size on JDK 25.
            rows.setFetchSize(0);
        }
    }

    @Test void resolverWithoutAConflictRejectsNamedUpdates() throws Exception {
        SyncResolver resolver = new SyncProviderException().getSyncResolver();
        assertThrows(SQLException.class, () -> resolver.setResolvedValue("amount", 7));
    }
}
