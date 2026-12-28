import java.io.FileInputStream;
import java.security.KeyStore;
import java.security.UnrecoverableEntryException;
import java.security.cert.CertificateFactory;
import java.security.cert.X509Certificate;

public class KeyStoreChainProbe {
    public static void main(String[] args) throws Exception {
        char[] password = "changeit".toCharArray();
        KeyStore store = KeyStore.getInstance("PKCS12");
        try (FileInputStream input = new FileInputStream("solo.p12")) {
            store.load(input, password);
        }
        if (!store.isKeyEntry("solo")) throw new AssertionError("missing private key");
        try {
            store.getEntry("solo", new KeyStore.PasswordProtection(password));
            throw new AssertionError("missing chain accepted");
        } catch (UnrecoverableEntryException expected) {
            if (expected.getCause() == null) throw new AssertionError("lost cause");
        }
        try (FileInputStream input = new FileInputStream("invalid-san.pem")) {
            X509Certificate cert = (X509Certificate) CertificateFactory.getInstance("X.509")
                    .generateCertificate(input);
            if (cert.getSubjectAlternativeNames() != null) throw new AssertionError("non-ASCII DNS name");
        }
    }
}
