import java.io.InputStream;
import java.security.KeyStore;
import java.security.Security;
import java.security.cert.*;
import java.util.*;
import javax.net.ssl.*;

public class CertificateLimitsProbe {
    static X509Certificate cert(String name) throws Exception {
        try (InputStream stream = CertificateLimitsProbe.class.getResourceAsStream("/" + name + ".pem")) {
            return (X509Certificate) CertificateFactory.getInstance("X.509").generateCertificate(stream);
        }
    }

    static void trust(KeyStore store, X509Certificate leaf) throws Exception {
        TrustManagerFactory factory = TrustManagerFactory.getInstance("PKIX");
        factory.init(store);
        X509TrustManager manager = (X509TrustManager) factory.getTrustManagers()[0];
        try {
            manager.checkServerTrusted(new X509Certificate[] {leaf}, "RSA");
            System.out.println("trusted");
        } catch (CertificateException failure) {
            System.out.println("rejected");
        }
    }

    static void check(X509Certificate leaf, X509Certificate root) throws Exception {
        TrustAnchor anchor = new TrustAnchor(root, null);
        Set<TrustAnchor> anchors = Collections.singleton(anchor);
        CertPath path = CertificateFactory.getInstance("X.509").generateCertPath(Collections.singletonList(leaf));
        PKIXParameters params = new PKIXParameters(anchors);
        params.setRevocationEnabled(false);
        try {
            CertPathValidator.getInstance("PKIX").validate(path, params);
            System.out.println("valid");
        } catch (CertPathValidatorException failure) {
            System.out.println(failure.getReason() + "/" + failure.getIndex());
        }
        X509CertSelector selector = new X509CertSelector();
        selector.setCertificate(leaf);
        PKIXBuilderParameters build = new PKIXBuilderParameters(anchors, selector);
        build.setRevocationEnabled(false);
        try {
            CertPathBuilder.getInstance("PKIX").build(build);
            System.out.println("built");
        } catch (CertPathBuilderException failure) {
            System.out.println("no path");
        }
        KeyStore store = KeyStore.getInstance("PKCS12");
        store.load(null, null);
        store.setCertificateEntry("root", root);
        trust(store, leaf);
        trust(null, leaf);
    }

    public static void main(String[] args) throws Exception {
        if (args.length > 0) Security.setProperty("jdk.certpath.disabledAlgorithms", args[0]);
        X509Certificate leaf = cert("leaf");
        X509Certificate root = cert("root");
        check(leaf, root);
        if (args.length > 1) {
            Security.setProperty("jdk.certpath.disabledAlgorithms", args[1]);
            check(leaf, root);
        }
    }
}
