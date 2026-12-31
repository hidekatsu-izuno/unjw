// SPDX-License-Identifier: Apache-2.0
package others;

import java.sql.*;
import javax.sql.*;
import org.h2.jdbcx.JdbcDataSource;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class ShardedConnectionTest {
    // H2 lacks JDBC builder support. Route each pair of numeric keys to its own in-memory database.
    record Key(int number) implements ShardingKey {}

    static class Keys implements ShardingKeyBuilder {
        private Integer number;
        public ShardingKeyBuilder subkey(Object value, SQLType type) {
            if (type != JDBCType.INTEGER || !(value instanceof Integer n) || n < 0)
                throw new IllegalArgumentException("Expected a nonnegative integer");
            number = n;
            return this;
        }
        public ShardingKey build() throws SQLException {
            if (number == null) throw new SQLException("Missing key");
            return new Key(number);
        }
    }

    abstract static class Route<B> {
        private String user, password;
        private ShardingKey region, tenant;
        abstract B self();
        public B user(String name) { user = name; return self(); }
        public B password(String value) { password = value; return self(); }
        public B shardingKey(ShardingKey id) { tenant = id; return self(); }
        public B superShardingKey(ShardingKey id) { region = id; return self(); }
        JdbcDataSource source() throws SQLException {
            if (!(region instanceof Key r) || !(tenant instanceof Key t)) throw new SQLException("Incomplete route");
            var db = new JdbcDataSource();
            db.setURL("jdbc:h2:mem:route_" + r.number + "_" + t.number);
            db.setUser(user);
            db.setPassword(password);
            return db;
        }
    }
    static class Direct extends Route<Direct> implements ConnectionBuilder {
        Direct self() { return this; }
        public Connection build() throws SQLException { return source().getConnection(); }
    }
    static class Pooled extends Route<Pooled> implements PooledConnectionBuilder {
        Pooled self() { return this; }
        public PooledConnection build() throws SQLException { return source().getPooledConnection(); }
    }
    static class Distributed extends Route<Distributed> implements XAConnectionBuilder {
        Distributed self() { return this; }
        public XAConnection build() throws SQLException { return source().getXAConnection(); }
    }

    private void check(Connection db, int expected) throws SQLException {
        try (db; var sql = db.createStatement(); var result = sql.executeQuery("SELECT id FROM selected")) {
            assertTrue(result.next());
            assertEquals(expected, result.getInt(1));
            assertEquals("ROUTER", db.getMetaData().getUserName());
        }
    }

    @Test void pooledAndXaBuildersSelectTheSameShardAsTheDirectBuilder() throws Exception {
        ShardingKeyBuilder keys = new Keys();
        assertThrows(SQLException.class, keys::build);
        assertThrows(IllegalArgumentException.class, () -> keys.subkey("7", JDBCType.VARCHAR));
        var region = InvocationEvidence.observed(ShardingKey.class, keys.subkey(2, JDBCType.INTEGER).build());
        var tenant = keys.subkey(7, JDBCType.INTEGER).build();
        var other = keys.subkey(8, JDBCType.INTEGER).build();
        ConnectionBuilder direct = new Direct();
        direct.user("router").password("local").superShardingKey(region);
        assertThrows(SQLException.class, direct::build);
        try (var first = direct.shardingKey(tenant).build();
             var second = direct.shardingKey(other).build();
             var a = first.createStatement(); var b = second.createStatement()) {
            a.execute("CREATE TABLE selected AS SELECT 7 AS id");
            b.execute("CREATE TABLE selected AS SELECT 8 AS id");
            PooledConnectionBuilder pooled = new Pooled();
            var pool = pooled.user("router").password("local").shardingKey(tenant).superShardingKey(region).build();
            try {
                check(pool.getConnection(), 7);
            } finally {
                pool.close();
            }
            XAConnectionBuilder xa = new Distributed();
            var branch = xa.user("router").password("local").superShardingKey(region).shardingKey(other).build();
            try {
                assertNotNull(branch.getXAResource());
                check(branch.getConnection(), 8);
            } finally {
                branch.close();
            }
        }
    }
}
