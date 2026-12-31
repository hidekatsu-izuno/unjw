// SPDX-License-Identifier: Apache-2.0
package others;

import java.security.*;
import java.security.spec.AlgorithmParameterSpec;
import javax.crypto.*;
import javax.crypto.spec.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

public class ProviderFailureStateTest {
    // An unavailable approval service must never authorize a key or produce a blob.
    static class Unavailable extends ExemptionMechanismSpi {
        Unavailable() { super(); }
        protected int engineGetOutputSize(int inputLen) {
            InvocationEvidence.callback();
            return 0;
        }
        protected void engineInit(Key key) {
            InvocationEvidence.callback();
        }
        protected void engineInit(Key key, AlgorithmParameterSpec spec) throws InvalidAlgorithmParameterException {
            InvocationEvidence.callback();
            throw new InvalidAlgorithmParameterException("unsupported spec");
        }
        protected void engineInit(Key key, AlgorithmParameters parameters) throws InvalidAlgorithmParameterException {
            InvocationEvidence.callback();
            throw new InvalidAlgorithmParameterException("unsupported parameters");
        }
        protected byte[] engineGenExemptionBlob() throws ExemptionMechanismException {
            InvocationEvidence.callback();
            throw new ExemptionMechanismException("offline");
        }
        protected int engineGenExemptionBlob(byte[] output, int offset) throws ExemptionMechanismException {
            InvocationEvidence.callback();
            throw new ExemptionMechanismException("offline");
        }
    }

    static class Offline extends ExemptionMechanism {
        Offline() { super(new Unavailable(), new Provider("Test", "1", "unavailable") {}, "offline"); }
    }

    @Test void failuresNeverGrantAnExemptionOrModifyTheDestination() throws Exception {
        var mechanism = new Offline();
        var key = KeyGenerator.getInstance("AES").generateKey();
        assertFalse(mechanism.isCryptoAllowed(key));
        assertThrows(IllegalStateException.class, () -> mechanism.getOutputSize(1));
        mechanism.init(key);
        assertEquals(0, mechanism.getOutputSize(0));
        assertThrows(IllegalArgumentException.class, () -> mechanism.getOutputSize(-1));
        assertThrows(ExemptionMechanismException.class, () -> mechanism.genExemptionBlob());
        byte[] output = {1, 2, 3};
        assertThrows(ExemptionMechanismException.class, () -> mechanism.genExemptionBlob(output, 1));
        assertArrayEquals(new byte[]{1, 2, 3}, output);
        assertFalse(mechanism.isCryptoAllowed(key));
        var iv = new IvParameterSpec(new byte[16]);
        assertThrows(InvalidAlgorithmParameterException.class, () -> mechanism.init(key, iv));
        assertThrows(IllegalStateException.class, () -> mechanism.genExemptionBlob());
        var parameters = AlgorithmParameters.getInstance("AES");
        parameters.init(iv);
        assertThrows(InvalidAlgorithmParameterException.class, () -> mechanism.init(key, parameters));
        assertFalse(mechanism.isCryptoAllowed(key));
    }

    record Selection(String algorithm) implements KDFParameters {}

    public static class Derivation extends KDFSpi {
        final Selection settings;
        final KDF delegate;
        public Derivation(KDFParameters parameters) throws GeneralSecurityException {
            super(parameters);
            if (!(parameters instanceof Selection selected)) throw new InvalidAlgorithmParameterException();
            settings = selected;
            delegate = KDF.getInstance(settings.algorithm());
        }
        protected KDFParameters engineGetParameters() { return settings; }
        protected SecretKey engineDeriveKey(String algorithm, AlgorithmParameterSpec spec)
                throws InvalidAlgorithmParameterException, NoSuchAlgorithmException {
            return delegate.deriveKey(algorithm, spec);
        }
        protected byte[] engineDeriveData(AlgorithmParameterSpec spec) throws InvalidAlgorithmParameterException {
            return delegate.deriveData(spec);
        }
    }

    @Test void selectedParametersDescribeTheProviderUsedForDerivation() throws Exception {
        var provider = new Provider("Parameters", "1", "KDF selection") {};
        provider.put("KDF.Local", Derivation.class.getName());
        var selection = new Selection("HKDF-SHA256");
        var kdf = KDF.getInstance("Local", selection, provider);
        var configured = InvocationEvidence.observed(KDFParameters.class, kdf.getParameters());
        assertEquals(selection, configured);
        var reference = KDF.getInstance(((Selection) configured).algorithm());
        var source = KeyGenerator.getInstance("HmacSHA256").generateKey();
        var spec = HKDFParameterSpec.ofExtract().addIKM(source).thenExpand(new byte[]{6}, 16);
        assertArrayEquals(reference.deriveData(spec), kdf.deriveData(spec));
    }
}
