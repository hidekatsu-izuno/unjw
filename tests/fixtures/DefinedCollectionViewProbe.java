import java.io.InputStream;
import java.lang.invoke.MethodHandles;
import java.util.Iterator;
import java.util.LinkedHashMap;
import java.util.Map;
import java.util.NoSuchElementException;

public final class DefinedCollectionViewProbe {
    public static final class Body {
        private static final Map<String, String> values = new LinkedHashMap<>();

        public static Object iterator(boolean nested) {
            values.clear();
            values.put("first", "a");
            values.put("second", "b");
            Object it = values.entrySet().iterator();
            return nested ? new Object[] { it } : it;
        }

        public static String contents() {
            return values.get("first") + ":" + values.containsKey("second");
        }
    }

    @SuppressWarnings("unchecked")
    private static void check(Class<?> body, boolean nested) throws Exception {
        Object result = body.getMethod("iterator", boolean.class).invoke(null, nested);
        Object value = nested ? ((Object[]) result)[0] : result;
        System.out.println("iterator:" + (value instanceof Iterator));
        Iterator<?> it = (Iterator<?>) value;
        System.out.println("ready:" + it.hasNext());
        Map.Entry<String, String> entry = (Map.Entry<String, String>) it.next();
        System.out.println(entry.getKey() + ":" + entry.setValue("changed") + ":" + entry.getValue());
        System.out.println(((Map.Entry<?, ?>) it.next()).getKey());
        it.remove();
        System.out.println("after:" + body.getMethod("contents").invoke(null) + ":" + it.hasNext());
        try {
            it.next();
            throw new AssertionError("expected exhausted iterator");
        } catch (NoSuchElementException expected) {
            System.out.println("exhausted");
        }
    }

    public static void main(String[] args) throws Exception {
        try (InputStream in = DefinedCollectionViewProbe.class.getResourceAsStream("/view-body.bin")) {
            Class<?> body = MethodHandles.lookup().defineHiddenClass(in.readAllBytes(), false).lookupClass();
            check(body, false);
            check(body, true);
        }
    }
}
