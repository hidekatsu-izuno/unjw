// SPDX-License-Identifier: Apache-2.0

package others;

import java.util.*;
import jakarta.json.*;
import jakarta.json.spi.JsonProvider;

import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings({"unchecked", "rawtypes", "deprecation", "removal"})
class JsonBuilderTest {

    @Test
    void checkJson() throws Exception {
        assertEquals("[2,3]", jakarta.json.Json.createArrayBuilder(List.of(2,3)).build().toString());
        assertEquals("{\"key\":2}", jakarta.json.Json.createObjectBuilder(Map.of("key", 2)).build().toString());
        assertEquals("2.5", jakarta.json.Json.createValue(2.5d).toString());
        assertEquals("2", jakarta.json.Json.createValue(2L).toString());
    }

    @Test
    void checkJsonArray() throws Exception {
        assertEquals("next", Json.createArrayBuilder().add("first").add("next").build().getString(1));
    }

    @Test
    void checkJsonArrayBuilder() throws Exception {
        assertEquals("[\"first\",\"next\",2.5]", Json.createArrayBuilder().add("first").add("next").add(2.5d).build().toString());
        assertEquals("[\"first\",2.5,\"next\"]", Json.createArrayBuilder().add("first").add("next").add(1, 2.5d).build().toString());
        assertEquals("[\"first\",2,\"next\"]", Json.createArrayBuilder().add("first").add("next").add(1, 2).build().toString());
        assertEquals("[\"first\",2,\"next\"]", Json.createArrayBuilder().add("first").add("next").add(1, 2L).build().toString());
        assertEquals("[\"first\",[7],\"next\"]", Json.createArrayBuilder().add("first").add("next").add(1, Json.createArrayBuilder().add(7)).build().toString());
        assertEquals("[\"first\",{\"next\":42},\"next\"]", Json.createArrayBuilder().add("first").add("next").add(1, Json.createObjectBuilder().add("next", 42)).build().toString());
        assertEquals("[\"first\",null,\"next\"]", Json.createArrayBuilder().add("first").add("next").add(1, JsonValue.NULL).build().toString());
        assertEquals("[\"first\",\"sample\",\"next\"]", Json.createArrayBuilder().add("first").add("next").add(1, "sample").build().toString());
        assertEquals("[\"first\",true,\"next\"]", Json.createArrayBuilder().add("first").add("next").add(1, true).build().toString());
        assertEquals("[\"first\",\"next\",2]", Json.createArrayBuilder().add("first").add("next").add(2L).build().toString());
        assertEquals("[\"first\",\"next\",[7]]", Json.createArrayBuilder().add("first").add("next").add(Json.createArrayBuilder().add(7)).build().toString());
        assertEquals("[\"first\",null,\"next\"]", Json.createArrayBuilder().add("first").add("next").addNull(1).build().toString());
        assertEquals("[\"first\",2.5]", Json.createArrayBuilder().add("first").add("next").set(1, 2.5d).build().toString());
        assertEquals("[\"first\",2]", Json.createArrayBuilder().add("first").add("next").set(1, 2L).build().toString());
        assertEquals("[\"first\",[7]]", Json.createArrayBuilder().add("first").add("next").set(1, Json.createArrayBuilder().add(7)).build().toString());
        assertEquals("[\"first\",{\"next\":42}]", Json.createArrayBuilder().add("first").add("next").set(1, Json.createObjectBuilder().add("next", 42)).build().toString());
        assertEquals("[\"first\",null]", Json.createArrayBuilder().add("first").add("next").set(1, JsonValue.NULL).build().toString());
        assertEquals("[\"first\",\"sample\"]", Json.createArrayBuilder().add("first").add("next").set(1, "sample").build().toString());
        assertEquals("[\"first\",true]", Json.createArrayBuilder().add("first").add("next").set(1, true).build().toString());
        assertEquals("[\"first\",null]", Json.createArrayBuilder().add("first").add("next").setNull(1).build().toString());
    }

    @Test
    void checkJsonBuilderFactory() throws Exception {
        assertEquals("[]", Json.createBuilderFactory(Map.of()).createArrayBuilder().build().toString());
    }

    @Test
    void checkJsonNumber() throws Exception {
        assertEquals(2.75d, Json.createValue(2.75).doubleValue());
        assertEquals(false, Json.createValue(2.75).equals("sample"));
        assertEquals(8527, Json.createValue(2.75).hashCode());
        assertEquals(2, Json.createValue(2.75).intValue());
        assertThrows(java.lang.ArithmeticException.class, () -> Json.createValue(2.75).intValueExact());
        assertEquals(2L, Json.createValue(2.75).longValue());
        assertThrows(java.lang.ArithmeticException.class, () -> Json.createValue(2.75).longValueExact());
        assertEquals("2.75", Json.createValue(2.75).toString());
    }

    @Test
    void checkJsonObjectBuilder() throws Exception {
        assertEquals("{\"id\":7,\"sample\":2.5}", Json.createObjectBuilder().add("id", 7).add("sample", 2.5d).build().toString());
        assertEquals("{\"id\":7,\"sample\":2}", Json.createObjectBuilder().add("id", 7).add("sample", 2L).build().toString());
        assertEquals("{\"id\":7,\"next\":42}", Json.createObjectBuilder().add("id", 7).addAll(Json.createObjectBuilder().add("next", 42)).build().toString());
    }

    @Test
    void checkJsonProvider() throws Exception {
        assertEquals("[]", JsonProvider.provider().createArrayBuilder().build().toString());
        assertEquals("[7]", JsonProvider.provider().createArrayBuilder(Json.createArrayBuilder().add(7).build()).build().toString());
        assertEquals("null", JsonProvider.provider().createMergePatch(JsonValue.NULL).apply(JsonValue.TRUE).toString());
        assertEquals("{}", JsonProvider.provider().createObjectBuilder().build().toString());
        assertEquals("{\"key\":true}", JsonProvider.provider().createObjectBuilder(Json.createObjectBuilder().add("key", true).build()).build().toString());
        assertEquals("{\"key\":2}", JsonProvider.provider().createObjectBuilder(Map.of("key", 2)).build().toString());
        assertEquals("2.5", JsonProvider.provider().createValue(2.5d).toString());
        assertEquals("2", JsonProvider.provider().createValue(2L).toString());
        assertEquals("10", JsonProvider.provider().createValue(java.math.BigDecimal.TEN).toString());
        assertEquals("7", JsonProvider.provider().createValue(java.math.BigInteger.valueOf(7)).toString());
    }
}
