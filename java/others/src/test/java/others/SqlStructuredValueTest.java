// SPDX-License-Identifier: Apache-2.0
package others;

import java.sql.*;
import java.util.*;
import javax.sql.rowset.serial.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

public class SqlStructuredValueTest {
    public static class Product implements SQLData {
        String name;
        int price;
        public String getSQLTypeName() { return "SHOP.PRODUCT"; }
        public void writeSQL(SQLOutput out) throws SQLException {
            out.writeString(name);
            out.writeInt(price);
        }
        public void readSQL(SQLInput in, String type) throws SQLException {
            if (!getSQLTypeName().equals(type)) throw new SQLDataException(type);
            name = in.readString();
            price = in.readInt();
        }
    }

    @Test void mappedStructIsDecodedAndUnknownTypeRetainsItsAttributes() throws Exception {
        var product = new Product();
        product.name = "茶";
        product.price = 125;
        SQLData data = product;
        Map<String, Class<?>> types = Map.of(data.getSQLTypeName(), Product.class);
        var attributes = new Vector<>();
        SQLOutput output = new SQLOutputImpl(attributes, types);
        data.writeSQL(output);
        assertEquals(List.of("茶", 125), attributes);
        assertThrows(SQLFeatureNotSupportedException.class, () -> output.writeObject("other", JDBCType.VARCHAR));
        assertEquals(2, attributes.size());

        Struct saved = new SerialStruct(data, types);
        Struct copy = new SerialStruct(saved, types);
        assertEquals("SHOP.PRODUCT", copy.getSQLTypeName());
        copy.getAttributes()[0] = "changed";
        assertArrayEquals(attributes.toArray(), copy.getAttributes(types));
        SQLInput mapped = new SQLInputImpl(new Object[]{copy, null}, types);
        assertThrows(SQLFeatureNotSupportedException.class, () -> mapped.readObject(Product.class));
        var decoded = assertInstanceOf(Product.class, mapped.readObject());
        assertNotSame(product, decoded);
        assertEquals("茶", decoded.name);
        assertEquals(125, decoded.price);
        assertNull(mapped.readObject());
        assertTrue(mapped.wasNull());
        SQLInput raw = new SQLInputImpl(new Object[]{copy}, Map.of());
        assertSame(copy, raw.readObject());
        SQLData target = new Product();
        var input = new SQLInputImpl(copy.getAttributes(), types);
        assertThrows(SQLDataException.class, () -> target.readSQL(input, "missing"));
        target.readSQL(input, copy.getSQLTypeName());
        assertEquals(125, ((Product) target).price);
    }

    @Test void serialReferenceUpdatesTheDelegateAndMapsTheStoredValue() throws Exception {
        Ref delegate = new Ref() {
            Object value = "old";
            public String getBaseTypeName() { return "SHOP.PRODUCT"; }
            public Object getObject() { return value; }
            public Object getObject(Map<String, Class<?>> types) { return types.get(value); }
            public void setObject(Object item) throws SQLException {
                if (item == null) throw new SQLException("empty reference");
                value = item;
            }
        };
        Ref reference = new SerialRef(delegate);
        Map<String, Class<?>> types = Map.of(reference.getBaseTypeName(), Product.class);
        assertNull(reference.getObject(types));
        reference.setObject("SHOP.PRODUCT");
        assertEquals("SHOP.PRODUCT", delegate.getObject());
        assertSame(Product.class, reference.getObject(types));
        assertThrows(SerialException.class, () -> reference.setObject(null));
        assertEquals("SHOP.PRODUCT", reference.getObject());
    }

    static final class Key implements RowId {
        final byte[] bytes;
        Key(byte[] bytes) { this.bytes = bytes.clone(); }
        public byte[] getBytes() { return bytes.clone(); }
        public int hashCode() { return Arrays.hashCode(bytes); }
        public boolean equals(Object o) { return o instanceof Key k && Arrays.equals(bytes, k.bytes); }
        public String toString() { return HexFormat.of().formatHex(bytes); }
    }

    @Test void rowIdentifierRoundTripsThroughBinaryColumnAndSqlStreams() throws Exception {
        RowId key = new Key(new byte[]{0, 12, -1});
        try (var connection = DriverManager.getConnection("jdbc:h2:mem:");
             var query = connection.prepareStatement("SELECT CAST(? AS VARBINARY)")) {
            query.setBytes(1, key.getBytes());
            try (var rows = query.executeQuery()) {
                assertTrue(rows.next());
                var attributes = new Vector<>();
                SQLOutput output = new SQLOutputImpl(attributes, Map.of());
                output.writeRowId(new Key(rows.getBytes(1)));
                SQLInput input = new SQLInputImpl(attributes.toArray(), Map.of());
                RowId result = input.readRowId();
                result.getBytes()[1] = 0;
                assertTrue(key.equals(result));
                assertEquals(key.hashCode(), result.hashCode());
                assertEquals("000cff", result.toString());
                assertFalse(result.equals(new Key(new byte[]{0, 12})));
            }
        }
    }

    @Test void nationalCharacterLobRetainsTextUntilFreed() throws Exception {
        try (var db = DriverManager.getConnection("jdbc:h2:mem:")) {
            var text = InvocationEvidence.observed(NClob.class, db.createNClob());
            try {
                text.setString(1, "福島");
                assertEquals("福島", text.getSubString(1, 2));
            } finally {
                text.free();
            }
            assertThrows(SQLException.class, text::length);
        }
    }
}
