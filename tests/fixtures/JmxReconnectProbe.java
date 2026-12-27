import java.io.IOException;
import java.rmi.NoSuchObjectException;
import java.util.Map;
import java.util.HashMap;
import java.util.Hashtable;
import javax.naming.Context;
import javax.naming.InitialContext;
import javax.naming.NamingException;
import javax.naming.spi.InitialContextFactory;
import javax.management.*;
import javax.management.remote.*;
import javax.management.remote.rmi.*;
import javax.security.auth.Subject;

public class JmxReconnectProbe {
    static class Endpoint extends JmxClientNotificationsProbe.Endpoint {
        int calls;
        int writes;
        Object expectedCredentials;
        int connections;
        String failure;
        Endpoint(String failure) { this.failure = failure; }
        public RMIConnection newClient(Object credentials) throws IOException {
            if (credentials != expectedCredentials) throw new AssertionError("unexpected credentials");
            int id = ++connections;
            if (id > 1 && failure.equals("refused")) throw new IOException("refused");
            return new RMIConnectionImpl(local, "connection-" + id, null, null, null) {
                public NotificationResult fetchNotifications(long seq, int count, long timeout)
                        throws IOException {
                    return super.fetchNotifications(seq, count, Math.min(50L, timeout));
                }
                public void unregisterMBean(ObjectName name, Subject subject)
                        throws IOException, InstanceNotFoundException, MBeanRegistrationException {
                    writes++;
                    if (failure.equals("stale-write") && id == 1) throw new NoSuchObjectException("gone");
                    super.unregisterMBean(name, subject);
                    if (failure.equals("committed")) throw new IOException("reply lost");
                }
                public String getDefaultDomain(Subject s) throws IOException {
                    calls++;
                    if (failure.equals("wrapped") || failure.equals("wrapped-runtime")) {
                        if (calls > 1) return super.getDefaultDomain(s);
                        if (failure.equals("wrapped")) throw new java.rmi.ServerException("outer", new IOException("inner"));
                        throw new java.rmi.ServerException("outer", new IllegalStateException("runtime"));
                    }
                    if ((failure.equals("transient") || failure.equals("healthy")) && calls == 1) throw new IOException("transient");
                    if ((id == 1 && !failure.equals("healthy") && !failure.equals("committed")) || failure.equals("twice")) throw new NoSuchObjectException("gone");
                    return super.getDefaultDomain(s);
                }
            };
        }
    }
    public static class Factory implements InitialContextFactory {
        static Endpoint endpoint;
        static int lookups;
        public Context getInitialContext(Hashtable<?, ?> env) throws NamingException {
            if (!endpoint.failure.equals("protected")) System.out.println("directory=" + env.get("site") + "/" + env.get("override"));
            return new InitialContext(true) {
                public Object lookup(String name) {
                    lookups++;
                    if (!endpoint.failure.equals("protected")) System.out.println("lookup=" + name);
                    return endpoint;
                }
            };
        }
    }
    static class Events implements NotificationListener {
        public void handleNotification(Notification n, Object data) {
            JMXConnectionNotification event = (JMXConnectionNotification)n;
            System.out.println(event.getType() + " " + event.getConnectionId() + " "
                    + event.getSequenceNumber() + " " + event.getMessage());
        }
    }
    static void check(String mode) throws Exception {
        Endpoint endpoint = new Endpoint(mode);
        MBeanServer server = MBeanServerFactory.newMBeanServer("example");
        var source = new JmxClientNotificationsProbe.Source();
        ObjectName name = new ObjectName("sample:type=Source");
        server.registerMBean(source, name);
        endpoint.local.setMBeanServer(server);
        System.out.println(mode);
        boolean directory = mode.equals("directory");
        Map<String, Object> base = new HashMap<>();
        Map<String, Object> overrides = new HashMap<>();
        overrides.put("jmx.remote.x.client.connection.check.period", 0L);
        if (mode.equals("credentials")) {
            endpoint.expectedCredentials = new String[]{"user", "test"};
            overrides.put(JMXConnector.CREDENTIALS, endpoint.expectedCredentials);
        }
        if (directory) {
            Factory.endpoint = endpoint;
            base.put(Context.INITIAL_CONTEXT_FACTORY, Factory.class.getName());
            base.put("site", "original");
            overrides.put("override", "initial");
        }
        try (RMIConnector connector = directory
                ? new RMIConnector(new JMXServiceURL("service:jmx:rmi:///jndi/local"), base)
                : new RMIConnector(endpoint, null)) {
            connector.addConnectionNotificationListener(new Events(), null, null);
            connector.connect(overrides);
            base.put("site", "changed");
            overrides.put("override", "changed");
            var view = connector.getMBeanServerConnection();
            var listener = new JmxClientNotificationsProbe.Receiver();
            if (mode.equals("notifications")) {
                view.addNotificationListener(name, listener, null, listener.first);
                view.addNotificationListener(name, listener, null, listener.second);
                source.emit("allowed");
                listener.await(1, 1);
            }
            boolean write = mode.equals("committed") || mode.equals("stale-write");
            try {
                if (write) view.unregisterMBean(name);
                else System.out.println("domain=" + view.getDefaultDomain());
            } catch (IOException | IllegalStateException e) {
                System.out.println(e.getClass().getName() + ":" + e.getMessage());
            }
            if (write) {
                System.out.println("writes=" + endpoint.writes + " present=" + server.isRegistered(name));
                if (server.isRegistered(name) || endpoint.writes != (mode.equals("committed") ? 1 : 2))
                    throw new AssertionError(mode);
            }
            System.out.println("connections=" + endpoint.connections + " calls=" + endpoint.calls);
            try { System.out.println("id=" + connector.getConnectionId()); }
            catch (IOException e) { System.out.println("id failed"); }
            if (mode.equals("notifications")) {
                Thread.sleep(300);
                source.emit("allowed");
                listener.await(2, 2);
                view.removeNotificationListener(name, listener, null, listener.first);
                source.emit("allowed");
                listener.await(2, 3);
                view.removeNotificationListener(name, listener);
            }
        } finally {
            endpoint.local.close();
        }
    }
    static void noCredentialRediscovery(String key) throws Exception {
        Endpoint endpoint = new Endpoint("protected");
        endpoint.local.setMBeanServer(MBeanServerFactory.newMBeanServer("example"));
        Factory.endpoint = endpoint;
        Factory.lookups = 0;
        Object credentials = new String[]{"user", "test"};
        if (key.equals(JMXConnector.CREDENTIALS)) endpoint.expectedCredentials = credentials;
        try (RMIConnector connector = new RMIConnector(new JMXServiceURL("service:jmx:rmi:///jndi/local"),
                Map.of(Context.INITIAL_CONTEXT_FACTORY, Factory.class.getName(), key, credentials))) {
            connector.connect();
            try {
                connector.getMBeanServerConnection().getDefaultDomain();
                throw new AssertionError("unexpected authenticated reconnect");
            } catch (NoSuchObjectException expected) {
                if (Factory.lookups != 1 || endpoint.connections != 1) throw new AssertionError(key);
            }
        } finally {
            endpoint.local.close();
        }
    }
    public static void main(String[] args) throws Exception {
        if (args.length > 0) {
            noCredentialRediscovery(JMXConnector.CREDENTIALS);
            noCredentialRediscovery(Context.SECURITY_CREDENTIALS);
        }
        for (String mode : new String[]{"normal", "twice", "refused", "transient", "healthy", "credentials", "wrapped", "wrapped-runtime", "directory", "committed", "stale-write", "notifications"}) check(mode);
    }
}
