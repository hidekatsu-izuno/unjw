import java.io.DataOutputStream;
import java.io.FileOutputStream;
import java.math.BigInteger;
import java.security.KeyPairGenerator;
import javax.crypto.KeyAgreement;
import javax.crypto.interfaces.DHPrivateKey;
import javax.crypto.interfaces.DHPublicKey;

public class NativeDhProbe {
    public static void main(String[] args) throws Exception {
        var generator = KeyPairGenerator.getInstance("DH");
        generator.initialize(2048);
        var a = generator.generateKeyPair();
        var b = generator.generateKeyPair();
        var key = (DHPrivateKey) a.getPrivate();
        var agreement = KeyAgreement.getInstance("DH");
        agreement.init(key);
        agreement.doPhase(b.getPublic(), true);
        try (var file = new DataOutputStream(new FileOutputStream(args[0]))) {
            for (BigInteger n : new BigInteger[]{key.getParams().getP(), key.getParams().getG(),
                    ((DHPublicKey) a.getPublic()).getY(), key.getX(), ((DHPublicKey) b.getPublic()).getY()}) {
                byte[] value = n.toByteArray();
                int start = value[0] == 0 ? 1 : 0;
                file.writeShort(value.length - start);
                file.write(value, start, value.length - start);
            }
            file.write(agreement.generateSecret());
        }
    }
}
