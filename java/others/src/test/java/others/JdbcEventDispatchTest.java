// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import java.sql.*;
import java.util.*;
import java.util.concurrent.atomic.*;
import javax.sql.*;
import org.h2.jdbcx.JdbcDataSource;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class JdbcEventDispatchTest {
    @Test @SuppressWarnings("deprecation")
    void deregistrationRunsTheActionOnceAndWritesToTheSelectedLog() throws Exception {
        var oldStream = DriverManager.getLogStream();
        var oldWriter = DriverManager.getLogWriter();
        var bytes = new ByteArrayOutputStream();
        var driver = new org.h2.Driver();
        var calls = new AtomicInteger();
        DriverAction cleanup = calls::incrementAndGet;
        try (var log = new PrintStream(bytes)) {
            DriverManager.setLogStream(log);
            assertSame(log, DriverManager.getLogStream());
            DriverManager.registerDriver(driver, () -> {
                cleanup.deregister();
                DriverManager.println("removed test driver");
            });
            assertTrue(DriverManager.drivers().anyMatch(d -> d == driver));
            DriverManager.deregisterDriver(driver);
            DriverManager.deregisterDriver(driver);
            assertTrue(DriverManager.drivers().noneMatch(d -> d == driver));
            assertEquals(1, calls.get());
            assertEquals(1, bytes.toString().lines().filter("removed test driver"::equals).count());
        } finally {
            DriverManager.setLogStream(oldStream);
            DriverManager.setLogWriter(oldWriter);
            DriverManager.deregisterDriver(driver);
        }
    }

    @Test void h2IgnoresAbortAndRejectsCallableUrlWithoutConsumingTheResult() throws Exception {
        try (var db = DriverManager.getConnection("jdbc:h2:mem:")) {
            db.abort(task -> fail("H2 should not submit any work"));
            assertFalse(db.isClosed());
            try (CallableStatement call = db.prepareCall("{? = call ABS(-17)}")) {
                call.registerOutParameter(1, Types.INTEGER);
                call.execute();
                assertThrows(SQLFeatureNotSupportedException.class, () -> call.getURL(1));
                assertEquals(17, call.getInt(1));
            }
        }
    }

    static class Events implements StatementEventListener, ConnectionEventListener {
        final List<String> trace = new ArrayList<>();
        public void statementClosed(StatementEvent e) { trace.add("statement closed"); }
        public void statementErrorOccurred(StatementEvent e) { trace.add("statement:" + e.getSQLException().getSQLState()); }
        public void connectionClosed(ConnectionEvent e) { trace.add("returned"); }
        public void connectionErrorOccurred(ConnectionEvent e) { trace.add("connection:" + e.getSQLException().getSQLState()); }
    }

    @Test void failedStatementAndClosedConnectionReachTheirRespectiveListeners() throws Exception {
        var source = new JdbcDataSource();
        source.setURL("jdbc:h2:mem:");
        PooledConnection pool = source.getPooledConnection();
        var events = new Events();
        StatementEventListener statements = events;
        ConnectionEventListener connections = events;
        var relay = new ConnectionEventListener() {
            public void connectionClosed(ConnectionEvent event) {
                assertSame(pool, event.getSource());
                connections.connectionClosed(event);
            }
            public void connectionErrorOccurred(ConnectionEvent event) {
                assertSame(pool, event.getSource());
                connections.connectionErrorOccurred(event);
            }
        };
        try {
            pool.addConnectionEventListener(relay);
            assertThrows(UnsupportedOperationException.class, () -> pool.addStatementEventListener(statements));
            assertThrows(UnsupportedOperationException.class, () -> pool.removeStatementEventListener(statements));
            // H2 has no statement listener support. Forward the observed outcomes explicitly.
            var db = pool.getConnection();
            try (db) {
                var query = db.prepareStatement("select 10 / ?");
                try (query) {
                    query.setInt(1, 0);
                    var failure = assertThrows(SQLException.class, query::executeQuery);
                    statements.statementErrorOccurred(new StatementEvent(pool, query, failure));
                    query.setInt(1, 2);
                    try (var result = query.executeQuery()) {
                        assertTrue(result.next());
                        assertEquals(5, result.getInt(1));
                    }
                }
                assertTrue(query.isClosed());
                statements.statementClosed(new StatementEvent(pool, query));
            }
            assertEquals(List.of("statement:22012", "statement closed", "returned"), events.trace);
            var closed = assertThrows(SQLException.class, db::createStatement);
            relay.connectionErrorOccurred(new ConnectionEvent(pool, closed));
            assertEquals("connection:" + closed.getSQLState(), events.trace.getLast());
        } finally {
            pool.removeConnectionEventListener(relay);
            pool.close();
        }
    }
}
