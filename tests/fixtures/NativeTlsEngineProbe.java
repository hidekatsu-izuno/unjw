import java.nio.ByteBuffer;
import javax.net.ssl.SSLContext;
import javax.net.ssl.SSLEngine;
import javax.net.ssl.SSLEngineResult;
import javax.net.ssl.SSLHandshakeException;

public class NativeTlsEngineProbe {
    static void start(String... protocols) throws Exception {
        SSLEngine engine = SSLContext.getDefault().createSSLEngine("example.org", 443);
        engine.setUseClientMode(true);
        javax.net.ssl.SSLParameters parameters = engine.getSSLParameters();
        parameters.setEndpointIdentificationAlgorithm("HTTPS");
        parameters.setProtocols(protocols);
        engine.setSSLParameters(parameters);
        engine.beginHandshake();
        ByteBuffer output = ByteBuffer.allocate(32768);
        SSLEngineResult result = engine.wrap(ByteBuffer.allocate(0), output);
        if (result.getStatus() != SSLEngineResult.Status.OK ||
                result.bytesProduced() < 5 || output.get(0) != 22)
            throw new AssertionError("missing ClientHello");
    }

    public static void main(String[] args) throws Exception {
        start("TLSv1.2");
        start("TLSv1.3", "TLSv1.2");
        boolean apple = args.length == 1 && "macOS".equals(args[0]);
        try {
            start("TLSv1.3");
            if (apple) throw new AssertionError("expected TLS 1.3 rejection");
        } catch (SSLHandshakeException expected) {
            if (!apple) throw expected;
        }
        System.out.println("protocol checks passed");
    }
}
