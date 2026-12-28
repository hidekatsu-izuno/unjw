import java.sql.*;
import javax.sql.rowset.*;

public class CoreLibraryRowSetProbe {
    boolean updated;
    boolean closed;

    Object dispatch(Object receiver, String name, Object[] args) throws SQLException {
        switch (name) {
            case "prepareStatement": return Drivers.create(PreparedStatement.class, this);
            case "getMetaData": return Drivers.create(DatabaseMetaData.class, this);
            case "getAutoCommit": case "locatorsUpdateCopy": return false;
            case "executeUpdate": updated = true; return 1;
            case "close":
                if (receiver instanceof Connection) throw new AssertionError("closed connection");
                closed = true;
                return null;
            case "setMaxRows": case "setMaxFieldSize": case "setQueryTimeout": case "setEscapeProcessing":
                return null;
            default: throw new AssertionError(name);
        }
    }

    public static void main(String[] args) throws Exception {
        CoreLibraryRowSetProbe driver = new CoreLibraryRowSetProbe();
        Connection con = (Connection) Drivers.create(Connection.class, driver);
        CachedRowSet rows = RowSetProvider.newFactory().createCachedRowSet();
        rows.setCommand("UPDATE items SET id = 42");
        rows.execute(con);
        if (!driver.updated || !driver.closed) throw new AssertionError("statement");
    }
}
