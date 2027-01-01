import java.io.*;
import java.sql.*;
import javax.sql.rowset.*;
import javax.sql.rowset.spi.*;

// Guest side of a synchronous, test-only JDBC adapter. The host owns the
// actual database and supplies every update count and SQLState.
public class RowSetJdbcProbe {
    private final BufferedReader input = new BufferedReader(new InputStreamReader(System.in));

    String exchange(String request) throws SQLException {
        System.out.println(request);
        System.out.flush();
        try {
            String reply = input.readLine();
            if (reply == null) throw new AssertionError("host disconnected");
            if (reply.startsWith("!")) throw new SQLException(request, reply.substring(1));
            return reply;
        } catch (IOException e) {
            throw new AssertionError(e);
        }
    }

    RowSetMetaDataImpl columns;
    private Savepoint active;
    private boolean rolledBack;
    private int released;

    Object dispatch(Object receiver, String name, Object[] a) throws SQLException {
        switch (name) {
            case "getAutoCommit": return Boolean.valueOf(exchange(name));
            case "setAutoCommit": exchange(name + " " + a[0]); break;
            case "getMetaData": return Drivers.create(DatabaseMetaData.class, this);
            case "getSQLKeywords": return exchange(name);
            case "getIdentifierQuoteString": return exchange(name);
            case "prepareStatement":
                exchange(name + " " + a[0]);
                return Drivers.create(PreparedStatement.class, this);
            case "setObject":
                exchange((a[1] instanceof Integer ? "int " : "text ") + a[0] + " " + a[1]);
                break;
            case "setNull": exchange("null " + a[0] + " " + a[1]); break;
            case "executeQuery":
                String[] fields = exchange(name).split(" ", 3);
                CachedRowSet result = RowSetProvider.newFactory().createCachedRowSet();
                result.setMetaData(columns);
                result.moveToInsertRow();
                result.updateInt(1, Integer.parseInt(fields[0]));
                result.updateInt(2, Integer.parseInt(fields[1]));
                result.updateString(3, fields[2]);
                result.insertRow();
                result.moveToCurrentRow();
                result.beforeFirst();
                return result;
            case "executeUpdate": return Integer.valueOf(exchange(name));
            case "close":
                if (receiver instanceof Connection) throw new AssertionError("borrowed connection");
                exchange(name);
                break;
            case "setSavepoint":
                check(active == null);
                rolledBack = false;
                exchange(name);
                return active = new Savepoint() {
                    public int getSavepointId() { return 1; }
                    public String getSavepointName() { return "resolution"; }
                };
            case "releaseSavepoint":
                check(active != null && a[0] == active && rolledBack);
                active = null;
                released++;
                exchange(name);
                break;
            case "commit":
                check(active == null);
                exchange(name);
                break;
            case "rollback":
                if (a.length == 0) {
                    check(active == null);
                    exchange(name);
                } else {
                    check(active != null && a[0] == active && !rolledBack);
                    exchange("rollbackTo");
                    rolledBack = true;
                }
                break;
            default: throw new AssertionError(name);
        }
        return null;
    }

    static void check(boolean result) {
        if (!result) throw new AssertionError();
    }

    static void append(CachedRowSet rows, int id) throws SQLException {
        rows.afterLast();
        rows.moveToInsertRow();
        rows.updateInt(1, 1);
        rows.updateInt(2, id);
        rows.updateNull(3);
        rows.insertRow();
        rows.moveToCurrentRow();
    }

    static SyncResolver conflicts(CachedRowSet rows, Connection db) throws SQLException {
        try {
            rows.acceptChanges(db);
            throw new AssertionError("expected conflict");
        } catch (SyncProviderException e) {
            return e.getSyncResolver();
        }
    }

