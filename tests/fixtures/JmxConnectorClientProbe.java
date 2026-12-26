import java.io.IOException;
import java.util.*;
import javax.management.*;
import javax.management.remote.*;
import javax.management.remote.rmi.*;

public class JmxConnectorClientProbe {
    public interface SampleMBean {
        int getValue();
        void setValue(int v);
        int plus(int n);
    }
    public static class Sample implements SampleMBean {
        private int value;
        public int getValue() { return value; }
        public void setValue(int v) { value = v; }
        public int plus(int n) { return value + n; }
    }
    static class Endpoint implements RMIServer {
        final JmxRmiServerProbe.Local local = new JmxRmiServerProbe.Local();
        Endpoint() { local.setMBeanServer(MBeanServerFactory.newMBeanServer("example")); }
        public String getVersion() { return "1.0"; }
        public RMIConnection newClient(Object credentials) throws IOException {
            System.out.println("credentials=" + credentials);
            return local.makeClient("local-id", null);
        }
    }
    static class ClosingEndpoint extends Endpoint {
        final boolean gone;
        ClosingEndpoint(boolean gone) { this.gone = gone; }
        public RMIConnection newClient(Object credentials) throws IOException {
            return new RMIConnectionImpl(local, "closing", null, null, null) {
                int attempts;
                public void close() throws IOException {
                    System.out.println("attempt " + ++attempts);
                    super.close();
                    if (gone) throw new java.rmi.NoSuchObjectException("already gone");
                    if (attempts == 1) throw new IOException("close failed");
                }
            };
        }
    }
    static void disconnected(JMXConnector client) throws Exception {
        try { client.getConnectionId(); }
        catch (IOException e) { System.out.println(e.getMessage()); }
        try { client.getMBeanServerConnection(); }
        catch (IOException e) { System.out.println(e.getMessage()); }
    }
    @SuppressWarnings({"rawtypes", "unchecked"})
    public static void main(String[] args) throws Exception {
        Endpoint endpoint = new Endpoint();
        String checkStub = "jmx.remote.x.check.stub";
        RMIServer unexpected = (RMIServer) java.lang.reflect.Proxy.newProxyInstance(
                RMIServer.class.getClassLoader(), new Class<?>[]{RMIServer.class},
                (proxy, method, arguments) -> { throw new AssertionError("handler invoked"); });
        try {
            new RMIConnector(unexpected, Map.of(checkStub, "true")).connect();
            throw new AssertionError("accepted unexpected invocation handler");
        } catch (SecurityException expected) {
            System.out.println(expected.getMessage());
        }
        JMXConnector checked = new RMIConnector(endpoint, Map.of(checkStub, "TrUe"));
        try { checked.connect(); }
        catch (SecurityException e) { System.out.println(e.getMessage()); }
        try { checked.connect(Map.of(checkStub, "yes")); }
        catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
        try { checked.connect(Map.of(checkStub, true)); }
        catch (ClassCastException e) { System.out.println("non-string check.stub"); }
        checked.connect(Map.of(checkStub, "FaLsE"));
        System.out.println(checked.getConnectionId());
        checked.close();
        Map<String,Object> env = new HashMap<>();
        env.put(JMXConnector.CREDENTIALS, "original");
        JMXConnector client = new RMIConnector(endpoint, env);
        env.put(JMXConnector.CREDENTIALS, "changed");
        Map bad = Map.of(1, "value");
        try { new RMIConnector(endpoint, bad); }
        catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
        try { client.connect(bad); }
        catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
        disconnected(client);
        NotificationListener listener = (n, handback) -> {
            JMXConnectionNotification event = (JMXConnectionNotification)n;
            System.out.println(event.getType() + "/" + event.getSequenceNumber() + "/" +
                event.getConnectionId() + "/" + event.getMessage() + "/" + handback);
        };
        client.addConnectionNotificationListener(listener, null, "tag");
        client.connect(Map.of(JMXConnector.CREDENTIALS, "override"));
        client.connect();
        System.out.println(client.getConnectionId());
        MBeanServerConnection view = client.getMBeanServerConnection();
        System.out.println(view == client.getMBeanServerConnection());
        System.out.println(view.getDefaultDomain());
        ObjectName name = new ObjectName("test:type=Sample");
        view.createMBean(Sample.class.getName(), name);
        System.out.println(view.isRegistered(name));
        view.setAttribute(name, new Attribute("Value", 40));
        System.out.println(view.getAttribute(name, "Value"));
        System.out.println(view.invoke(name, "plus", new Object[]{2}, new String[]{"int"}));
        System.out.println(view.queryNames(name, null).contains(name));
        view.unregisterMBean(name);
        System.out.println(view.isRegistered(name));
        client.close();
        client.close();
        client.removeConnectionNotificationListener(listener, null, "tag");
        try { client.removeConnectionNotificationListener(listener); }
        catch (ListenerNotFoundException e) { System.out.println("removed"); }
        disconnected(client);
        try { client.connect(); }
        catch (IOException e) { System.out.println(e.getMessage()); }
        RMIConnector other = new RMIConnector(endpoint, env);
        env.clear();
        other.connect();
        other.close();
        System.out.println("closed=" + endpoint.local.closed);
        endpoint.local.close();
        for (boolean gone : new boolean[]{true, false}) {
            ClosingEndpoint closing = new ClosingEndpoint(gone);
            RMIConnector c = new RMIConnector(closing, null);
            c.addConnectionNotificationListener(listener, null, "closing");
            c.connect();
            try {
                c.close();
                System.out.println("closed cleanly");
            } catch (IOException failure) {
                System.out.println(failure.getMessage());
            }
            disconnected(c);
            c.close();
            c.close();
            closing.local.close();
        }
    }
}
