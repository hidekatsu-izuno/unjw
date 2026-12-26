import javax.net.ssl.SSLContext;

public class JmxExternalTlsProbe {
    public static void main(String[] args) throws Exception {
        SSLContext.setDefault(SslRmiHandshakeProbe.context("client", false));
        JmxExternalProbe.main(new String[]{args[0], args[1], "tls"});
    }
}
