import java.net.InetAddress;
import java.net.MalformedURLException;
import java.net.URI;
import java.net.URISyntaxException;
import java.net.UnknownHostException;
import javax.management.remote.JMXServiceURL;

public class JmxNumericHostProbe {
    public static void main(String[] args) {
        for (String host : new String[] {"::1%2147483648", "::1%4294967296", "::1%",
                "::ffff:127.0.0.1%1", "::ffff:127.0.0.01", "::ffff:0127.00.0.1",
                "::ffff:0127.000.000.001", "::ffff:127.1", "::ffff:127.0.0.0001",
                "::ffff:127.0.0.000000001", "2001:db8::010.002.0.1", "00000::1",
                "0000ffff::0001", "10000::1", "::ffff:256.0.1.1", "::ffff:127..0.1", "::1"}) {
            System.out.println(host);
            try {
                System.out.println(new JMXServiceURL("rmi", host, 0));
            } catch (MalformedURLException e) {
                System.out.println(e.getMessage() + "/" + (e.getCause() instanceof UnknownHostException));
            }
            try {
                System.out.println(new URI("http://[" + host + "]/").getHost());
            } catch (URISyntaxException e) {
                System.out.println("bad URI");
            }
            try {
                System.out.println(InetAddress.getByName("[" + host + "]").getHostAddress());
            } catch (UnknownHostException e) {
                System.out.println("bad address");
            }
        }
    }
}
