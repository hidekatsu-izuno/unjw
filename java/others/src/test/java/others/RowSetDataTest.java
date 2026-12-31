// SPDX-License-Identifier: Apache-2.0
package others;

import java.net.URI;
import java.sql.*;
import java.util.List;
import javax.sql.RowSet;
import javax.sql.rowset.*;
import javax.sql.rowset.serial.SerialDatalink;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class RowSetDataTest {
    private final RowSetFactory factory = RowSetProvider.newFactory();

    RowSetDataTest() throws SQLException {}

    private void populate(CachedRowSet rows, int first) throws SQLException {
        try (var db = DriverManager.getConnection("jdbc:h2:mem:");
             var stmt = db.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_READ_ONLY);
             var source = stmt.executeQuery("SELECT X AS ID FROM SYSTEM_RANGE(1, 4) ORDER BY X")) {
            rows.populate(source, first);
        }
    }

    @Test
    void copiesKeepDataAndSchemaAfterRelease() throws Exception {
        try (CachedRowSet rows = factory.createCachedRowSet()) {
            populate(rows, 2);
            rows.setKeyColumns(new int[]{1});
            assertEquals(3, rows.toCollection().size());
            assertNull(rows.getRowSetWarnings());
            try (var copy = rows.createCopy();
                 var schema = rows.createCopySchema();
                 var plain = rows.createCopyNoConstraints()) {
                rows.release();
                assertEquals(0, rows.size());
                assertEquals(List.of(2L, 3L, 4L), copy.toCollection(1));
                assertArrayEquals(new int[]{1}, copy.getKeyColumns());
                assertEquals(0, schema.size());
                assertEquals(Types.BIGINT, schema.getMetaData().getColumnType(1));
                assertEquals(3, plain.size());
                assertNull(plain.getKeyColumns());
            }
        }
    }

    @Test
    void filterCanBeRemovedWithoutLosingRows() throws Exception {
        try (FilteredRowSet rows = factory.createFilteredRowSet()) {
            populate(rows, 1);
            Predicate even = new Predicate() {
                public boolean evaluate(RowSet row) {
                    try {
                        return evaluate(row.getObject(1), 1);
                    } catch (SQLException e) {
                        throw new AssertionError(e);
                    }
                }
                public boolean evaluate(Object value, int column) {
                    return column != 1 || ((Number) value).longValue() % 2 == 0;
                }
                public boolean evaluate(Object value, String name) {
                    return !"ID".equals(name) || evaluate(value, 1);
                }
            };
            rows.setFilter(even);
            assertSame(even, rows.getFilter());
            assertFalse(rows.getFilter().evaluate(3, "ID"));
            assertTrue(rows.getFilter().evaluate(4, 1));
            assertTrue(rows.next());
            assertEquals(2, rows.getLong(1));
            assertTrue(rows.getFilter().evaluate(rows));
            assertTrue(rows.next());
            assertEquals(4, rows.getLong(1));
            assertFalse(rows.next());
            rows.setFilter(null);
            assertTrue(rows.first());
            assertEquals(1, rows.getLong(1));
        }
    }

    @Test
    void unsupportedJoinsLeaveInnerJoinSelected() throws Exception {
        try (JoinRowSet rows = factory.createJoinRowSet()) {
            assertFalse(rows.supportsCrossJoin());
            assertFalse(rows.supportsLeftOuterJoin());
            assertFalse(rows.supportsRightOuterJoin());
            assertFalse(rows.supportsFullJoin());
            rows.setJoinType(JoinRowSet.INNER_JOIN);
            for (int mode : new int[]{JoinRowSet.CROSS_JOIN, JoinRowSet.LEFT_OUTER_JOIN,
                    JoinRowSet.RIGHT_OUTER_JOIN, JoinRowSet.FULL_JOIN}) {
                assertThrows(SQLException.class, () -> rows.setJoinType(mode));
                assertEquals(JoinRowSet.INNER_JOIN, rows.getJoinType());
            }
        }
    }

    @Test
    void providerCanBeSelectedByName() throws Exception {
        var explicit = RowSetProvider.newFactory(factory.getClass().getName(), factory.getClass().getClassLoader());
        try (CachedRowSet rows = explicit.createCachedRowSet()) {
            var provider = rows.getSyncProvider();
            rows.setSyncProvider(provider.getProviderID());
            assertEquals(provider.getProviderID(), rows.getSyncProvider().getProviderID());
            assertFalse(provider.getVendor().isBlank());
            assertFalse(provider.getVersion().isBlank());
        }
    }

    @Test
    void datalinkPreservesEscapesAndFragment() throws Exception {
        var url = URI.create("file:/tmp/a%20b#part").toURL();
        var link = new SerialDatalink(url);
        var copy = (SerialDatalink) link.clone();
        assertNotSame(link, copy);
        assertTrue(link.equals(copy));
        assertEquals(link.hashCode(), copy.hashCode());
        assertEquals(url.toExternalForm(), copy.getDatalink().toExternalForm());
    }

    @Test
    void columnMappingRetainsOriginAndNumericProperties() throws Exception {
        var meta = new RowSetMetaDataImpl();
        meta.setColumnCount(1);
        meta.setColumnType(1, Types.INTEGER);
        meta.setColumnTypeName(1, "INT");
        meta.setColumnLabel(1, "Count");
        meta.setColumnDisplaySize(1, 11);
        meta.setSigned(1, true);
        meta.setSchemaName(1, "public");
        meta.setCatalogName(1, "orders");
        assertEquals("java.lang.Integer", meta.getColumnClassName(1));
        assertEquals("INT", meta.getColumnTypeName(1));
        assertEquals("Count", meta.getColumnLabel(1));
        assertEquals(11, meta.getColumnDisplaySize(1));
        assertTrue(meta.isSigned(1));
        assertEquals("public", meta.getSchemaName(1));
        assertEquals("orders", meta.getCatalogName(1));
        assertFalse(meta.isReadOnly(1));
        assertTrue(meta.isWritable(1));
        assertTrue(meta.isDefinitelyWritable(1));
    }
}
