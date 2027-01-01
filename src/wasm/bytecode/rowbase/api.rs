use super::*;
pub(super) fn entries(owner: Class) -> &'static [(&'static str, &'static str)] {
    match owner {
        Base => &[
            ("<init>", "()V"),
            ("initParams", "()V"),
            ("addRowSetListener", "(Ljavax/sql/RowSetListener;)V"),
            ("removeRowSetListener", "(Ljavax/sql/RowSetListener;)V"),
            ("notifyCursorMoved", "()V"),
            ("notifyRowChanged", "()V"),
            ("notifyRowSetChanged", "()V"),
            ("getCommand", "()Ljava/lang/String;"),
            ("setCommand", "(Ljava/lang/String;)V"),
            ("getUrl", "()Ljava/lang/String;"),
            ("setUrl", "(Ljava/lang/String;)V"),
            ("getDataSourceName", "()Ljava/lang/String;"),
            ("setDataSourceName", "(Ljava/lang/String;)V"),
            ("getUsername", "()Ljava/lang/String;"),
            ("setUsername", "(Ljava/lang/String;)V"),
            ("getPassword", "()Ljava/lang/String;"),
            ("setPassword", "(Ljava/lang/String;)V"),
            ("setType", "(I)V"),
            ("getType", "()I"),
            ("setConcurrency", "(I)V"),
            ("isReadOnly", "()Z"),
            ("setReadOnly", "(Z)V"),
            ("getTransactionIsolation", "()I"),
            ("setTransactionIsolation", "(I)V"),
            ("getTypeMap", "()Ljava/util/Map;"),
            ("setTypeMap", "(Ljava/util/Map;)V"),
            ("getMaxFieldSize", "()I"),
            ("setMaxFieldSize", "(I)V"),
            ("getMaxRows", "()I"),
            ("setMaxRows", "(I)V"),
            ("setEscapeProcessing", "(Z)V"),
            ("getQueryTimeout", "()I"),
            ("setQueryTimeout", "(I)V"),
            ("getShowDeleted", "()Z"),
            ("setShowDeleted", "(Z)V"),
            ("getEscapeProcessing", "()Z"),
            ("setFetchDirection", "(I)V"),
            ("getFetchDirection", "()I"),
            ("setFetchSize", "(I)V"),
            ("getFetchSize", "()I"),
            ("getConcurrency", "()I"),
            ("setNull", "(II)V"),
            ("setNull", "(IILjava/lang/String;)V"),
            ("setBoolean", "(IZ)V"),
            ("setByte", "(IB)V"),
            ("setShort", "(IS)V"),
            ("setInt", "(II)V"),
            ("setLong", "(IJ)V"),
            ("setFloat", "(IF)V"),
            ("setDouble", "(ID)V"),
            ("setBigDecimal", "(ILjava/math/BigDecimal;)V"),
            ("setString", "(ILjava/lang/String;)V"),
            ("setBytes", "(I[B)V"),
            ("setDate", "(ILjava/sql/Date;)V"),
            ("setTime", "(ILjava/sql/Time;)V"),
            ("setTimestamp", "(ILjava/sql/Timestamp;)V"),
            ("setAsciiStream", "(ILjava/io/InputStream;I)V"),
            ("setAsciiStream", "(ILjava/io/InputStream;)V"),
            ("setBinaryStream", "(ILjava/io/InputStream;I)V"),
            ("setBinaryStream", "(ILjava/io/InputStream;)V"),
            ("setUnicodeStream", "(ILjava/io/InputStream;I)V"),
            ("setCharacterStream", "(ILjava/io/Reader;I)V"),
            ("setCharacterStream", "(ILjava/io/Reader;)V"),
            ("setObject", "(ILjava/lang/Object;II)V"),
            ("setObject", "(ILjava/lang/Object;I)V"),
            ("setObject", "(ILjava/lang/Object;)V"),
            ("setRef", "(ILjava/sql/Ref;)V"),
            ("setBlob", "(ILjava/sql/Blob;)V"),
            ("setClob", "(ILjava/sql/Clob;)V"),
            ("setArray", "(ILjava/sql/Array;)V"),
            ("setDate", "(ILjava/sql/Date;Ljava/util/Calendar;)V"),
            ("setTime", "(ILjava/sql/Time;Ljava/util/Calendar;)V"),
            (
                "setTimestamp",
                "(ILjava/sql/Timestamp;Ljava/util/Calendar;)V",
            ),
            ("clearParameters", "()V"),
            ("getParams", "()[Ljava/lang/Object;"),
            ("setNull", "(Ljava/lang/String;I)V"),
            ("setNull", "(Ljava/lang/String;ILjava/lang/String;)V"),
            ("setBoolean", "(Ljava/lang/String;Z)V"),
            ("setByte", "(Ljava/lang/String;B)V"),
            ("setShort", "(Ljava/lang/String;S)V"),
            ("setInt", "(Ljava/lang/String;I)V"),
            ("setLong", "(Ljava/lang/String;J)V"),
            ("setFloat", "(Ljava/lang/String;F)V"),
            ("setDouble", "(Ljava/lang/String;D)V"),
            (
                "setBigDecimal",
                "(Ljava/lang/String;Ljava/math/BigDecimal;)V",
            ),
            ("setString", "(Ljava/lang/String;Ljava/lang/String;)V"),
            ("setBytes", "(Ljava/lang/String;[B)V"),
            ("setTimestamp", "(Ljava/lang/String;Ljava/sql/Timestamp;)V"),
            (
                "setAsciiStream",
                "(Ljava/lang/String;Ljava/io/InputStream;I)V",
            ),
            (
                "setBinaryStream",
                "(Ljava/lang/String;Ljava/io/InputStream;I)V",
            ),
            (
                "setCharacterStream",
                "(Ljava/lang/String;Ljava/io/Reader;I)V",
            ),
            (
                "setAsciiStream",
                "(Ljava/lang/String;Ljava/io/InputStream;)V",
            ),
            (
                "setBinaryStream",
                "(Ljava/lang/String;Ljava/io/InputStream;)V",
            ),
            (
                "setCharacterStream",
                "(Ljava/lang/String;Ljava/io/Reader;)V",
            ),
            ("setNCharacterStream", "(ILjava/io/Reader;)V"),
            ("setObject", "(Ljava/lang/String;Ljava/lang/Object;II)V"),
            ("setObject", "(Ljava/lang/String;Ljava/lang/Object;I)V"),
            ("setObject", "(Ljava/lang/String;Ljava/lang/Object;)V"),
            ("setBlob", "(ILjava/io/InputStream;J)V"),
            ("setBlob", "(ILjava/io/InputStream;)V"),
            ("setBlob", "(Ljava/lang/String;Ljava/io/InputStream;J)V"),
            ("setBlob", "(Ljava/lang/String;Ljava/sql/Blob;)V"),
            ("setBlob", "(Ljava/lang/String;Ljava/io/InputStream;)V"),
            ("setClob", "(ILjava/io/Reader;J)V"),
            ("setClob", "(ILjava/io/Reader;)V"),
            ("setClob", "(Ljava/lang/String;Ljava/io/Reader;J)V"),
            ("setClob", "(Ljava/lang/String;Ljava/sql/Clob;)V"),
            ("setClob", "(Ljava/lang/String;Ljava/io/Reader;)V"),
            ("setDate", "(Ljava/lang/String;Ljava/sql/Date;)V"),
            (
                "setDate",
                "(Ljava/lang/String;Ljava/sql/Date;Ljava/util/Calendar;)V",
            ),
            ("setTime", "(Ljava/lang/String;Ljava/sql/Time;)V"),
            (
                "setTime",
                "(Ljava/lang/String;Ljava/sql/Time;Ljava/util/Calendar;)V",
            ),
            (
                "setTimestamp",
                "(Ljava/lang/String;Ljava/sql/Timestamp;Ljava/util/Calendar;)V",
            ),
            ("setSQLXML", "(ILjava/sql/SQLXML;)V"),
            ("setSQLXML", "(Ljava/lang/String;Ljava/sql/SQLXML;)V"),
            ("setRowId", "(ILjava/sql/RowId;)V"),
            ("setRowId", "(Ljava/lang/String;Ljava/sql/RowId;)V"),
            ("setNString", "(ILjava/lang/String;)V"),
            ("setNString", "(Ljava/lang/String;Ljava/lang/String;)V"),
            ("setNCharacterStream", "(ILjava/io/Reader;J)V"),
            (
                "setNCharacterStream",
                "(Ljava/lang/String;Ljava/io/Reader;J)V",
            ),
            (
                "setNCharacterStream",
                "(Ljava/lang/String;Ljava/io/Reader;)V",
            ),
            ("setNClob", "(Ljava/lang/String;Ljava/sql/NClob;)V"),
            ("setNClob", "(Ljava/lang/String;Ljava/io/Reader;J)V"),
            ("setNClob", "(Ljava/lang/String;Ljava/io/Reader;)V"),
            ("setNClob", "(ILjava/io/Reader;J)V"),
            ("setNClob", "(ILjava/sql/NClob;)V"),
            ("setNClob", "(ILjava/io/Reader;)V"),
            ("setURL", "(ILjava/net/URL;)V"),
        ],
        Factory => &[
            ("registerProvider", "(Ljava/lang/String;)V"),
            ("getSyncFactory", "()Ljavax/sql/rowset/spi/SyncFactory;"),
            ("unregisterProvider", "(Ljava/lang/String;)V"),
            (
                "getInstance",
                "(Ljava/lang/String;)Ljavax/sql/rowset/spi/SyncProvider;",
            ),
            ("getRegisteredProviders", "()Ljava/util/Enumeration;"),
            ("setLogger", "(Ljava/util/logging/Logger;)V"),
            (
                "setLogger",
                "(Ljava/util/logging/Logger;Ljava/util/logging/Level;)V",
            ),
            ("getLogger", "()Ljava/util/logging/Logger;"),
            ("setJNDIContext", "(Ljavax/naming/Context;)V"),
        ],
        Provider | ProviderImpl => &[
            ("<init>", "()V"),
            ("getProviderID", "()Ljava/lang/String;"),
            ("getRowSetReader", "()Ljavax/sql/RowSetReader;"),
            ("getRowSetWriter", "()Ljavax/sql/RowSetWriter;"),
            ("getProviderGrade", "()I"),
            ("setDataSourceLock", "(I)V"),
            ("getDataSourceLock", "()I"),
            ("supportsUpdatableView", "()I"),
            ("getVersion", "()Ljava/lang/String;"),
            ("getVendor", "()Ljava/lang/String;"),
        ],
        FactoryError => &[("<init>", "()V"), ("<init>", "(Ljava/lang/String;)V")],
        ProviderError => &[
            ("<init>", "()V"),
            ("<init>", "(Ljava/lang/String;)V"),
            ("<init>", "(Ljavax/sql/rowset/spi/SyncResolver;)V"),
            ("getSyncResolver", "()Ljavax/sql/rowset/spi/SyncResolver;"),
            ("setSyncResolver", "(Ljavax/sql/rowset/spi/SyncResolver;)V"),
        ],
        ResolverImpl => resolver_entries(),
        XmlReader => &[
            ("<init>", "()V"),
            ("readData", "(Ljavax/sql/RowSetInternal;)V"),
            ("readXML", "(Ljavax/sql/rowset/WebRowSet;Ljava/io/Reader;)V"),
        ],
        XmlWriter => &[
            ("<init>", "()V"),
            ("writeData", "(Ljavax/sql/RowSetInternal;)Z"),
            ("writeXML", "(Ljavax/sql/rowset/WebRowSet;Ljava/io/Writer;)V"),
        ],
        Reader => &[("readData", "(Ljavax/sql/RowSetInternal;)V")],
        Writer => &[("writeData", "(Ljavax/sql/RowSetInternal;)Z")],
    }
}

