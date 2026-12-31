// SPDX-License-Identifier: Apache-2.0

package others;

import java.util.*;
import java.sql.*;

import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings({"unchecked", "rawtypes", "deprecation", "removal"})
class JdbcReadTest {

    private static Connection database() throws SQLException {
        Connection connection = DriverManager.getConnection("jdbc:h2:mem:", "sa", "");
        try (Statement statement = connection.createStatement()) {
            statement.execute("create table sample(id int primary key, label varchar(32))");
            statement.execute("insert into sample values(1, 'item')");
        }
        return connection;
    }

    @Test
    void checkArrayRead() throws Exception {
        try (Connection connection = database()) {
            java.sql.Array value = connection.createArrayOf("INTEGER", new Object[]{1, 2});
            assertEquals("INTEGER", value.getBaseTypeName());
            assertEquals(4, value.getBaseType());
            assertEquals("[[1, 2]]", java.util.Arrays.deepToString(new Object[]{value.getArray()}));
            assertEquals("[[1, 2]]", java.util.Arrays.deepToString(new Object[]{value.getArray(java.util.Map.of())}));
            assertEquals("[[1]]", java.util.Arrays.deepToString(new Object[]{value.getArray(1L, 1)}));
            assertEquals("[[1]]", java.util.Arrays.deepToString(new Object[]{value.getArray(1L, 1, java.util.Map.of())}));
            assertEquals(2, value.getResultSet().getMetaData().getColumnCount());
            assertEquals(2, value.getResultSet(java.util.Map.of()).getMetaData().getColumnCount());
            assertEquals(2, value.getResultSet(1L, 1).getMetaData().getColumnCount());
            assertEquals(2, value.getResultSet(1L, 1, java.util.Map.of()).getMetaData().getColumnCount());
        }
    }

    @Test
    void checkBlobRead() throws Exception {
        try (Connection connection = database()) {
            Blob value = connection.createBlob();
            value.setBytes(1, new byte[]{1, 2, 3});
            assertEquals(3L, value.length());
            assertEquals("[[1]]", java.util.Arrays.deepToString(new Object[]{value.getBytes(1L, 1)}));
            assertEquals(1, value.getBinaryStream().read());
            assertEquals("HYC00", assertThrows(java.sql.SQLException.class, () -> value.position(new byte[]{(byte) 2, (byte) 2, (byte) 2}, 1L)).getSQLState());
            assertEquals("HYC00", assertThrows(java.sql.SQLException.class, () -> value.setBytes(1L, new byte[]{(byte) 2, (byte) 2, (byte) 2})).getSQLState());
            assertEquals("HYC00", assertThrows(java.sql.SQLException.class, () -> value.setBytes(1L, new byte[]{(byte) 2, (byte) 2, (byte) 2}, 1, 1)).getSQLState());
            assertEquals("HYC00", assertThrows(java.sql.SQLException.class, () -> value.setBinaryStream(1L)).getSQLState());
            assertEquals(1, value.getBinaryStream(1L, 1L).read());
        }
    }

