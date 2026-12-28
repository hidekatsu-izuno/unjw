import java.sql.Ref;
import java.util.Collections;
import java.util.Map;
import javax.sql.rowset.serial.SerialRef;

public class OpenJdkSerialRefProbe implements Ref {
    private static final Map<String, Class<?>> TYPES = Collections.singletonMap("TEST", String.class);
    private String value = "first";

    public String getBaseTypeName() { return "TEST"; }
    public Object getObject() { return value; }
    public Object getObject(Map<String, Class<?>> map) {
        if (map.get("TEST") != String.class) throw new AssertionError("type map");
        return "mapped " + value;
    }
    public void setObject(Object obj) { value = (String) obj; }

    public static void main(String[] args) throws Exception {
        SerialRef ref = new SerialRef(new OpenJdkSerialRefProbe());
        if (!"mapped first".equals(ref.getObject(TYPES)) || !"first".equals(ref.getObject()))
            throw new AssertionError("resolution");
        ref.setObject("TEST");
        if (!"mapped TEST".equals(ref.getObject(TYPES))) throw new AssertionError("class returned");
        ref.setObject(null);
        if (!"mapped null".equals(ref.getObject(TYPES))) throw new AssertionError("null update");
    }
}
