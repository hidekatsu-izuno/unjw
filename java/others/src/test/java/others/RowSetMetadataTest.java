// SPDX-License-Identifier: Apache-2.0

package others;

import java.sql.ResultSetMetaData;
import java.sql.SQLException;
import java.sql.Types;
import javax.sql.rowset.RowSetMetaDataImpl;
import org.junit.jupiter.api.Test;

import static org.junit.jupiter.api.Assertions.*;

class RowSetMetadataTest {
    @Test
    void columnPropertiesAreIndependent() throws SQLException {
        RowSetMetaDataImpl meta = new RowSetMetaDataImpl();
        meta.setColumnCount(2);
        meta.setColumnType(1, Types.INTEGER);
        meta.setColumnType(2, Types.DECIMAL);
        meta.setTableName(2, "invoice");
        meta.setAutoIncrement(1, true);
        meta.setCurrency(2, true);
        meta.setSearchable(2, true);
        meta.setCaseSensitive(1, true);
        meta.setNullable(2, ResultSetMetaData.columnNullable);
        meta.setPrecision(2, 12);
        meta.setScale(2, 2);
        assertEquals(2, meta.getColumnCount());
        assertEquals(Types.INTEGER, meta.getColumnType(1));
        assertEquals(Types.DECIMAL, meta.getColumnType(2));
        assertEquals("invoice", meta.getTableName(2));
        assertTrue(meta.isAutoIncrement(1));
        assertFalse(meta.isAutoIncrement(2));
        assertFalse(meta.isCurrency(1));
        assertTrue(meta.isCurrency(2));
        assertTrue(meta.isSearchable(2));
        assertTrue(meta.isCaseSensitive(1));
        assertEquals(ResultSetMetaData.columnNullable, meta.isNullable(2));
        assertEquals(12, meta.getPrecision(2));
        assertEquals(2, meta.getScale(2));
        assertEquals(0, meta.getPrecision(1));
    }

    @Test
    void invalidMetadataDoesNotOverwriteEarlierValues() throws SQLException {
        RowSetMetaDataImpl meta = new RowSetMetaDataImpl();
        meta.setColumnCount(1);
        meta.setScale(1, 3);
        assertThrows(SQLException.class, () -> meta.setScale(1, -1));
        assertThrows(SQLException.class, () -> meta.setPrecision(1, -1));
        assertThrows(SQLException.class, () -> meta.setNullable(1, 3));
        assertThrows(SQLException.class, () -> meta.getPrecision(0));
        assertThrows(SQLException.class, () -> meta.setTableName(2, "bad"));
        assertEquals(3, meta.getScale(1));
    }
}
