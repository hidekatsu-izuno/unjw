import java.io.*;
import java.util.Base64;
import javax.management.remote.JMXServiceURL;

public final class JmxUrlWireProbe {
    static byte[] encode(JMXServiceURL url) throws IOException {
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        try (ObjectOutputStream out = new ObjectOutputStream(bytes)) {
            out.writeObject(url);
            out.writeObject(url);
            out.writeObject(url.getHost());
            out.writeObject(url.getURLPath());
        }
        return bytes.toByteArray();
    }

    private static void read(byte[] bytes) throws Exception {
        try (ObjectInputStream in = new ObjectInputStream(new ByteArrayInputStream(bytes))) {
            JMXServiceURL url = (JMXServiceURL) in.readObject();
            boolean same = in.readObject() == url;
            boolean host = in.readObject() == url.getHost();
            boolean path = in.readObject() == url.getURLPath();
            System.out.println(url + "|" + url.getProtocol() + "|" + url.getPort()
                    + "|" + url.hashCode() + "|" + same + "|" + host + "|" + path);
        } catch (InvalidObjectException bad) {
            System.out.println("invalid " + bad.getMessage());
        }
    }

    public static void main(String[] args) throws Exception {
        if (args.length == 0) {
            for (JMXServiceURL url : new JMXServiceURL[]{
                    new JMXServiceURL("service:jmx:rmi:///jndi/rmi://localhost:9999/server"),
                    new JMXServiceURL("RMI", "Host", 70000, "/日本語"),
                    new JMXServiceURL("iiop", "[::1]", 42, ";a"),
                    new JMXServiceURL("service:jmx:rmi://[fe80::1%3]")}) {
                url.toString();
                System.out.println(Base64.getEncoder().encodeToString(encode(url)));
            }
        } else if ("scope".equals(args[0])) {
            for (String name : new String[]{"::1%lo", "fe80::1%lo", "::1%no_such_interface_42", "::1%3"}) {
                try {
                    System.out.println(new JMXServiceURL("rmi", name, 0));
                } catch (java.net.MalformedURLException e) {
                    System.out.println(e.getMessage());
                }
            }
        } else {
            for (String data : args) read(Base64.getDecoder().decode(data));
        }
    }
}
