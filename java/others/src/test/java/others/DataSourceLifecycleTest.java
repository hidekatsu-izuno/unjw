// SPDX-License-Identifier: Apache-2.0

package others;

import java.io.PrintWriter;
import java.io.StringWriter;
import java.sql.*;
import java.util.ArrayList;
import java.util.List;
import javax.sql.*;
import javax.transaction.xa.*;
import org.h2.jdbcx.JdbcDataSource;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class DataSourceLifecycleTest {
    private static JdbcDataSource source() {
        var source = new JdbcDataSource();
        source.setURL("jdbc:h2:mem:");
        source.setUser("sa");
        source.setPassword("");
        return source;
    }

    private static void checkConnection(Connection connection) throws SQLException {
        try (connection; Statement statement = connection.createStatement();
                ResultSet result = statement.executeQuery("select 42")) {
            assertTrue(result.next());
            assertEquals(42, result.getInt(1));
            assertFalse(result.next());
        }
        assertTrue(connection.isClosed());
    }

    @Test
    void dataSourceViewsShareConfiguration() throws SQLException {
        CommonDataSource common = source();
        DataSource plain = (DataSource) common;
        XADataSource xa = (XADataSource) common;
        ConnectionPoolDataSource pool = (ConnectionPoolDataSource) common;
        PrintWriter writer = new PrintWriter(new StringWriter());
        common.setLogWriter(writer);
        common.setLoginTimeout(2);
        assertSame(writer, plain.getLogWriter());
        assertEquals(2, plain.getLoginTimeout());
        plain.setLogWriter(null);
        plain.setLoginTimeout(3);
        assertNull(pool.getLogWriter());
        assertEquals(3, pool.getLoginTimeout());
        pool.setLogWriter(writer);
        pool.setLoginTimeout(4);
        assertSame(writer, xa.getLogWriter());
        assertEquals(4, xa.getLoginTimeout());
        xa.setLogWriter(null);
        xa.setLoginTimeout(5);
        assertNull(common.getLogWriter());
        assertEquals(5, common.getLoginTimeout());
        assertThrows(SQLFeatureNotSupportedException.class, common::createShardingKeyBuilder);
        assertThrows(SQLFeatureNotSupportedException.class, plain::createConnectionBuilder);
        assertThrows(SQLFeatureNotSupportedException.class, pool::createPooledConnectionBuilder);
        assertThrows(SQLFeatureNotSupportedException.class, xa::createXAConnectionBuilder);
        checkConnection(plain.getConnection());
        checkConnection(plain.getConnection("sa", ""));
    }

    @Test
    void pooledConnectionSignalsOnlyRegisteredListeners() throws SQLException {
        ConnectionPoolDataSource data = source();
        PooledConnection pool = data.getPooledConnection();
        List<ConnectionEvent> closed = new ArrayList<>();
        ConnectionEventListener listener = new ConnectionEventListener() {
            public void connectionClosed(ConnectionEvent event) { closed.add(event); }
            public void connectionErrorOccurred(ConnectionEvent event) { fail(event.getSQLException()); }
        };
        try {
            pool.addConnectionEventListener(listener);
            checkConnection(pool.getConnection());
            assertEquals(1, closed.size());
            assertSame(pool, closed.getFirst().getSource());
            assertNull(closed.getFirst().getSQLException());
            pool.removeConnectionEventListener(listener);
            checkConnection(pool.getConnection());
            assertEquals(1, closed.size());
        } finally {
            pool.close();
        }
        PooledConnection second = data.getPooledConnection("sa", "");
        try {
            checkConnection(second.getConnection());
        } finally {
            second.close();
        }
    }

    @Test
    void eventsRetainTheStatementAndOriginalException() throws SQLException {
        PooledConnection pool = source().getPooledConnection();
        try (var connection = pool.getConnection(); var statement = connection.prepareStatement("select 1")) {
            SQLException failure = new SQLException("sample", "42000");
            assertNull(new ConnectionEvent(pool).getSQLException());
            assertSame(failure, new ConnectionEvent(pool, failure).getSQLException());
            StatementEvent ok = new StatementEvent(pool, statement);
            assertSame(pool, ok.getSource());
            assertSame(statement, ok.getStatement());
            assertNull(ok.getSQLException());
            StatementEvent failed = new StatementEvent(pool, statement, failure);
            assertSame(statement, failed.getStatement());
            assertSame(failure, failed.getSQLException());
        } finally {
            pool.close();
        }
    }

    private record Transaction(int branch) implements Xid {
        public int getFormatId() { return 1; }
        public byte[] getGlobalTransactionId() { return new byte[]{1, (byte) branch}; }
        public byte[] getBranchQualifier() { return new byte[]{(byte) branch}; }
    }

    @Test
    void xaRollbackAndCommitHaveDifferentVisibleResults() throws Exception {
        XADataSource data = source();
        XAConnection xa = data.getXAConnection();
        try (Connection connection = xa.getConnection(); Statement statement = connection.createStatement()) {
            XAResource manager = xa.getXAResource();
            assertTrue(manager.isSameRM(xa.getXAResource()));
            assertEquals(0, manager.getTransactionTimeout());
            assertFalse(manager.setTransactionTimeout(10));
            statement.execute("create table items(id integer)");
            Xid first = new Transaction(1);
            manager.start(first, XAResource.TMNOFLAGS);
            statement.executeUpdate("insert into items values (1)");
            manager.end(first, XAResource.TMSUCCESS);
            manager.rollback(first);
            Xid second = new Transaction(2);
            manager.start(second, XAResource.TMNOFLAGS);
            statement.executeUpdate("insert into items values (2)");
            manager.end(second, XAResource.TMSUCCESS);
            manager.commit(second, true);
            try (ResultSet result = statement.executeQuery("select id from items")) {
                assertTrue(result.next());
                assertEquals(2, result.getInt(1));
                assertFalse(result.next());
            }
            assertEquals(0, manager.recover(XAResource.TMSTARTRSCAN).length);
        } finally {
            xa.close();
        }
        XAConnection explicit = data.getXAConnection("sa", "");
        try {
            checkConnection(explicit.getConnection());
        } finally {
            explicit.close();
        }
    }

    @Test void preparedBranchCommitsOnceAndMismatchedBranchCannotPrepare() throws Exception {
        XAConnection xa = source().getXAConnection();
        try (var connection = xa.getConnection(); var statement = connection.createStatement()) {
            var manager = xa.getXAResource();
            statement.execute("create table batch(id integer)");
            var branch = new Transaction(3);
            manager.start(branch, XAResource.TMNOFLAGS);
            statement.executeUpdate("insert into batch values (7)");
            manager.end(branch, XAResource.TMSUCCESS);
            var error = assertThrows(XAException.class, () -> manager.prepare(new Transaction(4)));
            assertEquals(XAException.XAER_INVAL, error.errorCode);
            assertEquals(XAResource.XA_OK, manager.prepare(branch));
            manager.commit(branch, false);
            manager.forget(branch);
            try (var rows = statement.executeQuery("select id from batch")) {
                assertTrue(rows.next());
                assertEquals(7, rows.getInt(1));
                assertFalse(rows.next());
            }
        } finally {
            xa.close();
        }
    }
}
