import java.rmi.registry.LocateRegistry;
import java.rmi.registry.Registry;
import java.util.*;
import javax.management.*;
import javax.management.remote.*;
import javax.management.remote.rmi.*;
import javax.security.auth.Subject;

// OpenJDK-only server. Both the registry and the connector bind to IPv4 loopback.
public class JmxExternalServer {
    public interface CounterMBean {
        int getCount();
        void setCount(int count);
        int add(int delta);
        void expire() throws java.io.IOException;
    }
    public static class Counter extends NotificationBroadcasterSupport implements CounterMBean {
        // This fixture serves exactly one client at a time. Close the exported
        // connection while leaving the registry, RMIServer and MBeans alive.
        volatile RMIConnection current;
        public void expire() throws java.io.IOException {
            java.rmi.server.UnicastRemoteObject.unexportObject(current, true);
        }
        private int count;
        public int getCount() { return count; }
        public void setCount(int value) { count = value; }
        public int add(int delta) {
            count += delta;
            sendNotification(new Notification("counter.add", this, 1L, Integer.toString(count)));
            return count;
        }
    }
    public static void main(String[] args) throws Exception {
        RmiListServer directory = new RmiListServer();
        java.rmi.server.RMIServerSocketFactory endpoint = new RmiListServer();
        java.rmi.server.RMIClientSocketFactory client = null;
        if (args.length > 0) {
            // Keep the bootstrap registry plain. Both RMIServer and the
            // RMIConnection returned by newClient must use mutual TLS.
            javax.net.ssl.SSLContext context = SslRmiHandshakeProbe.context("server", false);
            endpoint = port -> {
                javax.net.ssl.SSLServerSocket socket = (javax.net.ssl.SSLServerSocket)
                        context.getServerSocketFactory().createServerSocket(port, 50,
                                java.net.InetAddress.getByName("127.0.0.1"));
                socket.setNeedClientAuth(true);
                return socket;
            };
            client = new javax.rmi.ssl.SslRMIClientSocketFactory();
        }
        Registry registry = LocateRegistry.createRegistry(0, null, directory);
        MBeanServer beans = MBeanServerFactory.newMBeanServer("remote");
        Counter counter = new Counter();
        beans.registerMBean(counter, new ObjectName("remote:type=Counter"));
        Map<String,Object> env = new HashMap<>();
        env.put(RMIConnectorServer.RMI_SERVER_SOCKET_FACTORY_ATTRIBUTE, endpoint);
        env.put("jmx.remote.rmi.server.credentials.filter.pattern", "!java.lang.Integer");
        env.put(JMXConnectorServer.AUTHENTICATOR, (JMXAuthenticator) value -> {
            if (args.length > 0 && value instanceof String[]
                    && Arrays.equals((String[]) value, new String[]{"plain-connection", "local"})) {
                Subject test = new Subject();
                test.getPrincipals().add(new JMXPrincipal("plain-connection"));
                return test;
            }
            if (!(value instanceof String[]) ||
                    !Arrays.equals((String[])value, new String[]{"probe", "local"}))
                throw new SecurityException("missing test credentials");
            return new Subject();
        });
        RMIJRMPServerImpl stub = new RMIJRMPServerImpl(0, client, endpoint, env) {
            protected RMIConnection makeClient(String id, Subject subject) throws java.io.IOException {
                if (!subject.getPrincipals().contains(new JMXPrincipal("plain-connection"))) {
                    return counter.current = super.makeClient(id, subject);
                }
                // The registry returned a TLS server. Its connection must be
                // checked independently before the first JMX operation.
                RMIConnection connection = new RMIConnectionImpl(this, id, null, subject, env);
                java.rmi.server.UnicastRemoteObject.exportObject(connection, 0, null, new RmiListServer());
                return connection;
            }
        };
        RMIConnectorServer server = new RMIConnectorServer(
                new JMXServiceURL("service:jmx:rmi://127.0.0.1"), env, stub, beans);
        // Deny a single operation on the server side after successful login.
        MBeanServerForwarder guard = (MBeanServerForwarder) java.lang.reflect.Proxy.newProxyInstance(
                JmxExternalServer.class.getClassLoader(), new Class<?>[]{MBeanServerForwarder.class},
                (proxy, method, arguments) -> {
                    if ("setMBeanServer".equals(method.getName())) return null;
                    if ("getMBeanServer".equals(method.getName())) return beans;
                    if ("unregisterMBean".equals(method.getName())) throw new SecurityException("denied");
                    try {
                        return method.invoke(beans, arguments);
                    } catch (java.lang.reflect.InvocationTargetException ex) {
                        throw ex.getCause();
                    }
                });
        server.setMBeanServerForwarder(guard);
        server.start();
        registry.bind("jmxrmi", stub.toStub());
        System.out.println(directory.port);
        System.out.flush();
        Thread.sleep(1200000);
        server.stop();
    }
}
