// SPDX-License-Identifier: Apache-2.0

package others;

import java.sql.JDBCType;
import java.sql.Types;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.params.ParameterizedTest;
import org.junit.jupiter.params.provider.MethodSource;

import static org.junit.jupiter.api.Assertions.*;

class JdbcTypeTest {
    static Object[][] types() {
        return new Object[][] {
            {JDBCType.BIT, Types.BIT, -7}, {JDBCType.TINYINT, Types.TINYINT, -6},
            {JDBCType.SMALLINT, Types.SMALLINT, 5}, {JDBCType.INTEGER, Types.INTEGER, 4},
            {JDBCType.BIGINT, Types.BIGINT, -5}, {JDBCType.FLOAT, Types.FLOAT, 6},
            {JDBCType.REAL, Types.REAL, 7}, {JDBCType.DOUBLE, Types.DOUBLE, 8},
            {JDBCType.NUMERIC, Types.NUMERIC, 2}, {JDBCType.DECIMAL, Types.DECIMAL, 3},
            {JDBCType.CHAR, Types.CHAR, 1}, {JDBCType.VARCHAR, Types.VARCHAR, 12},
            {JDBCType.LONGVARCHAR, Types.LONGVARCHAR, -1}, {JDBCType.DATE, Types.DATE, 91},
            {JDBCType.TIME, Types.TIME, 92}, {JDBCType.TIMESTAMP, Types.TIMESTAMP, 93},
            {JDBCType.BINARY, Types.BINARY, -2}, {JDBCType.VARBINARY, Types.VARBINARY, -3},
            {JDBCType.LONGVARBINARY, Types.LONGVARBINARY, -4}, {JDBCType.NULL, Types.NULL, 0},
            {JDBCType.OTHER, Types.OTHER, 1111}, {JDBCType.JAVA_OBJECT, Types.JAVA_OBJECT, 2000},
            {JDBCType.DISTINCT, Types.DISTINCT, 2001}, {JDBCType.STRUCT, Types.STRUCT, 2002},
            {JDBCType.ARRAY, Types.ARRAY, 2003}, {JDBCType.BLOB, Types.BLOB, 2004},
            {JDBCType.CLOB, Types.CLOB, 2005}, {JDBCType.REF, Types.REF, 2006},
            {JDBCType.DATALINK, Types.DATALINK, 70}, {JDBCType.BOOLEAN, Types.BOOLEAN, 16},
            {JDBCType.ROWID, Types.ROWID, -8}, {JDBCType.NCHAR, Types.NCHAR, -15},
            {JDBCType.NVARCHAR, Types.NVARCHAR, -9}, {JDBCType.LONGNVARCHAR, Types.LONGNVARCHAR, -16},
            {JDBCType.NCLOB, Types.NCLOB, 2011}, {JDBCType.SQLXML, Types.SQLXML, 2009},
            {JDBCType.REF_CURSOR, Types.REF_CURSOR, 2012},
            {JDBCType.TIME_WITH_TIMEZONE, Types.TIME_WITH_TIMEZONE, 2013},
            {JDBCType.TIMESTAMP_WITH_TIMEZONE, Types.TIMESTAMP_WITH_TIMEZONE, 2014}
        };
    }

    @ParameterizedTest
    @MethodSource("types")
    void vendorNumberRoundTrips(JDBCType type, int code, int expected) {
        assertEquals(expected, code);
        assertEquals(expected, type.getVendorTypeNumber().intValue());
        assertSame(type, JDBCType.valueOf(code));
        assertEquals(type.name(), type.getName());
        assertEquals("java.sql", type.getVendor());
    }

    @Test
    void rejectsUnknownCode() {
        assertThrows(IllegalArgumentException.class, () -> JDBCType.valueOf(Integer.MIN_VALUE));
    }
}
