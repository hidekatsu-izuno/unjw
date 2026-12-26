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
    }
    public static class Counter extends NotificationBroadcasterSupport implements CounterMBean {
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
        RmiListServer directory = new RmiListServer(), endpoint = new RmiListServer();
        Registry registry = LocateRegistry.createRegistry(0, null, directory);
        MBeanServer beans = MBeanServerFactory.newMBeanServer("remote");
        beans.registerMBean(new Counter(), new ObjectName("remote:type=Counter"));
        Map<String,Object> env = new HashMap<>();
        env.put(RMIConnectorServer.RMI_SERVER_SOCKET_FACTORY_ATTRIBUTE, endpoint);
        env.put("jmx.remote.rmi.server.credentials.filter.pattern", "!java.lang.Integer");
        env.put(JMXConnectorServer.AUTHENTICATOR, (JMXAuthenticator) value -> {
            if (!(value instanceof String[]) ||
                    !Arrays.equals((String[])value, new String[]{"probe", "local"}))
                throw new SecurityException("missing test credentials");
            return new Subject();
        });
        RMIJRMPServerImpl stub = new RMIJRMPServerImpl(0, null, endpoint, env);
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