    public static void main(String[] args) throws Exception {
        RowSetJdbcProbe adapter = new RowSetJdbcProbe();
        Connection db = (Connection)Drivers.create(Connection.class, adapter);
        CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet();
        RowSetMetaDataImpl meta = new RowSetMetaDataImpl();
        meta.setColumnCount(3);
        for (int i = 1; i <= 3; i++) {
            meta.setColumnName(i, i == 1 ? "A" : i == 2 ? "B" : "item label");
            meta.setColumnType(i, i == 3 ? Types.VARCHAR : Types.INTEGER);
        }
        adapter.columns = meta;
        rows.setMetaData(meta);
        rows.setTableName("ITEMS");
        rows.setKeyColumns(new int[]{1, 2});
        for (int i = 1; i <= 3; i++) append(rows, i);
        rows.acceptChanges(db);
        adapter.exchange("concurrent");
        check(rows.first());
        rows.updateString(3, "first");
        rows.updateRow();
        check(rows.next());
        rows.updateString(3, "O'Brien");
        rows.updateRow();
        check(rows.next());
        rows.deleteRow();
        SyncResolver r = conflicts(rows, db);
        check(r.nextConflict() && r.getRow() == 1 && r.getStatus() == SyncResolver.UPDATE_ROW_CONFLICT);
        check("peer".equals(r.getConflictValue("item label")) && r.getConflictValue(1) == null);
        check(r.nextConflict() && r.getRow() == 3 && r.getStatus() == SyncResolver.DELETE_ROW_CONFLICT);
        check("peer".equals(r.getConflictValue(3)) && r.getConflictValue(2) == null);
        check(!r.nextConflict());
        adapter.exchange("restore");
        rows.acceptChanges(db);
        check(rows.size() == 2 && rows.first() && !rows.rowUpdated());
        append(rows, 2);
        r = conflicts(rows, db);
        check(r.nextConflict() && r.getRow() == 3 && r.getStatus() == SyncResolver.INSERT_ROW_CONFLICT);
        check(r.getConflictValue(1) == null && r.getConflictValue("b") == null);
        check(r.getConflictValue(3) == null && r.getConflictValue("item label") == null);
        try { r.setResolvedValue(2, 2); throw new AssertionError("resolved insert"); }
        catch (SQLException expected) {}
        check(!r.nextConflict());
        try { r.getConflictValue(1); throw new AssertionError("past last conflict"); }
        catch (SQLException expected) {}
        // A table without a key can contain indistinguishable rows. Both
        // update and delete must stop before the later, unambiguous write.
        adapter.exchange("no-key");
        CachedRowSet duplicates = RowSetProvider.newFactory().createCachedRowSet();
        duplicates.setMetaData(meta);
        duplicates.setTableName("ITEMS");
        append(duplicates, 1);
        append(duplicates, 1);
        append(duplicates, 2);
        duplicates.acceptChanges(db);
        check(duplicates.last());
        duplicates.updateString(3, "later");
        duplicates.updateRow();
        check(duplicates.first());
        duplicates.updateString(3, "ambiguous");
        duplicates.updateRow();
        r = conflicts(duplicates, db);
        check(r.nextConflict() && r.getRow() == 1 && r.getStatus() == SyncResolver.UPDATE_ROW_CONFLICT);
        check(!r.nextConflict());
        adapter.exchange("after-update");
        check(duplicates.first() && duplicates.rowUpdated());
        duplicates.refreshRow();
        duplicates.deleteRow();
        r = conflicts(duplicates, db);
        check(r.nextConflict() && r.getRow() == 1 && r.getStatus() == SyncResolver.DELETE_ROW_CONFLICT);
        check(!r.nextConflict());
        check(duplicates.last() && duplicates.rowUpdated() && "later".equals(duplicates.getString(3)));
        adapter.exchange("resolution");
        duplicates.restoreOriginal();
        duplicates.setKeyColumns(new int[]{1, 2});
        check(duplicates.last());
        duplicates.updateString(3, "resolved");
        duplicates.updateRow();
        r = conflicts(duplicates, db);
        check(r.nextConflict() && "peer".equals(r.getConflictValue(3)));
        for (String stage : new String[]{"stale", "duplicate"}) {
            adapter.exchange(stage);
            try { r.setResolvedValue(3, "resolved"); throw new AssertionError(stage); }
            catch (SQLException expected) {}
            check("peer".equals(r.getConflictValue(3)));
        }
        // Only the ambiguous update ran inside a borrowed transaction.
        // Release must be attempted even on drivers that invalidate the
        // savepoint when rolling back to it.
        check(adapter.active == null && adapter.released == 1);
        adapter.exchange("unique");
        r.setResolvedValue(3, "resolved");
        check(r.getConflictValue(3) == null);
        adapter.exchange("reserved");
        CachedRowSet reserved = RowSetProvider.newFactory().createCachedRowSet();
        meta.setColumnName(3, "from");
        reserved.setMetaData(meta);
        reserved.setTableName("order");
        append(reserved, 42);
        reserved.acceptChanges(db);
        adapter.exchange("done");
    }
}
