import java.rmi.registry.LocateRegistry;
import java.util.*;
import javax.management.*;
import javax.management.remote.*;
import javax.management.remote.rmi.*;

public class JmxExternalProbe {
    static class Listener implements NotificationListener {
        volatile String value;
        public void handleNotification(Notification n, Object handback) {
            if (handback == this) value = n.getType() + "/" + n.getMessage();
        }
    }
    public static void main(String[] args) throws Exception {
        JMXConnector client;
        if ("registry".equals(args[1])) {
            RMIServer stub = (RMIServer) LocateRegistry.getRegistry(
                    "127.0.0.1", Integer.parseInt(args[0])).lookup("jmxrmi");
            client = new RMIConnector(stub, null);
        } else {
            JMXServiceURL url = new JMXServiceURL("service:jmx:rmi:///jndi/rmi://127.0.0.1:"
                    + args[0] + "/jmxrmi");
            client = JMXConnectorFactory.newJMXConnector(url, null);
        }
        try {
            client.connect();
            throw new AssertionError("anonymous connection accepted");
        } catch (SecurityException expected) {
            System.out.println("authentication required");
        }
        Map<String,Object> env = new HashMap<>();
        env.put("jmx.remote.x.check.stub", "true");
        if (args.length < 3) {
            // A plain stub must be rejected before server authentication.
            try {
                client.connect(env);
                throw new AssertionError("unchecked plain stub");
            } catch (SecurityException expected) {
                System.out.println(expected.getMessage());
            }
            env.clear();
        }
        env.put(JMXConnector.CREDENTIALS, Integer.valueOf(7));
        try {
            client.connect(env);
            throw new AssertionError("credential passed the server filter");
        } catch (java.io.IOException rejected) {
            Throwable cause = rejected;
            while (cause.getCause() != null) cause = cause.getCause();
            if (!(cause instanceof java.io.InvalidClassException)) throw rejected;
            System.out.println("credential filtered");
        }
        if (args.length >= 3) {
            env.put(JMXConnector.CREDENTIALS, new String[]{"plain-connection", "local"});
            try {
                client.connect(env);
                throw new AssertionError("accepted plain connection from TLS server");
            } catch (SecurityException expected) {
                System.out.println("connection rejected " + expected.getMessage());
            }
        }
        env.put(JMXConnector.CREDENTIALS, new String[]{"probe", "local"});
        env.put("jmx.remote.x.client.connection.check.period", 0L);
        env.put("jmx.remote.x.notification.fetch.timeout", 100L);
        client.connect(env);
        try {
            MBeanServerConnection remote = client.getMBeanServerConnection();
            ObjectName name = new ObjectName("remote:type=Counter");
            System.out.println(remote.getDefaultDomain());
            System.out.println(remote.isRegistered(name));
            try {
                remote.unregisterMBean(name);
                throw new AssertionError("unauthorized operation accepted");
            } catch (SecurityException expected) {
                System.out.println("permission denied");
            }
            remote.setAttribute(name, new Attribute("Count", 37));
            System.out.println(remote.getAttribute(name, "Count"));
            Listener listener = new Listener();
            remote.addNotificationListener(name, listener, null, listener);
            System.out.println(remote.invoke(name, "add", new Object[]{5}, new String[]{"int"}));
            System.out.println(remote.getAttribute(name, "Count"));
            for (int i = 0; listener.value == null && i < 200; i++) Thread.sleep(25);
            if (!"counter.add/42".equals(listener.value)) throw new AssertionError(listener.value);
            System.out.println(listener.value);
            if ("registry".equals(args[1])) {
                String firstId = client.getConnectionId();
                listener.value = null;
                remote.invoke(name, "expire", new Object[0], new String[0]);
                if (!"remote".equals(remote.getDefaultDomain()) || firstId.equals(client.getConnectionId()))
                    throw new AssertionError("connection was not replaced");
                System.out.println("reconnected");
                // Allow an outstanding fetch on the old stub to finish before
                // publishing to the new subscription.
                Thread.sleep(300);
                System.out.println(remote.invoke(name, "add", new Object[]{1}, new String[]{"int"}));
                for (int i = 0; listener.value == null && i < 200; i++) Thread.sleep(25);
                if (!"counter.add/43".equals(listener.value)) throw new AssertionError(listener.value);
                System.out.println(listener.value);
            }
            remote.removeNotificationListener(name, listener);
        } finally {
            client.close();
        }
        try {
            client.getMBeanServerConnection();
            throw new AssertionError("connection still available");
        } catch (java.io.IOException closed) {
            System.out.println("closed");
        }
    }
}
