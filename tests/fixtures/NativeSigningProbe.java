import java.io.IOException;
import java.security.KeyStore;
import java.security.PrivateKey;
import java.security.Signature;

public class NativeSigningProbe {
    public static void main(String[] args) throws Exception {
        KeyStore store = KeyStore.getInstance("UNJW-Signing");
        try {
            store.load(null, null);
        } catch (IOException denied) {
            if (args.length != 0) throw denied;
            System.out.println("disabled");
            return;
        }
        if (args.length == 0 || store.size() != 1 || store.getKey("other", null) != null)
            throw new AssertionError("unexpected key visibility");
        store.getCertificate("test").verify(store.getCertificate("test").getPublicKey());
        java.security.cert.CertificateFactory factory = java.security.cert.CertificateFactory.getInstance("X.509");
        java.security.cert.CertPath path = factory.generateCertPath(
                java.util.Collections.singletonList(store.getCertificate("test")));
        byte[] pkcs7 = path.getEncoded("PKCS7");
        if (!factory.generateCertPath(new java.io.ByteArrayInputStream(pkcs7), "PKCS7").equals(path)
                || !factory.generateCRLs(new java.io.ByteArrayInputStream(pkcs7)).isEmpty()) {
            throw new AssertionError("PKCS7 certificate path");
        }
        PrivateKey key = (PrivateKey) store.getKey("test", null);
        boolean ec = "EC".equals(args[0]);
        if (!(ec ? "EC" : "RSA").equals(key.getAlgorithm()) || key.getEncoded() != null || key.getFormat() != null)
            throw new AssertionError("expected opaque signing key");
        Signature sig = Signature.getInstance(ec ? "SHA256withECDSA" : "SHA256withRSA");
        sig.initSign(key);
        sig.update((byte) 42);
        byte[] signed = sig.sign();
        sig.update((byte) 43);
        byte[] second = sig.sign();
        try {
            sig.verify(signed);
            throw new AssertionError("verify accepted in sign mode");
        } catch (java.security.SignatureException expected) {
        }
        sig.initVerify(store.getCertificate("test").getPublicKey());
        sig.update((byte) 42);
        if (!sig.verify(signed)) throw new AssertionError("verification failed");
        sig.update((byte) 43);
        if (!sig.verify(second)) throw new AssertionError("reuse failed");
        if (ec) {
            sig = Signature.getInstance("SHA256withECDSAinP1363Format");
            sig.initSign(key);
            sig.update((byte) 44);
            byte[] raw = sig.sign();
            if (raw.length != 64) throw new AssertionError("P-256 signature length");
            sig.initVerify(store.getCertificate("test").getPublicKey());
            sig.update((byte) 44);
            if (!sig.verify(raw)) throw new AssertionError("P1363 verification failed");
        }
        System.out.println("verified");
    }
}
