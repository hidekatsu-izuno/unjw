// SPDX-License-Identifier: Apache-2.0

package others;

import jakarta.json.Json;
import jakarta.json.JsonArray;
import jakarta.json.JsonObject;
import org.junit.jupiter.api.Test;

import static org.junit.jupiter.api.Assertions.*;

class JsonAccessTest {
    private static JsonObject sample() {
        return Json.createObjectBuilder().add("yes", true).add("no", false)
                .add("text", "hello").addNull("empty").build();
    }

    @Test
    void booleansRequireABooleanValue() {
        JsonObject object = sample();
        assertTrue(object.getBoolean("yes"));
        assertFalse(object.getBoolean("no"));
        assertThrows(ClassCastException.class, () -> object.getBoolean("text"));
        assertThrows(ClassCastException.class, () -> object.getBoolean("empty"));
        assertThrows(NullPointerException.class, () -> object.getBoolean("missing"));
    }

    @Test
    void explicitNullDiffersFromMissingKey() {
        JsonObject object = sample();
        assertTrue(object.isNull("empty"));
        assertFalse(object.isNull("no"));
        assertThrows(NullPointerException.class, () -> object.isNull("missing"));
        assertEquals("hello", object.getJsonString("text").getString());
        assertNull(object.getJsonString("missing"));
        assertThrows(ClassCastException.class, () -> object.getJsonString("empty"));
    }

    @Test
    void arrayDefaultDoesNotChangeTypedAccess() {
        JsonArray values = Json.createArrayBuilder().add("first").addNull().add(3).build();
        assertEquals("first", values.getJsonString(0).getString());
        assertEquals("first", values.getString(0, "fallback"));
        assertEquals("fallback", values.getString(1, "fallback"));
        assertEquals("fallback", values.getString(2, "fallback"));
        assertThrows(ClassCastException.class, () -> values.getJsonString(2));
        assertThrows(IndexOutOfBoundsException.class, () -> values.getJsonString(3));
    }
}
