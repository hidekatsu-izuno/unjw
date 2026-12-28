import java.io.*;
import java.security.*;

public class SignedObjectFilterProbe {
    public static void main(String[] args) throws Exception {
        KeyPairGenerator gen = KeyPairGenerator.getInstance("RSA");
        gen.initialize(2048);
        SignedObject signed = new SignedObject(new int[]{1}, gen.generateKeyPair().getPrivate(),
                Signature.getInstance("SHA256withRSA"));
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        new ObjectOutputStream(bytes).writeObject(signed);
        for (boolean reject : new boolean[]{true, false}) {
            ObjectInputStream input = new ObjectInputStream(new ByteArrayInputStream(bytes.toByteArray()));
            if (reject) input.setObjectInputFilter(info -> info.serialClass() == int[].class
                    ? ObjectInputFilter.Status.REJECTED : ObjectInputFilter.Status.UNDECIDED);
            SignedObject restored = (SignedObject) input.readObject();
            input.close();
            try {
                int[] value = (int[]) restored.getObject();
                if (reject || value[0] != 1) throw new AssertionError();
            } catch (InvalidClassException e) {
                if (!reject) throw e;
            }
        }
    }
}
