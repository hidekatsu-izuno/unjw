import java.io.IOException;
import java.security.PublicKey;
import java.security.cert.*;
import java.util.Arrays;
import java.util.List;
import java.util.Set;

public class CertificateGapsProbe {
    private static final class Key implements PublicKey {
        public String getAlgorithm() { return "RSA"; }
        public String getFormat() { return null; }
        public byte[] getEncoded() { return null; }
        public String toString() { return "test key"; }
    }
    private static final class Builder extends CertPathBuilderSpi {
        public CertPathBuilderResult engineBuild(CertPathParameters params) { return null; }
    }
    private static final class Validator extends CertPathValidatorSpi {
        public CertPathValidatorResult engineValidate(CertPath path, CertPathParameters params) { return null; }
    }
    public static void main(String[] args) throws Exception {
        X509CertSelector selector = new X509CertSelector();
        System.out.println(selector);
        selector.addPathToName(2, "www.example.org");
        selector.addPathToName(7, new byte[]{4,4,127,0,0,1});
        selector.addSubjectAlternativeName(2, "example.org");
        System.out.println(selector.getPathToNames().size() + "/" + selector.getSubjectAlternativeNames().size());
        X509CertSelector copy = (X509CertSelector) selector.clone();
        selector.setPathToNames(List.of(List.of(2, "api.example.org")));
        System.out.println(selector);
        selector.setPathToNames(null);
        System.out.println(selector.getPathToNames() == null);
        System.out.println(copy.getPathToNames().size());
        byte[] constraints = {48, 0};
        selector.setNameConstraints(constraints);
        constraints[0] = 0;
        selector.getNameConstraints()[1] = 1;
        System.out.println(Arrays.toString(selector.getNameConstraints()));
        try {
            selector.setNameConstraints(new byte[]{5,0});
        } catch (IOException expected) {
            System.out.println("invalid constraints");
        }
        selector.setNameConstraints(null);
        System.out.println(selector.getNameConstraints() == null);
        for (CertPathChecker checker : new CertPathChecker[]{
                CertPathBuilder.getInstance("PKIX").getRevocationChecker(),
                CertPathValidator.getInstance("PKIX").getRevocationChecker()}) {
            PKIXRevocationChecker pkix = (PKIXRevocationChecker) checker;
            pkix.init(false);
            System.out.println(pkix.isForwardCheckingSupported() + "/" + pkix.getSoftFailExceptions().size());
            System.out.println(pkix.getOptions().isEmpty());
            try {
                pkix.init(true);
            } catch (CertPathValidatorException expected) {
                System.out.println("forward unsupported");
            }
        }
        try {
            new Builder().engineGetRevocationChecker();
        } catch (UnsupportedOperationException expected) {
            System.out.println("default builder");
        }
        try {
            new Validator().engineGetRevocationChecker();
        } catch (UnsupportedOperationException expected) {
            System.out.println("default validator");
        }
        PublicKey key = new Key();
        TrustAnchor anchor = new TrustAnchor("CN=test", key, null);
        System.out.println(anchor);
        System.out.println(new PKIXBuilderParameters(Set.of(anchor), null));
        System.out.println(new PKIXCertPathValidatorResult(anchor, null, key));
        System.out.println(new PolicyQualifierInfo(new byte[]{48,7,6,2,42,3,22,1,65}));
        for (byte[] invalid : new byte[][] {
                {48, 2, 6, 0}, {48, 3, 6, 1, (byte)0x81},
                {48, 3, 4, 1, 42}, {48, 3, 6, 2, 42}}) {
            try {
                new PolicyQualifierInfo(invalid);
                throw new AssertionError(Arrays.toString(invalid));
            } catch (IOException expected) {
                System.out.println("invalid qualifier");
            }
        }
        var multi = new PolicyQualifierInfo(new byte[]{48,6,6,2,(byte)0x81,52,5,0});
        System.out.println(multi.getPolicyQualifierId() + " "
                + Arrays.toString(multi.getPolicyQualifier()));
    }
}
