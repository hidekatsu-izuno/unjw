import java.net.Proxy;
import java.net.ProxySelector;
import java.net.URI;
import java.util.logging.LogManager;
import javax.xml.XMLConstants;
import javax.xml.transform.TransformerFactory;

public class ConfigurationAccessProbe {
    private static int query(String api, URI uri) {
        switch (api) {
            case "logging":
                return "yes".equals(LogManager.getLogManager().getProperty("test.loaded")) ? 1 : 0;
            case "net":
                return ProxySelector.getDefault().select(uri).get(0) == Proxy.NO_PROXY ? 0 : 1;
            case "jaxp":
                return "file".equals(TransformerFactory.newInstance()
                    .getAttribute(XMLConstants.ACCESS_EXTERNAL_STYLESHEET)) ? 1 : 0;
            case "security":
                return "hidden".equals(java.security.Security.getProperty("keystore.type")) ? 1 : 0;
            case "none":
                return 0;
            default:
                throw new AssertionError(api);
        }
    }

    public static void main(String[] args) {
        URI uri = args[0].equals("net") ? URI.create("http://origin.invalid/") : null;
        long start = System.nanoTime();
        int first = query(args[0], uri);
        long ready = System.nanoTime();
        int sum = 0;
        for (int i = 0; i < 64; i++) sum += query(args[0], uri);
        long end = System.nanoTime();
        if (sum != first * 64) throw new AssertionError("value changed");
        System.out.println(first + " " + (ready - start) + " " + (end - ready) / 64);
    }
}
