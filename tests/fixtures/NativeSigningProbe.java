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
        PrivateKey key = (PrivateKey) store.getKey("test", null);
        if (!"RSA".equals(key.getAlgorithm()) || key.getEncoded() != null || key.getFormat() != null)
            throw new AssertionError("expected opaque RSA key");
        Signature sig = Signature.getInstance("SHA256withRSA");
        sig.initSign(key);
        sig.update((byte) 42);
        byte[] signed = sig.sign();
        sig.initVerify(store.getCertificate("test").getPublicKey());
        sig.update((byte) 42);
        if (!sig.verify(signed)) throw new AssertionError("verification failed");
        System.out.println("verified");
    }
}
