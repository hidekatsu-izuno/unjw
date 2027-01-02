import java.nio.file.Files;
import java.nio.file.Path;
import java.security.AlgorithmParameters;
import java.util.Arrays;
import javax.crypto.Cipher;
import javax.crypto.SecretKeyFactory;
import javax.crypto.spec.PBEKeySpec;
import javax.crypto.EncryptedPrivateKeyInfo;

public class NativePbes2Probe {
    public static void main(String[] args) throws Exception {
        String algorithm = "PBEWithHmacSHA256AndAES_256";
        var key = SecretKeyFactory.getInstance(algorithm)
                .generateSecret(new PBEKeySpec("test-only".toCharArray()));
        var cipher = Cipher.getInstance(algorithm);
        var data = new byte[81];
        Arrays.fill(data, (byte) 42);
        if (args[0].equals("write")) {
            cipher.init(Cipher.ENCRYPT_MODE, key);
            byte[] encrypted = cipher.doFinal(data);
            var params = AlgorithmParameters.getInstance("PBES2");
            params.init(cipher.getParameters().getEncoded());
            Files.write(Path.of("java.pbe"), new EncryptedPrivateKeyInfo(params, encrypted).getEncoded());
        } else {
            var info = new EncryptedPrivateKeyInfo(Files.readAllBytes(Path.of("native.pbe")));
            cipher.init(Cipher.DECRYPT_MODE, key, info.getAlgParameters());
            if (!Arrays.equals(data, cipher.doFinal(info.getEncryptedData()))) {
                throw new AssertionError("PBES2 content mismatch");
            }
        }
    }
}
