import java.net.HttpURLConnection;
import java.net.URL;

// No connection is opened. Exercise the native transport map, including
// operations after a failed write, without assuming a particular capacity.
public class HttpHeaderCapacityProbe {
    public static void main(String[] args) throws Exception {
        HttpURLConnection c = (HttpURLConnection) new URL("http://localhost/").openConnection();
        c.addRequestProperty("X-Keep", "first");
        for (int i = 0; i < 65536; ++i) {
            String key = "X-Field-" + i;
            try {
                c.addRequestProperty(key, "v");
            } catch (IllegalArgumentException full) {
                if (i < 1024 || c.getRequestProperty(key) != null
                        || !"first".equals(c.getRequestProperty("x-keep")))
                    throw new AssertionError("partial write or premature failure");
                try {
                    c.setRequestProperty(key, "bad");
                    throw new AssertionError("set accepted new name");
                } catch (IllegalArgumentException expected) {}
                c.addRequestProperty("X-Keep", "next");
                c.setRequestProperty("x-keep", "last");
                if (!"last".equals(c.getRequestProperty("X-Keep")))
                    throw new AssertionError("existing name not writable");
                System.out.println("capacity failure recovered");
                return;
            }
        }
        throw new AssertionError("transport capacity not reached");
    }
}
