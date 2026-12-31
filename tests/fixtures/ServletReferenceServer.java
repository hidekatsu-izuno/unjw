import java.nio.file.Path;
import org.apache.catalina.Context;
import org.apache.catalina.startup.Tomcat;
import org.apache.coyote.http2.Http2Protocol;
import org.apache.tomcat.util.net.SSLHostConfig;
import org.apache.tomcat.util.net.SSLHostConfigCertificate;

public final class ServletReferenceServer {
    public static void main(String[] args) throws Exception {
        Tomcat server = new Tomcat();
        server.setBaseDir(Path.of(args[0]).toAbsolutePath().toString());
        server.setPort(0);
        server.getConnector().setProperty("address", "127.0.0.1");
        if (args.length > 3 && args[2].equals("--max-accept-languages")) {
            // The same reference server also compiles against older Tomcat APIs.
            var connector = server.getConnector();
            connector.getClass().getMethod("setMaxLocaleCount", int.class)
                    .invoke(connector, Integer.parseInt(args[3]));
        }
        boolean tls = args.length > 2 && args[2].equals("--tls");
        if (tls) {
            SSLHostConfig config = new SSLHostConfig();
            SSLHostConfigCertificate certificate = new SSLHostConfigCertificate(
                    config, SSLHostConfigCertificate.Type.RSA);
            certificate.setCertificateFile(args[3]);
            certificate.setCertificateKeyFile(args[4]);
            config.addCertificate(certificate);
            var connector = server.getConnector();
            connector.setProperty("SSLEnabled", "true");
            connector.setScheme("https");
            connector.setSecure(true);
            connector.addSslHostConfig(config);
            connector.addUpgradeProtocol(new Http2Protocol());
        }
        boolean listeners = args.length > 2 && args[2].equals("--listeners");
        boolean controlledStop = args.length > 2 &&
                (args[2].equals("--listener-failure") || args[2].equals("--lifecycle"));
        if (listeners || controlledStop) {
            server.enableNaming();
        }
        String mount = args.length > 3 && args[2].equals("--context-path") ? args[3] : "";
        Context root = server.addWebapp(mount, Path.of(args[1]).toAbsolutePath().toString());
        Path tags = Path.of(args[1]).resolveSibling("reference-jstl.path");
        if (java.nio.file.Files.isRegularFile(tags)) {
            var resources = new org.apache.catalina.webresources.StandardRoot(root);
            // Jasper scans the server classpath for TLDs. Let the webapp
            // resolve the same implementation classes before its parent.
            resources.addPostResources(new org.apache.catalina.webresources.JarResourceSet(
                    resources, "/WEB-INF/classes",
                    java.nio.file.Files.readString(tags).strip(), "/"));
            root.setResources(resources);
        }
        if (args.length > 2 && args[2].equals("--declare-roles")) {
            for (String role : new String[] {"reader", "writer", "after", "base", "**", "annotated", "listener"}) {
                String user = role.equals("**") ? "stars" : role;
                server.addUser(user, "fixture");
                server.addRole(user, role);
            }
        }
        server.start();
        if (!root.getState().isAvailable() || server.getConnector().getLocalPort() <= 0) {
            server.stop();
            throw new IllegalStateException("WAR did not start");
        }
        System.out.println("Serving HTTP on " + (tls ? "https" : "http")
                + "://127.0.0.1:" + server.getConnector().getLocalPort() + "/");
        if (controlledStop || (args.length > 2 && args[2].equals("--jsp-hooks"))) {
            System.in.read();
            server.stop();
            return;
        }
        if (listeners) {
            Runtime.getRuntime().addShutdownHook(new Thread(() -> {
                try {
                    server.stop();
                } catch (Exception e) {
                    throw new IllegalStateException(e);
                }
            }));
        }
        server.getServer().await();
    }
}
