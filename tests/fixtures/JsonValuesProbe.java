import jakarta.json.Json;
import jakarta.json.JsonArray;
import jakarta.json.JsonObject;
import jakarta.json.JsonString;
import jakarta.json.JsonValue;
import jakarta.json.stream.JsonGenerator;
import java.io.StringReader;
import java.io.StringWriter;
import java.util.List;
import java.util.function.Function;

public class JsonValuesProbe {
    public static void main(String[] args) {
        StringWriter text = new StringWriter();
        String payload = "abc玉".repeat(8193);
        try (JsonGenerator generator = Json.createGenerator(text)) {
            generator.writeStartArray().write(payload).write(42).writeEnd();
        }
        System.out.println(text.toString().equals("[\"" + payload + "\",42]"));
        JsonObject root = Json.createReader(new StringReader("{\"a/b\":[\"玉\",\"sky\"]}")).readObject();
        JsonObject ordered = Json.createObjectBuilder().add("z", 42).add("玉", root).addNull("n").build();
        JsonObject reordered = Json.createReader(new StringReader(
                "{\"n\":null,\"玉\":{\"a/b\":[\"玉\",\"sky\"]},\"z\":42}")).readObject();
        System.out.println("object equality " + ordered.equals(reordered) + " "
                + (ordered.hashCode() == reordered.hashCode()) + " " + ordered.equals(root));
        JsonObject empty = Json.createObjectBuilder().build();
        JsonObject patched = Json.createDiff(empty, ordered).apply(empty);
        System.out.println("patch equality " + patched.equals(ordered) + " " + ordered.equals(patched));
        JsonArray reversed = Json.createArrayBuilder().add("sky").add("玉").build();
        System.out.println("array order " + root.getJsonArray("a/b").equals(reversed));
        java.util.Map<String, JsonValue> asMap = ordered;
        for (var entry : asMap.entrySet()) {
            System.out.println(entry.getKey() + "=" + entry.getValue().getValueType());
        }
        System.out.println(root.entrySet().iterator().next().getKey());
        System.out.println(ordered.keySet().size() + " " + ordered.values().size());
        try {
            ordered.entrySet().iterator().next().setValue(JsonValue.TRUE);
            throw new AssertionError("mutable entry");
        } catch (UnsupportedOperationException expected) {
            System.out.println("immutable entry");
        }
        JsonArray values = root.getJsonArray("a/b");
        JsonString first = (JsonString) root.getValue("/a~1b/0");
        System.out.println(first.getChars().length() + " " + first.getString());
        System.out.println(first.equals(Json.createValue("玉")) + " " + first.hashCode());
        System.out.println(first.equals("玉") + " " + first.equals(null));
        System.out.println(values.getValue("/1").getValueType().name());
        System.out.println(JsonValue.ValueType.class.isEnum());
        List<JsonString> strings = values.getValuesAs(JsonString.class);
        System.out.println(strings.size() + " " + strings.get(1).getString());
        try {
            strings.clear();
        } catch (UnsupportedOperationException expected) {
            System.out.println("immutable");
        }
        List<String> mapped = values.getValuesAs(JsonString::getString);
        mapped.add("tail");
        System.out.println(mapped.size() + " " + mapped.get(0) + " " + mapped.get(2));
        try {
            JsonValue.EMPTY_JSON_ARRAY.getValuesAs((Function<JsonValue, String>) null);
        } catch (NullPointerException expected) {
            System.out.println("null function");
        }
    }
}