// The reference resolver exposes the RowSet interface but reserves ordinary
// cursor operations for the underlying rowsets. Reuse the JDBC descriptors.
fn resolver_entries() -> &'static [(&'static str, &'static str)] {
    type Entries = Vec<(&'static str, &'static str)>;
    static RESOLVER: std::sync::OnceLock<Entries> = std::sync::OnceLock::new();
    RESOLVER.get_or_init(|| {
        let mut methods = vec![
            ("getRow", "()I"),
            ("getStatus", "()I"),
            ("nextConflict", "()Z"),
            ("previousConflict", "()Z"),
            ("getConflictValue", "(I)Ljava/lang/Object;"),
            ("getConflictValue", "(Ljava/lang/String;)Ljava/lang/Object;"),
            ("setResolvedValue", "(ILjava/lang/Object;)V"),
            (
                "setResolvedValue",
                "(Ljava/lang/String;Ljava/lang/Object;)V",
            ),
        ];
        let Builtin::Sql(sql::Class::Contract(rs)) = contract("java/sql/ResultSet") else {
            unreachable!()
        };
        methods.extend(rs.signatures().filter(|&(name, desc)| match name {
            "next" | "previous" | "absolute" | "relative" | "first" | "last"
            | "beforeFirst" | "afterLast" | "isBeforeFirst" | "isAfterLast"
            | "isFirst" | "isLast" | "close" | "wasNull" | "getMetaData"
            | "getStatement" | "getCursorName" | "clearWarnings" | "getWarnings"
            | "findColumn" | "rowUpdated" | "rowDeleted" | "rowInserted"
            | "insertRow" | "updateRow" | "deleteRow" | "cancelRowUpdates"
            | "refreshRow" | "moveToInsertRow" | "moveToCurrentRow"
            | "getBoolean" | "getByte" | "getShort" | "getInt" | "getLong"
            | "getFloat" | "getDouble" | "getBigDecimal" | "getString" | "getBytes"
            | "getTime" | "getDate" | "getTimestamp" | "getArray" | "getRef"
            | "getBlob" | "getClob" | "getAsciiStream" | "getBinaryStream"
            | "getCharacterStream" | "getUnicodeStream" | "getURL"
            | "updateBoolean" | "updateByte" | "updateShort" | "updateInt" | "updateLong"
            | "updateFloat" | "updateDouble" | "updateBigDecimal" | "updateString"
            | "updateBytes" | "updateTime" | "updateDate" | "updateTimestamp"
            | "updateArray" | "updateRef" | "updateNull" => true,
            "getObject" => !desc.contains("Ljava/lang/Class;"),
            "updateObject" => !desc.contains("Ljava/sql/SQLType;"),
            "updateBlob" => desc.contains("Ljava/sql/Blob;"),
            "updateClob" => desc.contains("Ljava/sql/Clob;"),
            "updateAsciiStream" | "updateBinaryStream" | "updateCharacterStream" =>
                desc.ends_with(";I)V"),
            _=>false,
        }));
        methods.extend([("execute","()V"),("setCommand","(Ljava/lang/String;)V")]);
        methods
    })
}
