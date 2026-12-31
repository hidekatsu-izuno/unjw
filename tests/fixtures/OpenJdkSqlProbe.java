import java.math.BigDecimal;
import java.sql.*;
import java.time.*;
import javax.sql.rowset.*;
import javax.sql.rowset.serial.SerialBlob;

public class OpenJdkSqlProbe {
    interface Check { boolean run() throws Exception; }
    static int failures;
    static void check(int id, Check check) {
        boolean ok = false;
        try { ok = check.run(); }
        catch (Exception e) { System.out.println(e); }
        System.out.println("JDK-" + id + (ok ? " PASS" : " FAIL"));
        if (!ok) failures++;
    }
    static boolean invalid(Check check) throws Exception {
        try { check.run(); }
        catch (IllegalArgumentException expected) { return true; }
        return false;
    }
    static CachedRowSet rows() throws SQLException {
        RowSetMetaDataImpl meta = new RowSetMetaDataImpl();
        meta.setColumnCount(2);
        meta.setColumnName(1, "amount");
        meta.setColumnLabel(1, "price");
        meta.setColumnType(1, Types.DECIMAL);
        meta.setColumnName(2, "price");
        meta.setColumnLabel(2, "total");
        meta.setColumnType(2, Types.NUMERIC);
        CachedRowSet r = RowSetProvider.newFactory().createCachedRowSet();
        r.setMetaData(meta);
        r.moveToInsertRow();
        r.updateObject(1, new BigDecimal("1.2"), 3);
        r.updateObject(2, new BigDecimal("2.000"), 1);
        r.insertRow();
        r.moveToCurrentRow();
        r.beforeFirst();
        r.next();
        return r;
    }
    public static void main(String[] args) {
        check(8298117, () -> {
            try (CachedRowSet r = rows()) {
                return r.findColumn("PRICE") == 1 && r.findColumn("amount") == 1
                        && r.getString("total").startsWith("2.");
            }
        });
        check(8263453, () -> {
            try (CachedRowSet r = rows()) {
                if (!new BigDecimal("1.200").equals(r.getObject(1))) return false;
                r.updateObject("price", new BigDecimal("3.4"), 2);
                r.updateRow();
                return new BigDecimal("3.40").equals(r.getObject(1));
            }
        });
        check(8200790, () -> {
            try (CachedRowSet r = rows()) { return new BigDecimal("2.0").equals(r.getObject(2)); }
        });
        check(8139944, () -> {
            SerialBlob blob = new SerialBlob(new byte[0]);
            if (blob.getBytes(1, 0).length != 0 || blob.getBytes(1, 3).length != 0) return false;
            try { blob.getBytes(2, 0); return false; } catch (SQLException expected) {}
            blob.free();
            try { blob.getBytes(1, 0); return false; } catch (SQLException expected) {}
            return new SerialBlob(new byte[]{42}).getBytes(1, 1)[0] == 42;
        });
        check(8222249, () -> invalid(() -> Date.valueOf("2019-02-30") != null)
                && invalid(() -> Date.valueOf("2024-2-31") != null)
                && invalid(() -> Date.valueOf("2019-04-31") != null)
                && invalid(() -> Date.valueOf("1900-02-29") != null)
                && Date.valueOf("2000-2-29").toString().equals("2000-02-29"));
        check(6995236, () -> invalid(() -> Date.valueOf("0000-01-01") != null));
        check(8186879, () -> Date.valueOf(LocalDate.of(12345, 2, 3)).toString().equals("12345-02-03"));
        check(8269590, () -> Date.valueOf(LocalDate.of(-1, 1, 1)).toString().equals("-0001-01-01"));
        check(8068957, () -> invalid(() -> Date.valueOf(LocalDate.MIN) != null)
                && invalid(() -> Date.valueOf(LocalDate.MAX) != null)
                && Date.valueOf(LocalDate.of(2000, 1, 1)).toLocalDate().equals(LocalDate.of(2000, 1, 1)));
        check(8068959, () -> invalid(() -> Timestamp.valueOf(LocalDateTime.MIN) != null)
                && invalid(() -> Timestamp.valueOf(LocalDateTime.MAX) != null)
                && Timestamp.valueOf(LocalDateTime.of(2024, 2, 29, 12, 34, 56, 789)).getNanos() == 789);
        if (failures != 0) throw new AssertionError(failures);
    }
}
