import java.awt.RenderingHints;
import java.util.Map;
import java.util.Set;

// JDK-4220611
public class RenderingHintsEqualityProbe extends RenderingHints {
    private final RenderingHints values = new RenderingHints(KEY_RENDERING, VALUE_RENDER_QUALITY);

    RenderingHintsEqualityProbe() { super(null); }

    public int size() { return values.size(); }
    public boolean isEmpty() { return values.isEmpty(); }
    public boolean containsKey(Object key) { return values.containsKey(key); }
    public Object get(Object key) { return values.get(key); }
    public Set<Map.Entry<Object, Object>> entrySet() { return values.entrySet(); }
    public boolean equals(Object o) { return values.equals(o); }
    public int hashCode() { return values.hashCode(); }

    public static void main(String[] args) {
        RenderingHints plain = new RenderingHints(KEY_RENDERING, VALUE_RENDER_QUALITY);
        RenderingHints custom = new RenderingHintsEqualityProbe();
        if (!plain.equals(custom) || !custom.equals(plain) || !custom.equals(custom))
            throw new AssertionError("delegated hints");
        plain.clear();
        if (plain.equals(custom)) throw new AssertionError("empty hints");
    }
}
