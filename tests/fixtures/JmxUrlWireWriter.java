import java.lang.reflect.Field;
import java.util.Base64;
import javax.management.remote.JMXServiceURL;

// Reference JDK only. Exercise validation of fields that constructors reject.
public final class JmxUrlWireWriter {
    static void change(Object... changes) throws Exception {
        JMXServiceURL url = new JMXServiceURL("rmi", "Host", 42, "/path");
        for (int i = 0; i < changes.length; i += 2) {
            Field field = JMXServiceURL.class.getDeclaredField((String) changes[i]);
            field.setAccessible(true);
            field.set(url, changes[i + 1]);
        }
        System.out.println(Base64.getEncoder().encodeToString(JmxUrlWireProbe.encode(url)));
    }

    public static void main(String[] args) throws Exception {
        byte[] missingPort = JmxUrlWireProbe.encode(new JMXServiceURL("rmi", "Host", 0));
        // Rename the primitive field without changing the rest of the descriptor.
        int offset = new String(missingPort, "ISO-8859-1").indexOf("port");
        if (offset < 0) throw new AssertionError();
        missingPort[offset] = 'x';
        System.out.println(Base64.getEncoder().encodeToString(missingPort));
        change("protocol", "RMI");
        change("protocol", "2Bad");
        change("host", "[::1]");
        change("host", "a_b");
        change("host", "");
        change("port", -1);
        change("urlPath", "missing slash");
        change("host", null);
        change("protocol", null, "host", null, "urlPath", null);
    }
}
