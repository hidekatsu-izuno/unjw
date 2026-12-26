import java.nio.ByteBuffer;
import java.security.Security;
import javax.net.ssl.*;

public class TlsDisabledProbe {
    static final String PROPERTY = "jdk.tls.disabledAlgorithms";
    static void probe(SSLContext context, String version, String suite) throws Exception {
        SSLEngine engine = context.createSSLEngine("localhost", 443);
        engine.setUseClientMode(true);
        engine.setEnabledProtocols(new String[] { version });
        engine.setEnabledCipherSuites(new String[] { suite });
        try {
            engine.beginHandshake();
            SSLEngineResult result = engine.wrap(ByteBuffer.allocate(0), ByteBuffer.allocate(32768));
            if (result.bytesProduced() == 0) throw new AssertionError(result);
            System.out.println(version + " " + suite + " offered");
        } catch (SSLException denied) {
            System.out.println(version + " " + suite + " blocked");
        }
    }
    static void run(SSLContext context) throws Exception {
        probe(context, "TLSv1.2", "TLS_ECDHE_RSA_WITH_AES_128_GCM_SHA256");
        probe(context, "TLSv1.3", "TLS_AES_128_GCM_SHA256");
        probe(context, "TLSv1.3", "TLS_AES_256_GCM_SHA384");
    }
    public static void main(String[] args) throws Exception {
        if (args.length > 0) Security.setProperty(PROPERTY, args[0]);
        SSLContext context = SSLContext.getInstance("TLS");
        context.init(null, null, null);
        run(context);
        // unjw checks the current policy when a new handshake starts.
        if (args.length > 1) {
            Security.setProperty(PROPERTY, args[1]);
            run(context);
        }
    }
}