    @Test
    void checkCallableStatementRead() throws Exception {
        try (Connection connection = database();
             CallableStatement value = connection.prepareCall("{? = call ABS(-7)}")) {
            value.registerOutParameter(1, Types.INTEGER);
            value.execute();
            assertEquals(false, value.wasNull());
            assertEquals("7", value.getString(1));
            assertEquals(true, value.getBoolean(1));
            assertEquals((byte) 7, value.getByte(1));
            assertEquals((short) 7, value.getShort(1));
            assertEquals(7, value.getInt(1));
            assertEquals(7L, value.getLong(1));
            assertEquals(7.0f, value.getFloat(1));
            assertEquals(7.0d, value.getDouble(1));
            assertEquals("7.0", value.getBigDecimal(1, 1).toString());
            assertEquals("[[0, 0, 0, 7]]", java.util.Arrays.deepToString(new Object[]{value.getBytes(1)}));
            assertEquals("22018", assertThrows(java.sql.SQLException.class, () -> value.getDate(1)).getSQLState());
            assertEquals("22018", assertThrows(java.sql.SQLException.class, () -> value.getTime(1)).getSQLState());
            assertEquals("22018", assertThrows(java.sql.SQLException.class, () -> value.getTimestamp(1)).getSQLState());
            assertEquals(7, value.getObject(1));
            assertEquals("7", value.getBigDecimal(1).toString());
            assertEquals("HYC00", assertThrows(java.sql.SQLException.class, () -> value.getObject(1, java.util.Map.of())).getSQLState());
            assertEquals("HYC00", assertThrows(java.sql.SQLException.class, () -> value.getRef(1)).getSQLState());
            assertEquals(4L, value.getBlob(1).length());
            assertEquals(1L, value.getClob(1).length());
            assertEquals("[[7]]", java.util.Arrays.deepToString(new Object[]{value.getArray(1).getArray()}));
            assertEquals("22018", assertThrows(java.sql.SQLException.class, () -> value.getDate(1, java.util.Calendar.getInstance(java.util.TimeZone.getTimeZone("UTC")))).getSQLState());
            assertEquals("22018", assertThrows(java.sql.SQLException.class, () -> value.getTime(1, java.util.Calendar.getInstance(java.util.TimeZone.getTimeZone("UTC")))).getSQLState());
            assertEquals("22018", assertThrows(java.sql.SQLException.class, () -> value.getTimestamp(1, java.util.Calendar.getInstance(java.util.TimeZone.getTimeZone("UTC")))).getSQLState());
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getString("ID")).getSQLState());
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getBoolean("ID")).getSQLState());
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getByte("ID")).getSQLState());
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getShort("ID")).getSQLState());
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getInt("ID")).getSQLState());
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getLong("ID")).getSQLState());
        }
    }

    @Test
    void checkCallableStatementRead3() throws Exception {
        try (Connection connection = database();
             CallableStatement value = connection.prepareCall("{? = call ABS(-7)}")) {
            value.registerOutParameter(1, Types.INTEGER);
            value.execute();
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getFloat("ID")).getSQLState());
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getDouble("ID")).getSQLState());
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getBytes("ID")).getSQLState());
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getDate("ID")).getSQLState());
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getTime("ID")).getSQLState());
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getTimestamp("ID")).getSQLState());
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getObject("ID")).getSQLState());
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getBigDecimal("ID")).getSQLState());
            assertEquals("HYC00", assertThrows(java.sql.SQLException.class, () -> value.getObject("ID", java.util.Map.of())).getSQLState());
            assertEquals("HYC00", assertThrows(java.sql.SQLException.class, () -> value.getRef("ID")).getSQLState());
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getBlob("ID").length()).getSQLState());
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getClob("ID").length()).getSQLState());
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getArray("ID").getArray()).getSQLState());
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getDate("ID", java.util.Calendar.getInstance(java.util.TimeZone.getTimeZone("UTC")))).getSQLState());
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getTime("ID", java.util.Calendar.getInstance(java.util.TimeZone.getTimeZone("UTC")))).getSQLState());
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getTimestamp("ID", java.util.Calendar.getInstance(java.util.TimeZone.getTimeZone("UTC")))).getSQLState());
            assertEquals("HYC00", assertThrows(java.sql.SQLException.class, () -> value.getRowId(1)).getSQLState());
            assertEquals("HYC00", assertThrows(java.sql.SQLException.class, () -> value.getRowId("ID")).getSQLState());
            assertEquals(1L, value.getNClob(1).length());
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getNClob("ID").length()).getSQLState());
            assertEquals("7", value.getSQLXML(1).getString());
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getSQLXML("ID").getString()).getSQLState());
            assertEquals("7", value.getNString(1));
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getNString("ID")).getSQLState());
            assertEquals(55, value.getNCharacterStream(1).read());
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getNCharacterStream("ID").read()).getSQLState());
            assertEquals(55, value.getCharacterStream(1).read());
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getCharacterStream("ID").read()).getSQLState());
            assertEquals(7, value.getObject(1, Integer.class));
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getObject("ID", Integer.class)).getSQLState());
        }
    }

    @Test
    void checkClobRead() throws Exception {
        try (Connection connection = database()) {
            Clob value = connection.createClob();
            value.setString(1, "sample");
            assertEquals(6L, value.length());
            assertEquals("s", value.getSubString(1L, 1));
            assertEquals(115, value.getCharacterStream().read());
            assertEquals(115, value.getAsciiStream().read());
            assertEquals("HYC00", assertThrows(java.sql.SQLException.class, () -> value.position("ID", 1L)).getSQLState());
            assertEquals("HYC00", assertThrows(java.sql.SQLException.class, () -> value.setString(1L, "ID")).getSQLState());
            assertEquals("HYC00", assertThrows(java.sql.SQLException.class, () -> value.setString(1L, "ID", 1, 1)).getSQLState());
            assertEquals("HYC00", assertThrows(java.sql.SQLException.class, () -> value.setAsciiStream(1L)).getSQLState());
            assertEquals("HYC00", assertThrows(java.sql.SQLException.class, () -> value.setCharacterStream(1L)).getSQLState());
            assertEquals(115, value.getCharacterStream(1L, 1L).read());
        }
    }

    @Test
    void checkConnectionRead() throws Exception {
        try (Connection connection = database()) {
            Connection value = connection;
            assertEquals("ID", value.nativeSQL("ID"));
            assertEquals(false, value.isClosed());
            assertEquals(false, value.isReadOnly());
            assertEquals(2, value.getTransactionIsolation());
            assertNull(value.getWarnings());
            assertEquals("{}", value.getTypeMap().toString());
            assertEquals(1, value.getHoldability());
            assertEquals(0L, value.createClob().length());
            assertEquals(0L, value.createBlob().length());
            assertEquals(0L, value.createNClob().length());
            assertEquals("", value.createSQLXML().getString());
            assertEquals(true, value.isValid(1));
            assertEquals("[[sample, sample, sample]]", java.util.Arrays.deepToString(new Object[]{value.createArrayOf("ID", new java.lang.Object[]{"sample", "sample", "sample"}).getArray()}));
            assertEquals("HYC00", assertThrows(java.sql.SQLException.class, () -> value.createStruct("ID", new java.lang.Object[]{"sample", "sample", "sample"})).getSQLState());
            assertEquals("PUBLIC", value.getSchema());
            assertEquals(0, value.getNetworkTimeout());
        }
    }

    @Test
    void checkDatabaseMetaDataRead() throws Exception {
        try (Connection connection = database()) {
            DatabaseMetaData value = connection.getMetaData();
            assertEquals(true, value.allProceduresAreCallable());
            assertEquals(true, value.allTablesAreSelectable());
            assertEquals("SA", value.getUserName());
            assertEquals(false, value.isReadOnly());
            assertEquals(false, value.nullsAreSortedHigh());
            assertEquals(true, value.nullsAreSortedLow());
            assertEquals(false, value.nullsAreSortedAtStart());
            assertEquals(false, value.nullsAreSortedAtEnd());
            assertEquals("H2", value.getDatabaseProductName());
            assertEquals("H2 JDBC Driver", value.getDriverName());
            assertEquals(true, value.usesLocalFiles());
            assertEquals(false, value.usesLocalFilePerTable());
            assertEquals(false, value.supportsMixedCaseIdentifiers());
            assertEquals(true, value.storesUpperCaseIdentifiers());
            assertEquals(false, value.storesLowerCaseIdentifiers());
            assertEquals(false, value.storesMixedCaseIdentifiers());
            assertEquals(true, value.supportsMixedCaseQuotedIdentifiers());
            assertEquals(false, value.storesUpperCaseQuotedIdentifiers());
            assertEquals(false, value.storesLowerCaseQuotedIdentifiers());
            assertEquals(false, value.storesMixedCaseQuotedIdentifiers());
            assertEquals("ABS,ACOS,ASIN,ATAN,COS,COSH,COT,SIN,SINH,TAN,TANH,ATAN2,BITAND,BITOR,BITXOR,BITNOT,BITNAND,BITNOR,BITXNOR,BITGET,BITCOUNT,LSHIFT,RSHIFT,ULSHIFT,URSHIFT,ROTATELEFT,ROTATERIGHT,MOD,CEIL,DEGREES,EXP,FLOOR,LN,LOG,LOG10,ORA_HASH,RADIANS,SQRT,PI,POWER,RAND,RANDOM_UUID,ROUND,SECURE_RAND,SIGN,ENCRYPT,DECRYPT,HASH,TRUNC,COMPRESS,EXPAND,ZERO,GCD,LCM", value.getNumericFunctions());
            assertEquals("ASCII,BIT_LENGTH,CHAR_LENGTH,OCTET_LENGTH,CHAR,CONCAT,CONCAT_WS,DIFFERENCE,HEXTORAW,RAWTOHEX,INSERT,LOWER,UPPER,LEFT,RIGHT,LOCATE,LPAD,RPAD,LTRIM,RTRIM,BTRIM,TRIM,REGEXP_REPLACE,REGEXP_LIKE,REGEXP_SUBSTR,REPEAT,REPLACE,SOUNDEX,SPACE,STRINGDECODE,STRINGENCODE,STRINGTOUTF8,SUBSTRING,UTF8TOSTRING,QUOTE_IDENT,XMLATTR,XMLNODE,XMLCOMMENT,XMLCDATA,XMLSTARTDOC,XMLTEXT,TO_CHAR,TRANSLATE", value.getStringFunctions());
            assertEquals("CURRENT_DATE,CURRENT_TIME,CURRENT_TIMESTAMP,LOCALTIME,LOCALTIMESTAMP,DATEADD,DATEDIFF,DATE_TRUNC,LAST_DAY,DAYNAME,DAY_OF_MONTH,DAY_OF_WEEK,ISO_DAY_OF_WEEK,DAY_OF_YEAR,EXTRACT,FORMATDATETIME,HOUR,MINUTE,MONTH,MONTHNAME,PARSEDATETIME,QUARTER,SECOND,WEEK,ISO_WEEK,YEAR,ISO_YEAR", value.getTimeDateFunctions());
            assertEquals("\\", value.getSearchStringEscape());
            assertEquals("", value.getExtraNameCharacters());
            assertEquals(true, value.supportsAlterTableWithAddColumn());
            assertEquals(true, value.supportsAlterTableWithDropColumn());
            assertEquals(true, value.supportsColumnAliasing());
            assertEquals(true, value.nullPlusNonNullIsNull());
            assertEquals(true, value.supportsConvert());
        }
    }

    @Test
    void checkDatabaseMetaDataRead7() throws Exception {
        try (Connection connection = database()) {
            DatabaseMetaData value = connection.getMetaData();
            assertEquals(true, value.supportsConvert(0, 0));
            assertEquals(true, value.supportsTableCorrelationNames());
            assertEquals(false, value.supportsDifferentTableCorrelationNames());
            assertEquals(true, value.supportsExpressionsInOrderBy());
            assertEquals(true, value.supportsOrderByUnrelated());
            assertEquals(true, value.supportsGroupBy());
            assertEquals(true, value.supportsGroupByUnrelated());
            assertEquals(true, value.supportsGroupByBeyondSelect());
            assertEquals(true, value.supportsLikeEscapeClause());
            assertEquals(false, value.supportsMultipleResultSets());
            assertEquals(true, value.supportsMultipleTransactions());
            assertEquals(true, value.supportsNonNullableColumns());
            assertEquals(true, value.supportsMinimumSQLGrammar());
            assertEquals(true, value.supportsCoreSQLGrammar());
            assertEquals(false, value.supportsExtendedSQLGrammar());
            assertEquals(true, value.supportsANSI92EntryLevelSQL());
            assertEquals(false, value.supportsANSI92IntermediateSQL());
            assertEquals(false, value.supportsANSI92FullSQL());
            assertEquals(true, value.supportsIntegrityEnhancementFacility());
            assertEquals(true, value.supportsOuterJoins());
            assertEquals(false, value.supportsFullOuterJoins());
            assertEquals(true, value.supportsLimitedOuterJoins());
            assertEquals("schema", value.getSchemaTerm());
            assertEquals("procedure", value.getProcedureTerm());
            assertEquals("catalog", value.getCatalogTerm());
            assertEquals(true, value.isCatalogAtStart());
            assertEquals(".", value.getCatalogSeparator());
            assertEquals(true, value.supportsSchemasInDataManipulation());
            assertEquals(true, value.supportsSchemasInProcedureCalls());
            assertEquals(true, value.supportsSchemasInTableDefinitions());
        }
    }

    @Test
    void checkDatabaseMetaDataRead8() throws Exception {
        try (Connection connection = database()) {
            DatabaseMetaData value = connection.getMetaData();
            assertEquals(true, value.supportsSchemasInIndexDefinitions());
            assertEquals(true, value.supportsSchemasInPrivilegeDefinitions());
            assertEquals(true, value.supportsCatalogsInDataManipulation());
            assertEquals(false, value.supportsCatalogsInProcedureCalls());
            assertEquals(true, value.supportsCatalogsInTableDefinitions());
            assertEquals(true, value.supportsCatalogsInIndexDefinitions());
            assertEquals(true, value.supportsCatalogsInPrivilegeDefinitions());
            assertEquals(false, value.supportsPositionedDelete());
            assertEquals(false, value.supportsPositionedUpdate());
            assertEquals(true, value.supportsSelectForUpdate());
            assertEquals(false, value.supportsStoredProcedures());
            assertEquals(true, value.supportsSubqueriesInComparisons());
            assertEquals(true, value.supportsSubqueriesInExists());
            assertEquals(true, value.supportsSubqueriesInIns());
            assertEquals(true, value.supportsSubqueriesInQuantifieds());
            assertEquals(true, value.supportsCorrelatedSubqueries());
            assertEquals(true, value.supportsUnion());
            assertEquals(true, value.supportsUnionAll());
            assertEquals(false, value.supportsOpenCursorsAcrossCommit());
            assertEquals(false, value.supportsOpenCursorsAcrossRollback());
            assertEquals(true, value.supportsOpenStatementsAcrossCommit());
            assertEquals(true, value.supportsOpenStatementsAcrossRollback());
            assertEquals(0, value.getMaxBinaryLiteralLength());
            assertEquals(0, value.getMaxCharLiteralLength());
            assertEquals(0, value.getMaxColumnNameLength());
            assertEquals(0, value.getMaxColumnsInGroupBy());
            assertEquals(0, value.getMaxColumnsInIndex());
            assertEquals(0, value.getMaxColumnsInOrderBy());
            assertEquals(0, value.getMaxColumnsInSelect());
            assertEquals(0, value.getMaxColumnsInTable());
        }
    }

    @Test
    void checkDatabaseMetaDataRead9() throws Exception {
        try (Connection connection = database()) {
            DatabaseMetaData value = connection.getMetaData();
            assertEquals(0, value.getMaxConnections());
            assertEquals(0, value.getMaxCursorNameLength());
            assertEquals(0, value.getMaxIndexLength());
            assertEquals(0, value.getMaxSchemaNameLength());
            assertEquals(0, value.getMaxProcedureNameLength());
            assertEquals(0, value.getMaxCatalogNameLength());
            assertEquals(0, value.getMaxRowSize());
            assertEquals(false, value.doesMaxRowSizeIncludeBlobs());
            assertEquals(0, value.getMaxStatementLength());
            assertEquals(0, value.getMaxStatements());
            assertEquals(0, value.getMaxTableNameLength());
            assertEquals(0, value.getMaxTablesInSelect());
            assertEquals(0, value.getMaxUserNameLength());
            assertEquals(2, value.getDefaultTransactionIsolation());
            assertEquals(true, value.supportsTransactions());
            assertEquals(true, value.supportsTransactionIsolationLevel(Connection.TRANSACTION_READ_COMMITTED));
            assertEquals(false, value.supportsDataDefinitionAndDataManipulationTransactions());
            assertEquals(true, value.supportsDataManipulationTransactionsOnly());
            assertEquals(true, value.dataDefinitionCausesTransactionCommit());
            assertEquals(false, value.dataDefinitionIgnoredInTransactions());
            assertEquals(9, value.getProcedures(null, null, null).getMetaData().getColumnCount());
            assertEquals(20, value.getProcedureColumns(null, null, null, null).getMetaData().getColumnCount());
            assertEquals(10, value.getTables(null, null, "SAMPLE", null).getMetaData().getColumnCount());
            assertEquals(2, value.getSchemas().getMetaData().getColumnCount());
            assertEquals(1, value.getCatalogs().getMetaData().getColumnCount());
            assertEquals(1, value.getTableTypes().getMetaData().getColumnCount());
            assertEquals(24, value.getColumns(null, null, "SAMPLE", null).getMetaData().getColumnCount());
            assertEquals(8, value.getColumnPrivileges(null, null, "SAMPLE", null).getMetaData().getColumnCount());
            assertEquals(7, value.getTablePrivileges(null, null, "SAMPLE").getMetaData().getColumnCount());
            assertEquals(8, value.getBestRowIdentifier(null, null, "SAMPLE", 0, true).getMetaData().getColumnCount());
        }
    }

    @Test
    void checkDatabaseMetaDataRead10() throws Exception {
        try (Connection connection = database()) {
            DatabaseMetaData value = connection.getMetaData();
            assertEquals(8, value.getVersionColumns(null, null, "SAMPLE").getMetaData().getColumnCount());
            assertEquals(6, value.getPrimaryKeys(null, null, "SAMPLE").getMetaData().getColumnCount());
            assertEquals(14, value.getImportedKeys(null, null, "SAMPLE").getMetaData().getColumnCount());
            assertEquals(14, value.getExportedKeys(null, null, "SAMPLE").getMetaData().getColumnCount());
            assertEquals("90008", assertThrows(java.sql.SQLException.class, () -> value.getCrossReference(null, null, null, null, null, null).getMetaData().getColumnCount()).getSQLState());
            assertEquals(18, value.getTypeInfo().getMetaData().getColumnCount());
            assertEquals(13, value.getIndexInfo(null, null, "SAMPLE", true, true).getMetaData().getColumnCount());
            assertEquals(true, value.supportsResultSetType(ResultSet.TYPE_FORWARD_ONLY));
            assertEquals(true, value.supportsResultSetConcurrency(ResultSet.TYPE_FORWARD_ONLY, ResultSet.CONCUR_READ_ONLY));
            assertEquals(true, value.ownUpdatesAreVisible(ResultSet.TYPE_FORWARD_ONLY));
            assertEquals(false, value.ownDeletesAreVisible(ResultSet.TYPE_FORWARD_ONLY));
            assertEquals(false, value.ownInsertsAreVisible(ResultSet.TYPE_FORWARD_ONLY));
            assertEquals(false, value.othersUpdatesAreVisible(ResultSet.TYPE_FORWARD_ONLY));
            assertEquals(false, value.othersDeletesAreVisible(ResultSet.TYPE_FORWARD_ONLY));
            assertEquals(false, value.othersInsertsAreVisible(ResultSet.TYPE_FORWARD_ONLY));
            assertEquals(false, value.updatesAreDetected(ResultSet.TYPE_FORWARD_ONLY));
            assertEquals(false, value.deletesAreDetected(ResultSet.TYPE_FORWARD_ONLY));
            assertEquals(false, value.insertsAreDetected(ResultSet.TYPE_FORWARD_ONLY));
            assertEquals(true, value.supportsBatchUpdates());
            assertEquals(7, value.getUDTs(null, null, null, null).getMetaData().getColumnCount());
            assertEquals(true, value.supportsSavepoints());
            assertEquals(false, value.supportsNamedParameters());
            assertEquals(false, value.supportsMultipleOpenResults());
            assertEquals(true, value.supportsGetGeneratedKeys());
            assertEquals(6, value.getSuperTypes(null, null, null).getMetaData().getColumnCount());
            assertEquals(4, value.getSuperTables(null, null, null).getMetaData().getColumnCount());
            assertEquals(21, value.getAttributes(null, null, null, null).getMetaData().getColumnCount());
            assertEquals(false, value.supportsResultSetHoldability(ResultSet.TYPE_FORWARD_ONLY));
            assertEquals(2, value.getResultSetHoldability());
            assertEquals(4, value.getJDBCMajorVersion());
        }
    }

    @Test
    void checkDatabaseMetaDataRead11() throws Exception {
        try (Connection connection = database()) {
            DatabaseMetaData value = connection.getMetaData();
            assertEquals(3, value.getJDBCMinorVersion());
            assertEquals(2, value.getSQLStateType());
            assertEquals(false, value.locatorsUpdateCopy());
            assertEquals(false, value.supportsStatementPooling());
            assertEquals(java.sql.RowIdLifetime.ROWID_UNSUPPORTED, value.getRowIdLifetime());
            assertEquals(2, value.getSchemas(null, null).getMetaData().getColumnCount());
            assertEquals(true, value.supportsStoredFunctionsUsingCallSyntax());
            assertEquals(false, value.autoCommitFailureClosesAllResultSets());
            assertEquals(5, value.getClientInfoProperties().getMetaData().getColumnCount());
            assertEquals(6, value.getFunctions(null, null, null).getMetaData().getColumnCount());
            assertEquals(17, value.getFunctionColumns(null, null, null, null).getMetaData().getColumnCount());
            assertEquals(12, value.getPseudoColumns(null, null, "SAMPLE", null).getMetaData().getColumnCount());
            assertEquals(true, value.generatedKeyAlwaysReturned());
            assertEquals(0L, value.getMaxLogicalLobSize());
            assertEquals(false, value.supportsRefCursors());
            assertEquals(false, value.supportsSharding());
        }
    }

    @Test
    void checkParameterMetaDataRead() throws Exception {
        try (Connection connection = database();
             PreparedStatement stmt = connection.prepareStatement("select label from sample where id = ?")) {
            ParameterMetaData value = stmt.getParameterMetaData();
            assertEquals(1, value.getParameterCount());
            assertEquals(2, value.isNullable(1));
            assertEquals(true, value.isSigned(1));
            assertEquals(32, value.getPrecision(1));
            assertEquals(0, value.getScale(1));
            assertEquals(4, value.getParameterType(1));
            assertEquals("INTEGER", value.getParameterTypeName(1));
            assertEquals("java.lang.Integer", value.getParameterClassName(1));
            assertEquals(1, value.getParameterMode(1));
        }
    }

    @Test
    void checkPreparedStatementRead() throws Exception {
        try (Connection connection = database();
             PreparedStatement value = connection.prepareStatement("select * from sample")) {
            assertEquals(true, value.execute());
            assertEquals("90001", assertThrows(java.sql.SQLException.class, () -> value.executeLargeUpdate()).getSQLState());
        }
    }

    @Test
    void checkResultSetRead() throws Exception {
        try (Connection connection = database();
             Statement stmt = connection.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_READ_ONLY);
             ResultSet row = stmt.executeQuery("select 1 as id")) {
            assertTrue(row.next());
            ResultSet value = row;
            assertEquals(true, value.getBoolean(1));
            assertEquals((byte) 1, value.getByte(1));
            assertEquals((short) 1, value.getShort(1));
            assertEquals(1.0f, value.getFloat(1));
            assertEquals(1.0d, value.getDouble(1));
            assertEquals("1.0", value.getBigDecimal(1, 1).toString());
            assertEquals("HYC00", assertThrows(java.sql.SQLException.class, () -> value.getUnicodeStream(1).read()).getSQLState());
            assertEquals(true, value.getBoolean("ID"));
            assertEquals((byte) 1, value.getByte("ID"));
            assertEquals((short) 1, value.getShort("ID"));
            assertEquals(1L, value.getLong("ID"));
            assertEquals(1.0f, value.getFloat("ID"));
            assertEquals(1.0d, value.getDouble("ID"));
            assertEquals("1.0", value.getBigDecimal("ID", 1).toString());
            assertEquals("HYC00", assertThrows(java.sql.SQLException.class, () -> value.getUnicodeStream("ID").read()).getSQLState());
            assertNull(value.getWarnings());
            assertEquals("1", value.getBigDecimal(1).toString());
            assertEquals("1", value.getBigDecimal("ID").toString());
            assertEquals(false, value.relative(1));
            assertEquals(1000, value.getFetchDirection());
            assertEquals(0, value.getFetchSize());
            assertEquals(1004, value.getType());
            assertEquals(1007, value.getConcurrency());
            assertEquals("HYC00", assertThrows(java.sql.SQLException.class, () -> value.getObject(1, java.util.Map.of())).getSQLState());
            assertEquals("HYC00", assertThrows(java.sql.SQLException.class, () -> value.getRef(1)).getSQLState());
            assertEquals("HYC00", assertThrows(java.sql.SQLException.class, () -> value.getObject("ID", java.util.Map.of())).getSQLState());
            assertEquals("HYC00", assertThrows(java.sql.SQLException.class, () -> value.getRef("ID")).getSQLState());
            assertEquals("HYC00", assertThrows(java.sql.SQLException.class, () -> value.getRowId(1)).getSQLState());
            assertEquals("HYC00", assertThrows(java.sql.SQLException.class, () -> value.getRowId("ID")).getSQLState());
            assertEquals(1, value.getHoldability());
        }
    }

    @Test
    void readingPastLastRowReportsNoData() throws Exception {
        try (Connection connection = database();
             Statement stmt = connection.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_READ_ONLY);
             ResultSet row = stmt.executeQuery("select 1 as id")) {
            assertTrue(row.next());
            ResultSet value = row;
            assertEquals(false, value.isClosed());
            assertEquals(1, value.getObject("ID", Integer.class).intValue());
            assertEquals("1", value.getNString(1));
            assertFalse(row.next());
            assertEquals("02000", assertThrows(java.sql.SQLException.class, () -> value.getSQLXML(1).getString()).getSQLState());
            assertEquals("02000", assertThrows(java.sql.SQLException.class, () -> value.getSQLXML("ID").getString()).getSQLState());
            assertEquals("02000", assertThrows(java.sql.SQLException.class, () -> value.getNString(1)).getSQLState());
            assertEquals("02000", assertThrows(java.sql.SQLException.class, () -> value.getNString("ID")).getSQLState());
            assertEquals("02000", assertThrows(java.sql.SQLException.class, () -> value.getObject(1, Integer.class)).getSQLState());
            assertEquals("02000", assertThrows(java.sql.SQLException.class, () -> value.getObject("ID", Integer.class)).getSQLState());
        }
    }

    @Test
    void checkResultSetRead16() throws Exception {
        try (Connection connection = database();
             Statement stmt = connection.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_READ_ONLY);
             ResultSet row = stmt.executeQuery("select X'010203' as id")) {
            assertTrue(row.next());
            ResultSet value = row;
            assertEquals("[[1, 2, 3]]", java.util.Arrays.deepToString(new Object[]{value.getBytes(1)}));
            assertEquals(1, value.getBinaryStream(1).read());
            assertEquals("[[1, 2, 3]]", java.util.Arrays.deepToString(new Object[]{value.getBytes("ID")}));
            assertEquals(1, value.getBinaryStream("ID").read());
            assertEquals(3L, value.getBlob(1).length());
            assertEquals(3L, value.getBlob("ID").length());
        }
    }

    @Test
    void checkResultSetRead17() throws Exception {
        try (Connection connection = database();
             Statement stmt = connection.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_READ_ONLY);
             ResultSet row = stmt.executeQuery("select date '2024-02-29' as id")) {
            assertTrue(row.next());
            ResultSet value = row;
            assertEquals("2024-02-29", value.getDate(1).toString());
            assertEquals("2024-02-29", value.getDate("ID").toString());
            assertEquals(java.time.Instant.parse("2024-02-29T00:00:00Z").toEpochMilli(),
                    value.getDate(1, java.util.Calendar.getInstance(java.util.TimeZone.getTimeZone("UTC"))).getTime());
            assertEquals(java.time.Instant.parse("2024-02-29T00:00:00Z").toEpochMilli(),
                    value.getDate("ID", java.util.Calendar.getInstance(java.util.TimeZone.getTimeZone("UTC"))).getTime());
        }
    }

    @Test
    void checkResultSetRead18() throws Exception {
        try (Connection connection = database();
             Statement stmt = connection.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_READ_ONLY);
             ResultSet row = stmt.executeQuery("select time '12:34:56' as id")) {
            assertTrue(row.next());
            ResultSet value = row;
            assertEquals("12:34:56", value.getTime(1).toString());
            assertEquals("12:34:56", value.getTime("ID").toString());
            assertEquals(java.time.Instant.parse("1970-01-01T12:34:56Z").toEpochMilli(),
                    value.getTime(1, java.util.Calendar.getInstance(java.util.TimeZone.getTimeZone("UTC"))).getTime());
            assertEquals(java.time.Instant.parse("1970-01-01T12:34:56Z").toEpochMilli(),
                    value.getTime("ID", java.util.Calendar.getInstance(java.util.TimeZone.getTimeZone("UTC"))).getTime());
        }
    }

    @Test
    void checkResultSetRead19() throws Exception {
        try (Connection connection = database();
             Statement stmt = connection.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_READ_ONLY);
             ResultSet row = stmt.executeQuery("select timestamp '2024-02-29 12:34:56' as id")) {
            assertTrue(row.next());
            ResultSet value = row;
            assertEquals("2024-02-29 12:34:56.0", value.getTimestamp(1).toString());
            assertEquals("2024-02-29 12:34:56.0", value.getTimestamp("ID").toString());
            assertEquals(java.time.Instant.parse("2024-02-29T12:34:56Z").toEpochMilli(),
                    value.getTimestamp(1, java.util.Calendar.getInstance(java.util.TimeZone.getTimeZone("UTC"))).getTime());
            assertEquals(java.time.Instant.parse("2024-02-29T12:34:56Z").toEpochMilli(),
                    value.getTimestamp("ID", java.util.Calendar.getInstance(java.util.TimeZone.getTimeZone("UTC"))).getTime());
        }
    }

    @Test
    void checkResultSetRead20() throws Exception {
        try (Connection connection = database();
             Statement stmt = connection.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_READ_ONLY);
             ResultSet row = stmt.executeQuery("select 'data' as id")) {
            assertTrue(row.next());
            ResultSet value = row;
            assertEquals(100, value.getAsciiStream(1).read());
            assertEquals(100, value.getAsciiStream("ID").read());
            assertEquals(100, value.getCharacterStream(1).read());
            assertEquals(100, value.getCharacterStream("ID").read());
            assertEquals(4L, value.getClob(1).length());
            assertEquals(4L, value.getClob("ID").length());
            assertEquals(4L, value.getNClob(1).length());
            assertEquals(4L, value.getNClob("ID").length());
            assertEquals(100, value.getNCharacterStream(1).read());
            assertEquals(100, value.getNCharacterStream("ID").read());
        }
    }

    @Test
    void checkResultSetRead21() throws Exception {
        try (Connection connection = database();
             Statement stmt = connection.createStatement(ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_READ_ONLY);
             ResultSet row = stmt.executeQuery("select ARRAY[1,2] as id")) {
            assertTrue(row.next());
            ResultSet value = row;
            assertEquals("[[1, 2]]", java.util.Arrays.deepToString(new Object[]{value.getArray(1).getArray()}));
            assertEquals("[[1, 2]]", java.util.Arrays.deepToString(new Object[]{value.getArray("ID").getArray()}));
        }
    }

    @Test
    void checkStatementRead() throws Exception {
        try (Connection connection = database();
             Statement value = connection.createStatement()) {
            assertEquals(0, value.getMaxFieldSize());
            assertEquals(0, value.getMaxRows());
            assertEquals(0, value.getQueryTimeout());
            assertNull(value.getWarnings());
            assertNull(value.getResultSet());
            assertEquals(0, value.getUpdateCount());
            assertEquals(false, value.getMoreResults());
            assertEquals(1000, value.getFetchDirection());
            assertEquals(100, value.getFetchSize());
            assertEquals(1007, value.getResultSetConcurrency());
            assertEquals(1003, value.getResultSetType());
            assertEquals("[[]]", java.util.Arrays.deepToString(new Object[]{value.executeBatch()}));
            assertEquals(false, value.getMoreResults(1));
            assertEquals(0, value.getGeneratedKeys().getMetaData().getColumnCount());
            assertEquals(1, value.executeUpdate("update sample set label = 'changed' where id = 1", 1));
            assertEquals(1, value.executeUpdate("update sample set label = 'changed' where id = 1", new int[]{1, 1, 1}));
            assertEquals(1, value.executeUpdate("update sample set label = 'changed' where id = 1", new java.lang.String[]{"ID", "ID", "ID"}));
            assertEquals(false, value.execute("update sample set label = 'changed' where id = 1", 1));
            assertEquals(false, value.execute("update sample set label = 'changed' where id = 1", new int[]{1, 1, 1}));
            assertEquals(false, value.execute("update sample set label = 'changed' where id = 1", new java.lang.String[]{"ID", "ID", "ID"}));
            assertEquals(1, value.getResultSetHoldability());
            assertEquals(false, value.isClosed());
            assertEquals(false, value.isPoolable());
            assertEquals(false, value.isCloseOnCompletion());
            assertEquals(1L, value.getLargeUpdateCount());
            assertEquals(0L, value.getLargeMaxRows());
            assertEquals("[[]]", java.util.Arrays.deepToString(new Object[]{value.executeLargeBatch()}));
            assertEquals(1L, value.executeLargeUpdate("update sample set label = 'changed' where id = 1"));
            assertEquals(1L, value.executeLargeUpdate("update sample set label = 'changed' where id = 1", 1));
            assertEquals(1L, value.executeLargeUpdate("update sample set label = 'changed' where id = 1", new int[]{1, 1, 1}));
        }
    }

    @Test
    void checkStatementRead23() throws Exception {
        try (Connection connection = database();
             Statement value = connection.createStatement()) {
            assertEquals(1L, value.executeLargeUpdate("update sample set label = 'changed' where id = 1", new java.lang.String[]{"ID", "ID", "ID"}));
            assertEquals("'ID'", value.enquoteLiteral("ID"));
            assertEquals("\"ID\"", value.enquoteIdentifier("ID", true));
            assertEquals(true, value.isSimpleIdentifier("ID"));
            assertEquals("N'ID'", value.enquoteNCharLiteral("ID"));
        }
    }
}
