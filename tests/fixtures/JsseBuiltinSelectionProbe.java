import java.security.*;
import javax.net.ssl.*;

public class JsseBuiltinSelectionProbe {
    private static void checkService(Provider provider, String type, String algorithm, Class<?> spi)
            throws Exception {
        Provider.Service service = provider.getService(type, algorithm);
        Object first = service.newInstance(null);
        Object second = service.newInstance(null);
        System.out.println(type + "/" + algorithm + ": "
                + (spi.isInstance(first) && spi.isInstance(second) && first != second));
    }

    public static void main(String[] args) throws Exception {
        Provider p = Security.getProvider("SunJSSE");
        SSLContext base = SSLContext.getDefault();
        SSLContext context = SSLContext.getInstance("TLS", "SunJSSE");
        KeyManagerFactory keys = KeyManagerFactory.getInstance("SunX509", p);
        TrustManagerFactory trust = TrustManagerFactory.getInstance("PKIX", "SunJSSE");
        System.out.println(base == SSLContext.getDefault() && base.getProvider() == p);
        System.out.println(context.getProtocol() + "/" + keys.getAlgorithm() + "/" + trust.getAlgorithm());
        checkService(p, "KeyManagerFactory", "SunX509", KeyManagerFactorySpi.class);
        checkService(p, "KeyManagerFactory", "NewSunX509", KeyManagerFactorySpi.class);
        checkService(p, "TrustManagerFactory", "PKIX", TrustManagerFactorySpi.class);
        checkService(p, "SSLContext", "TLS", SSLContextSpi.class);
        checkService(KeyStore.getInstance("PKCS12").getProvider(), "KeyStore", "PKCS12", KeyStoreSpi.class);
        context.init(null, null, new SecureRandom());
        System.out.println(context.createSSLEngine().getPeerHost() == null);
        Security.removeProvider("SunJSSE");
        System.out.println(context.getProvider() == p && keys.getProvider() == p && trust.getProvider() == p);
        System.out.println(SSLContext.getInstance("TLS", p).getProvider() == p);
        System.out.println(KeyManagerFactory.getInstance("SunX509", p).getProvider() == p);
        System.out.println(TrustManagerFactory.getInstance("PKIX", p).getProvider() == p);
        try { KeyManagerFactory.getInstance("SunX509", "SunJSSE"); }
        catch (NoSuchProviderException e) { System.out.println(e.getMessage()); }
        try { SSLContext.getInstance("TLS"); }
        catch (NoSuchAlgorithmException e) { System.out.println(e.getMessage()); }
        try { TrustManagerFactory.getInstance("PKIX", (Provider)null); }
        catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
    }
}
