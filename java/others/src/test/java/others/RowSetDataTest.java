// SPDX-License-Identifier: Apache-2.0
package others;

import java.net.URI;
import java.sql.*;
import java.util.List;
import javax.sql.RowSet;
import javax.sql.RowSetEvent;
import javax.sql.RowSetInternal;
import javax.sql.RowSetListener;
import javax.sql.rowset.*;
import javax.sql.rowset.spi.*;
import javax.sql.rowset.serial.SerialJavaObject;
import javax.sql.rowset.serial.SerialRef;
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
            rows.setQueryTimeout(9);
            assertEquals(3, rows.toCollection().size());
            assertNull(rows.getRowSetWarnings().getNextWarning());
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
                assertEquals(9, copy.getQueryTimeout());
                assertEquals(0, plain.getQueryTimeout());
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

    @Test
    void switchingToDataSourceClearsUrlAndParametersCanBeDiscarded() throws Exception {
        try (CachedRowSet rows = factory.createCachedRowSet()) {
            RowSet config = rows;
            config.setUrl("jdbc:h2:mem:");
            config.setDataSourceName("jdbc/orders");
            assertNull(config.getUrl());
            assertEquals("jdbc/orders", config.getDataSourceName());
            config.setPassword("sample");
            BaseRowSet base = (BaseRowSet) rows;
            assertEquals("sample", base.getPassword());
            base.setPassword(null);
            assertNull(config.getPassword());
            Blob binary = new javax.sql.rowset.serial.SerialBlob(new byte[]{4, 5});
            config.setBlob(1, binary);
            base.setBlob(2, binary);
            binary.free();
            for (Object parameter : base.getParams()) {
                assertArrayEquals(new byte[]{4, 5}, ((Blob) parameter).getBytes(1, 2));
            }
            assertEquals(2, base.getParams().length);
            config.clearParameters();
            assertEquals(0, base.getParams().length);
        }
    }

    @Test
    void listenerCanBeRemovedThroughEitherView() throws Exception {
        try (CachedRowSet rows = factory.createCachedRowSet()) {
            var events = new java.util.ArrayList<String>();
            RowSetListener listener = new RowSetListener() {
                public void cursorMoved(RowSetEvent e) { events.add("move"); }
                public void rowChanged(RowSetEvent e) { events.add("change"); }
                public void rowSetChanged(RowSetEvent e) {
                    assertSame(rows, e.getSource());
                    events.add("set");
                }
            };
            BaseRowSet base = (BaseRowSet) rows;
            base.addRowSetListener(listener);
            populate(rows, 1);
            assertEquals(List.of("set"), events);
            RowSet config = rows;
            config.removeRowSetListener(listener);
            assertTrue(rows.next());
            assertEquals(List.of("set"), events);
            config.addRowSetListener(listener);
            assertTrue(rows.next());
            base.removeRowSetListener(listener);
            assertTrue(rows.next());
            assertEquals(List.of("set", "move"), events);
        }
    }

    @Test void registryTracksTemporaryProviderUntilUnregistration() throws Exception {
        String id = "others.test.TemporarySyncProvider";
        SyncFactory.registerProvider(id);
        try {
            assertTrue(registered(id));
        } finally {
            SyncFactory.unregisterProvider(id);
        }
        assertFalse(registered(id));
    }

    private boolean registered(String id) throws SQLException {
        var providers = SyncFactory.getRegisteredProviders();
        while (providers.hasMoreElements()) {
            if (id.equals(providers.nextElement().getProviderID())) return true;
        }
        return false;
    }

    @Test void conflictResolverCanBeReplacedButCannotBeCleared() throws Exception {
        var first = new SyncProviderException().getSyncResolver();
        var second = new SyncProviderException().getSyncResolver();
        var failure = new SyncProviderException(first);
        assertSame(first, failure.getSyncResolver());
        failure.setSyncResolver(second);
        assertSame(second, failure.getSyncResolver());
        assertThrows(IllegalArgumentException.class, () -> failure.setSyncResolver(null));
        assertSame(second, failure.getSyncResolver());
        assertThrows(IllegalArgumentException.class, () -> new SyncProviderException((SyncResolver) null));
    }

    @Test void metadataInstalledThroughInternalInterfaceDrivesInsertion() throws Exception {
        try (var rows = factory.createCachedRowSet()) {
            var schema = new RowSetMetaDataImpl();
            schema.setColumnCount(1);
            schema.setColumnType(1, Types.INTEGER);
            schema.setColumnName(1, "ID");
            ((RowSetInternal) rows).setMetaData(schema);
            rows.moveToInsertRow();
            rows.updateInt("ID", 17);
            rows.insertRow();
            rows.moveToCurrentRow();
            rows.beforeFirst();
            assertTrue(rows.next());
            assertEquals(17, rows.getInt(1));
            Joinable join = rows;
            join.setMatchColumn(1);
            assertThrows(SQLException.class, () -> join.unsetMatchColumn(2));
            join.unsetMatchColumn(1);
            assertThrows(SQLException.class, join::getMatchColumnIndexes);
            join.setMatchColumn("ID");
            join.unsetMatchColumn("ID");
            assertThrows(SQLException.class, join::getMatchColumnNames);
        }
    }

    @Test void serialReferenceCloneReturnsTheStoredReferenceWithoutDereferencing() throws Exception {
        Ref ref = new Ref() {
            private Object value = 11;
            public String getBaseTypeName() { return "NUMBER"; }
            public Object getObject() { return value; }
            public Object getObject(java.util.Map<String, Class<?>> map) { return value; }
            public void setObject(Object next) { value = next; }
        };
        var wrapped = new SerialRef(ref);
        var copy = (SerialRef) wrapped.clone();
        assertNotSame(wrapped, copy);
        assertEquals("NUMBER", copy.getBaseTypeName());
        assertTrue(wrapped.equals(copy));
        assertEquals(wrapped.hashCode(), copy.hashCode());
        assertEquals(11, wrapped.getObject());
        // The JDK 25 clone retains the stored object without the live delegate.
        assertSame(ref, copy.getObject());
        assertEquals(11, ((Ref) copy.getObject()).getObject());
    }

    @Test void equalSerialObjectsCanBeUsedAsKeys() throws Exception {
        var original = new SerialJavaObject("item");
        var equivalent = new SerialJavaObject(new String("item"));
        assertEquals(original.hashCode(), equivalent.hashCode());
        assertTrue(java.util.Set.of(original).contains(equivalent));
    }

    @SuppressWarnings("deprecation")
    private static class Streams extends BaseRowSet {
        Streams() { super(); initParams(); }
        void bind() throws SQLException {
            binaryStream = new java.io.ByteArrayInputStream(new byte[]{-1, 0});
            asciiStream = new java.io.ByteArrayInputStream(new byte[]{65});
            unicodeStream = new java.io.ByteArrayInputStream(new byte[]{0, 66});
            charStream = new java.io.StringReader("東京");
            setBinaryStream(1, binaryStream, 2);
            setAsciiStream(2, asciiStream, 1);
            setUnicodeStream(3, unicodeStream, 2);
            setCharacterStream(4, charStream, 2);
        }
        void checkParameterTypes() throws SQLException {
            var parameters = getParams();
            assertEquals(4, parameters.length);
            assertArrayEquals(new Object[]{binaryStream, 2, BINARY_STREAM_PARAM}, (Object[]) parameters[0]);
            assertArrayEquals(new Object[]{asciiStream, 1, ASCII_STREAM_PARAM}, (Object[]) parameters[1]);
            assertArrayEquals(new Object[]{unicodeStream, 2, UNICODE_STREAM_PARAM}, (Object[]) parameters[2]);
            assertArrayEquals(new Object[]{charStream, 2}, (Object[]) parameters[3]);
        }
        void checkUnsupportedEvents() {
            assertThrows(SQLException.class, this::notifyRowChanged);
            assertThrows(SQLException.class, this::notifyRowSetChanged);
        }
    }

    @Test void streamBindingsKeepTheirKindAndLengthAndRequireARowSetForEvents() throws Exception {
        var streams = new Streams();
        streams.bind();
        streams.checkParameterTypes();
        streams.clearParameters();
        assertEquals(0, streams.getParams().length);
        streams.checkUnsupportedEvents();
    }

    @Test void updatesAndCursorMovesAreDeliveredOnlyToTheSubscribedObserver() throws Exception {
        try (var rows = factory.createCachedRowSet()) {
            var calls = new java.util.ArrayList<String>();
            RowSetListener listener = (RowSetListener) java.lang.reflect.Proxy.newProxyInstance(
                    getClass().getClassLoader(), new Class<?>[]{RowSetListener.class}, (proxy, method, args) -> {
                        if (method.getName().equals("equals")) return proxy == args[0];
                        assertSame(rows, ((RowSetEvent) args[0]).getSource());
                        calls.add(method.getName());
                        InvocationEvidence.record(method);
                        return null;
                    });
            rows.addRowSetListener(listener);
            populate(rows, 1);
            assertTrue(rows.next());
            rows.updateLong(1, 42);
            rows.updateRow();
            assertEquals(42, rows.getLong(1));
            rows.removeRowSetListener(listener);
            rows.next();
            assertEquals(List.of("rowSetChanged", "cursorMoved", "rowChanged"), calls);
        }
    }
}
