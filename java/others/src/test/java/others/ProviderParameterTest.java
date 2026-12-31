// SPDX-License-Identifier: Apache-2.0
package others;

import java.nio.file.Path;
import java.security.*;
import java.security.interfaces.*;
import java.security.spec.*;
import java.util.*;
import javax.net.ssl.SSLContext;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import static org.junit.jupiter.api.Assertions.*;

class ProviderParameterTest {
    static class NamedCurves extends AlgorithmParameterGeneratorSpi {
        ECGenParameterSpec curve;
        NamedCurves() { super(); }
        protected void engineInit(int size, SecureRandom random) {
            InvocationEvidence.callback();
            curve = switch (size) {
                case 256 -> new ECGenParameterSpec("secp256r1");
                case 384 -> new ECGenParameterSpec("secp384r1");
                default -> throw new InvalidParameterException();
            };
        }
        protected void engineInit(AlgorithmParameterSpec spec, SecureRandom random)
                throws InvalidAlgorithmParameterException {
            InvocationEvidence.callback();
            if (!(spec instanceof ECGenParameterSpec ec)) throw new InvalidAlgorithmParameterException();
            curve = ec;
        }
        protected AlgorithmParameters engineGenerateParameters() {
            InvocationEvidence.callback();
            try {
                var parameters = AlgorithmParameters.getInstance("EC");
                parameters.init(curve);
                return parameters;
            } catch (GeneralSecurityException failure) { throw new ProviderException(failure); }
        }
    }

    static class Curves extends AlgorithmParameterGenerator {
        Curves(Provider provider) { super(new NamedCurves(), provider, "EC"); }
    }

    @Test void generatedParameterSnapshotsAreIndependentOfFurtherInitialization() throws Exception {
        var random = new SecureRandom();
        var system = AlgorithmParameterGenerator.getInstance("DSA");
        var selected = AlgorithmParameterGenerator.getInstance("DSA", system.getProvider());
        assertThrows(InvalidParameterException.class, () -> selected.init(0, random));
        AlgorithmParameterGenerator generator = new Curves(AlgorithmParameters.getInstance("EC").getProvider());
        generator.init(256, random);
        var first = generator.generateParameters();
        generator.init(new ECGenParameterSpec("secp384r1"), random);
        var next = generator.generateParameters();
        assertEquals(256, first.getParameterSpec(ECParameterSpec.class).getCurve().getField().getFieldSize());
        assertEquals(384, next.getParameterSpec(ECParameterSpec.class).getCurve().getField().getFieldSize());
        assertThrows(InvalidAlgorithmParameterException.class, () -> generator.init(NamedParameterSpec.ED25519));
    }

    @Test void publicAndPrivateKeyInterfacesReportTheSameNamedParameter() throws Exception {
        var ed = KeyPairGenerator.getInstance("Ed25519").generateKeyPair();
        var edPublic = assertInstanceOf(EdECPublicKey.class, ed.getPublic());
        var edPrivate = assertInstanceOf(EdECPrivateKey.class, ed.getPrivate());
        assertEquals("Ed25519", edPublic.getParams().getName());
        assertEquals(edPublic.getParams().getName(), edPrivate.getParams().getName());
        var x = KeyPairGenerator.getInstance("X25519").generateKeyPair();
        var xPublic = assertInstanceOf(XECPublicKey.class, x.getPublic());
        var xPrivate = assertInstanceOf(XECPrivateKey.class, x.getPrivate());
        assertEquals("X25519", ((NamedParameterSpec) xPublic.getParams()).getName());
        assertEquals("X25519", ((NamedParameterSpec) xPrivate.getParams()).getName());
    }

    @Test void tlsConstraintsCheckBothAlgorithmAndKeyInputs() throws Exception {
        AlgorithmConstraints constraints = SSLContext.getDefault().getDefaultSSLParameters().getAlgorithmConstraints();
        var operations = Set.of(CryptoPrimitive.SIGNATURE);
        var key = KeyPairGenerator.getInstance("EC").generateKeyPair().getPublic();
        assertTrue(constraints.permits(operations, "SHA256withECDSA", null));
        assertTrue(constraints.permits(operations, key));
        assertTrue(constraints.permits(operations, "SHA256withECDSA", key, null));
        assertThrows(IllegalArgumentException.class, () -> constraints.permits(operations, "", null));
    }

    @Test void legacyDsaProviderRejectsMissingAndInvalidParameters(@TempDir Path dir) throws Exception {
        IsolatedProbe.run(getClass(), dir, List.of(), List.of("-Djdk.security.legacyDSAKeyPairGenerator=true"));
    }

    public static void main(String[] args) throws Exception {
        var legacy = assertInstanceOf(DSAKeyPairGenerator.class, KeyPairGenerator.getInstance("DSA", "SUN"));
        var random = new SecureRandom();
        assertThrows(InvalidParameterException.class, () -> legacy.initialize(null, random));
        assertThrows(InvalidParameterException.class, () -> legacy.initialize(0, false, random));
        System.out.println("probe complete");
    }
}
