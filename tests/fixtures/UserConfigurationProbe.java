import java.io.File;
import java.net.InetSocketAddress;
import java.net.Proxy;
import java.net.ProxySelector;
import java.net.URI;
import java.util.logging.LogManager;
import javax.xml.XMLConstants;
import javax.xml.transform.TransformerFactory;

public class UserConfigurationProbe {
    public static void main(String[] args) throws Exception {
        String dir = args[0];
        if (args.length > 2 && "check-home".equals(args[2])) {
            String actual = System.getProperty("java.home");
            if (!args[1].equals(actual))
                throw new AssertionError("expected " + args[1] + ", got " + actual);
        }
        for (String root : new String[] {System.getProperty("java.home"), args[1]}) {
            for (String name : new String[] {"logging", "net", "jaxp"}) {
                File path = new File(root + "/" + dir + "/" + name + ".properties");
                boolean visible = args.length > 2 && "visible".equals(args[2]) && root.equals(System.getProperty("java.home"));
                if (path.exists() != visible) throw new AssertionError(path);
            }
        }
        System.setProperty("java.home", "/other");
        LogManager manager = LogManager.getLogManager();
        manager.readConfiguration();
        System.out.println(manager.getProperty("custom"));
        Proxy proxy = ProxySelector.getDefault().select(URI.create("http://origin.invalid/")).get(0);
        System.out.println(proxy == Proxy.NO_PROXY ? "direct"
                : ((InetSocketAddress) proxy.address()).getHostString());
        TransformerFactory factory = TransformerFactory.newInstance();
        System.out.println(factory.getAttribute(XMLConstants.ACCESS_EXTERNAL_STYLESHEET));
    }
}
