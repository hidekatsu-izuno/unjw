import java.security.MessageDigest;
import java.security.KeyPair;
import java.security.KeyPairGenerator;
import java.security.Signature;
import java.security.spec.MGF1ParameterSpec;
import java.security.spec.PSSParameterSpec;
import java.security.SecureRandom;
import java.util.Arrays;
import javax.crypto.*;
import javax.crypto.spec.*;

public class NativeCryptoProbe {
    public static void main(String[] args) throws Exception {
        try (java.io.InputStream input = NativeCryptoProbe.class.getResourceAsStream("/probe.der")) {
            if (input == null) throw new AssertionError("missing certificate");
            java.security.cert.X509Certificate cert = (java.security.cert.X509Certificate)
                    java.security.cert.CertificateFactory.getInstance("X.509").generateCertificate(input);
            Signature verifier = Signature.getInstance("SHA256withRSA");
            verifier.initVerify(cert);
            java.security.interfaces.RSAPublicKey rsa = (java.security.interfaces.RSAPublicKey) cert.getPublicKey();
            java.security.interfaces.RSAPublicKey decoded = (java.security.interfaces.RSAPublicKey)
                    java.security.KeyFactory.getInstance("RSA").generatePublic(
                            new java.security.spec.X509EncodedKeySpec(rsa.getEncoded()));
            if (!decoded.getModulus().equals(rsa.getModulus()) ||
                    !decoded.getPublicExponent().equals(rsa.getPublicExponent()) ||
                    !Arrays.equals(decoded.getEncoded(), rsa.getEncoded())) {
                throw new AssertionError("RSA SubjectPublicKeyInfo round trip");
            }
            cert.verify(decoded);
            java.security.cert.CertificateFactory factory = java.security.cert.CertificateFactory.getInstance("X.509");
            java.security.cert.CertPath path = factory.generateCertPath(java.util.Collections.singletonList(cert));
            for (String format : new String[]{"PkiPath", "PKCS7"}) {
                byte[] data = path.getEncoded(format);
                java.security.cert.CertPath copy = factory.generateCertPath(new java.io.ByteArrayInputStream(data), format);
                if (!copy.getCertificates().equals(path.getCertificates()) ||
                        !Arrays.equals(copy.getEncoded(format), data)) {
                    throw new AssertionError("certificate path " + format);
                }
            }
            System.out.println(cert.getBasicConstraints() + "/" + cert.hasUnsupportedCriticalExtension());
            System.out.println(Arrays.toString(cert.getKeyUsage()));
            System.out.println(cert.getCriticalExtensionOIDs().contains("2.5.29.15"));
            System.out.println(cert.getSubjectAlternativeNames().iterator().next().get(1));
            System.out.println(cert.getIssuerAlternativeNames() == null);
        }
        String oid = "2.18446744073709551616.340282366920938463463374607431768211456";
        java.security.PKCS12Attribute attr = new java.security.PKCS12Attribute(oid, "test");
        if (!oid.equals(new java.security.PKCS12Attribute(attr.getEncoded()).getName())) {
            throw new AssertionError("large PKCS12Attribute OID");
        }
        javax.security.auth.x500.X500Principal principal =
            new javax.security.auth.x500.X500Principal("CN=Alice\\, Example+OU=Tests,O=Example,C=JP");
        if (!principal.equals(new javax.security.auth.x500.X500Principal(principal.getEncoded()))) {
            throw new AssertionError("X500Principal round trip");
        }
        for (byte[] encoded : new byte[][] {
                {}, {48, 0, 0}, {49, 0}, {48,11,49,9,48,7,6,3,85,4,3,5,0},
                {48,12,49,10,48,8,6,3,85,4,3,30,1,-1}}) {
            javax.security.auth.x500.X500Principal value = new javax.security.auth.x500.X500Principal(encoded);
            System.out.println(value.getName().hashCode() + Arrays.toString(value.getEncoded()));
        }
        try {
            new javax.security.auth.x500.X500Principal(new byte[]{
                    48,15,49,13,48,11,6,3,85,4,3,30,4,-40,61,-34,0});
            throw new AssertionError("supplementary BMPString");
        } catch (IllegalArgumentException expected) {
            // Supplementary code points are outside the BMPString repertoire.
        }
        System.out.println("X.500 and PKCS12Attribute verified");
        if (args.length == 1 && ("Windows".equals(args[0]) || "macOS".equals(args[0]))) {
            for (String name : new String[]{"DSA", "DH"}) {
                java.security.KeyFactory.getInstance(name);
                if ("DSA".equals(name) || "macOS".equals(args[0])) {
                    try {
                        KeyPairGenerator.getInstance(name);
                        throw new AssertionError("unexpected generator " + name);
                    } catch (java.security.NoSuchAlgorithmException expected) {}
                }
                try {
                    java.security.AlgorithmParameterGenerator.getInstance(name);
                    throw new AssertionError("unexpected parameter generator " + name);
                } catch (java.security.NoSuchAlgorithmException expected) {}
            }
            for (String name : new String[]{"X448", "Windows".equals(args[0]) ? "X25519" : "DH"}) {
                try {
                    KeyAgreement.getInstance(name);
                    throw new AssertionError("unexpected key agreement " + name);
                } catch (java.security.NoSuchAlgorithmException expected) {}
            }
            for (String unavailable : new String[]{"SHA256withDSA", "Ed448"}) {
                try {
                    Signature.getInstance(unavailable);
                    throw new AssertionError("unexpected built-in signature " + unavailable);
                } catch (java.security.NoSuchAlgorithmException expected) {
                    // A missing OS algorithm must not select a legacy backend.
                }
            }
        }
        byte[] data = new byte[77];
        for (int i = 0; i < data.length; i++) data[i] = (byte) (13 * i);
        for (String name : new String[]{"SHA-1", "SHA-256", "SHA-384", "SHA-512"}) {
            MessageDigest hash = MessageDigest.getInstance(name);
            hash.update(data, 0, 17);
            MessageDigest copy = (MessageDigest) hash.clone();
            copy.update(data, 17, 60);
            System.out.println(name + Arrays.toString(copy.digest()));
        }
        if (args.length == 1 && "Windows".equals(args[0])) {
            KeyPairGenerator generator = KeyPairGenerator.getInstance("DH");
            generator.initialize(2048);
            KeyPair a = generator.generateKeyPair();
            DHParameterSpec params = ((javax.crypto.interfaces.DHPublicKey) a.getPublic()).getParams();
            generator.initialize(new DHParameterSpec(params.getP(), params.getG()));
            KeyPair b = generator.generateKeyPair();
            KeyAgreement agreement = KeyAgreement.getInstance("DH");
            agreement.init(a.getPrivate());
            agreement.doPhase(b.getPublic(), true);
            byte[] left = agreement.generateSecret();
            agreement.init(b.getPrivate());
            agreement.doPhase(a.getPublic(), true);
            if (left.length != 256 || !Arrays.equals(left, agreement.generateSecret())) {
                throw new AssertionError("CNG DH agreement");
            }
            generator.initialize(2048, new SecureRandom());
            try {
                generator.generateKeyPair();
                throw new AssertionError("CNG silently ignored explicit DH random");
            } catch (java.security.ProviderException expected) {
                // CNG cannot use an application-provided random source.
            }
        }
        if (args.length == 1 && "macOS".equals(args[0])) {
            KeyPair signing = KeyPairGenerator.getInstance("Ed25519").generateKeyPair();
            Signature ed = Signature.getInstance("Ed25519");
            ed.initSign(signing.getPrivate());
            ed.update(data, 0, 17);
            ed.update(data, 17, 60);
            byte[] signed = ed.sign();
            byte[] empty = ed.sign();
            ed.initVerify(signing.getPublic());
            ed.update(data);
            if (!ed.verify(signed) || !ed.verify(empty) || ed.verify(signed)) {
                throw new AssertionError("Ed25519 verify/reset");
            }
            KeyPairGenerator x = KeyPairGenerator.getInstance("X25519");
            KeyPair a = x.generateKeyPair();
            KeyPair b = x.generateKeyPair();
            KeyAgreement ka = KeyAgreement.getInstance("X25519");
            ka.init(a.getPrivate());
            ka.doPhase(b.getPublic(), true);
            byte[] shared = ka.generateSecret();
            ka.init(b.getPrivate());
            ka.doPhase(a.getPublic(), true);
            if (shared.length != 32 || !Arrays.equals(shared, ka.generateSecret())) {
                throw new AssertionError("X25519 agreement");
            }
        }
        KeyPairGenerator generator = KeyPairGenerator.getInstance("RSA");
        generator.initialize(2048);
        KeyPair rsa = generator.generateKeyPair();
        java.security.interfaces.RSAPrivateCrtKey generated =
                (java.security.interfaces.RSAPrivateCrtKey) rsa.getPrivate();
        java.security.interfaces.RSAPrivateCrtKey imported = (java.security.interfaces.RSAPrivateCrtKey)
                java.security.KeyFactory.getInstance("RSA").generatePrivate(
                        new java.security.spec.PKCS8EncodedKeySpec(generated.getEncoded()));
        if (!generated.getModulus().equals(imported.getModulus()) ||
                !generated.getPublicExponent().equals(imported.getPublicExponent()) ||
                !generated.getPrivateExponent().equals(imported.getPrivateExponent()) ||
                !generated.getPrimeP().equals(imported.getPrimeP()) ||
                !generated.getPrimeQ().equals(imported.getPrimeQ()) ||
                !generated.getPrimeExponentP().equals(imported.getPrimeExponentP()) ||
                !generated.getPrimeExponentQ().equals(imported.getPrimeExponentQ()) ||
                !generated.getCrtCoefficient().equals(imported.getCrtCoefficient())) {
            throw new AssertionError("RSA PKCS8 round trip");
        }
        for (String name : new String[]{"SHA256withRSA", "RSASSA-PSS"}) {
            Signature signer = Signature.getInstance(name);
            if (name.equals("RSASSA-PSS")) {
                signer.setParameter(new PSSParameterSpec("SHA-256", "MGF1", MGF1ParameterSpec.SHA256, 32, 1));
            }
            signer.initSign(name.equals("RSASSA-PSS") ? imported : rsa.getPrivate());
            signer.update(data);
            byte[] signed = signer.sign();
            signer.initVerify(rsa.getPublic());
            signer.update(data);
            if (!signer.verify(signed)) throw new AssertionError(name);
            signed[10] ^= 1;
            signer.update(data);
            if (signer.verify(signed)) throw new AssertionError(name);
            System.out.println(name + " verified");
        }
        generator = KeyPairGenerator.getInstance("RSASSA-PSS");
        generator.initialize(2048);
        KeyPair pssKey = generator.generateKeyPair();
        if (!"RSASSA-PSS".equals(pssKey.getPublic().getAlgorithm())
                || !"RSASSA-PSS".equals(pssKey.getPrivate().getAlgorithm())) {
            throw new AssertionError("PSS key lost its algorithm");
        }
        Signature pss = Signature.getInstance("RSASSA-PSS");
        pss.setParameter(new PSSParameterSpec("SHA-256", "MGF1", MGF1ParameterSpec.SHA256, 32, 1));
        pss.initSign(pssKey.getPrivate());
        pss.update(data);
        byte[] signedPss = pss.sign();
        pss.initVerify(pssKey.getPublic());
        pss.update(data);
        if (!pss.verify(signedPss)) throw new AssertionError("PSS-specific key");
        System.out.println("PSS key verified");
        generator = KeyPairGenerator.getInstance("EC");
        for (int bits : new int[]{256, 384, 521}) {
            generator.initialize(bits);
            KeyPair a = generator.generateKeyPair();
            KeyPair b = generator.generateKeyPair();
            KeyAgreement agreement = KeyAgreement.getInstance("ECDH");
            agreement.init(a.getPrivate());
            agreement.doPhase(b.getPublic(), true);
            byte[] shared = agreement.generateSecret();
            agreement.init(b.getPrivate());
            agreement.doPhase(a.getPublic(), true);
            if (!Arrays.equals(shared, agreement.generateSecret())) throw new AssertionError(bits);
            for (String name : new String[]{"SHA256withECDSA", "SHA256withECDSAinP1363Format"}) {
                Signature signer = Signature.getInstance(name);
                signer.initSign(a.getPrivate());
                signer.update(data);
                byte[] signed = signer.sign();
                signer.initVerify(a.getPublic());
                for (int repeat = 0; repeat < 2; repeat++) {
                    signer.update(data);
                    if (!signer.verify(signed)) throw new AssertionError(name);
                }
                System.out.println(name + " verified " + bits);
            }
        }
        SecureRandom rng = SecureRandom.getInstance("SHA1PRNG");
        rng.setSeed(data);
        byte[] random = new byte[51];
        rng.nextBytes(random);
        System.out.println(Arrays.toString(random));
        Mac mac = Mac.getInstance("HmacSHA256");
        mac.init(new SecretKeySpec(data, "HmacSHA256"));
        System.out.println(Arrays.toString(mac.doFinal(data)));
        SecretKeyFactory factory = SecretKeyFactory.getInstance("PBKDF2WithHmacSHA256");
        System.out.println(Arrays.toString(factory.generateSecret(
            new PBEKeySpec("test".toCharArray(), data, 17, 256)).getEncoded()));
        for (String mode : new String[]{"ECB", "CBC", "CTR", "CFB", "CFB8", "OFB", "GCM"}) {
            boolean block = mode.equals("ECB") || mode.equals("CBC");
            boolean auth = mode.equals("GCM");
            String name = "AES/" + mode + (block ? "/PKCS5Padding" : "/NoPadding");
            SecretKeySpec key = new SecretKeySpec(new byte[16], "AES");
            Cipher enc = Cipher.getInstance(name);
            Cipher dec = Cipher.getInstance(name);
            if (mode.equals("ECB")) {
                enc.init(Cipher.ENCRYPT_MODE, key);
                dec.init(Cipher.DECRYPT_MODE, key);
            } else if (auth) {
                GCMParameterSpec params = new GCMParameterSpec(128, new byte[12]);
                enc.init(Cipher.ENCRYPT_MODE, key, params);
                dec.init(Cipher.DECRYPT_MODE, key, params);
                enc.updateAAD(data);
                dec.updateAAD(data);
            } else {
                IvParameterSpec params = new IvParameterSpec(new byte[16]);
                enc.init(Cipher.ENCRYPT_MODE, key, params);
                dec.init(Cipher.DECRYPT_MODE, key, params);
            }
            byte[] output = new byte[enc.getOutputSize(data.length)];
            int used = enc.update(data, 0, 19, output, 0);
            used += enc.doFinal(data, 19, data.length - 19, output, used);
            byte[] cipher = Arrays.copyOf(output, used);
            if (!Arrays.equals(data, dec.doFinal(cipher))) throw new AssertionError(name);
            System.out.println(mode + Arrays.toString(cipher));
            if (auth) {
                cipher[0] ^= 1;
                dec.updateAAD(data);
                try {
                    dec.doFinal(cipher);
                    throw new AssertionError("invalid tag accepted");
                } catch (AEADBadTagException expected) {
                    System.out.println("bad tag");
                }
            }
        }
    }
}
