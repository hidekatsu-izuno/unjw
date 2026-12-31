// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import java.math.BigInteger;
import java.security.*;
import java.security.cert.*;
import java.security.cert.Certificate;
import java.util.*;

@SuppressWarnings({"deprecation", "removal"})
final class CertificateAdapters {
    private CertificateAdapters() {}

    static class Leaf extends X509Certificate {
        final X509Certificate delegate;
        Leaf(X509Certificate delegate) { super(); this.delegate = delegate; }
        public void checkValidity() throws CertificateExpiredException, CertificateNotYetValidException {
            delegate.checkValidity();
        }
        public void checkValidity(Date date) throws CertificateExpiredException, CertificateNotYetValidException {
            delegate.checkValidity(date);
        }
        public int getVersion() { return delegate.getVersion(); }
        public BigInteger getSerialNumber() { return delegate.getSerialNumber(); }
        public Principal getIssuerDN() { return delegate.getIssuerDN(); }
        public Principal getSubjectDN() { return delegate.getSubjectDN(); }
        public Date getNotBefore() { return delegate.getNotBefore(); }
        public Date getNotAfter() { return delegate.getNotAfter(); }
        public byte[] getTBSCertificate() throws CertificateEncodingException {
            return delegate.getTBSCertificate();
        }
        public byte[] getSignature() { return delegate.getSignature(); }
        public String getSigAlgName() { return delegate.getSigAlgName(); }
        public String getSigAlgOID() { return delegate.getSigAlgOID(); }
        public byte[] getSigAlgParams() { return delegate.getSigAlgParams(); }
        public boolean[] getIssuerUniqueID() { return delegate.getIssuerUniqueID(); }
        public boolean[] getSubjectUniqueID() { return delegate.getSubjectUniqueID(); }
        public boolean[] getKeyUsage() { return delegate.getKeyUsage(); }
        public int getBasicConstraints() { return delegate.getBasicConstraints(); }
        public byte[] getEncoded() throws CertificateEncodingException { return delegate.getEncoded(); }
        public void verify(PublicKey key)
                throws CertificateException, NoSuchAlgorithmException, InvalidKeyException, NoSuchProviderException, SignatureException {
            delegate.verify(key);
        }
        public void verify(PublicKey key, String sigProvider)
                throws CertificateException, NoSuchAlgorithmException, InvalidKeyException, NoSuchProviderException, SignatureException {
            delegate.verify(key, sigProvider);
        }
        public String toString() { return delegate.toString(); }
        public PublicKey getPublicKey() { return delegate.getPublicKey(); }
        public boolean hasUnsupportedCriticalExtension() { return delegate.hasUnsupportedCriticalExtension(); }
        public Set<String> getCriticalExtensionOIDs() { return delegate.getCriticalExtensionOIDs(); }
        public Set<String> getNonCriticalExtensionOIDs() { return delegate.getNonCriticalExtensionOIDs(); }
        public byte[] getExtensionValue(String oid) { return delegate.getExtensionValue(oid); }
    }

    static class ListView extends X509CRL {
        final X509CRL delegate;
        ListView(X509CRL delegate) { super(); this.delegate = delegate; }
        public byte[] getEncoded() throws CRLException { return delegate.getEncoded(); }
        public void verify(PublicKey key)
                throws CRLException, NoSuchAlgorithmException, InvalidKeyException, NoSuchProviderException, SignatureException {
            delegate.verify(key);
        }
        public void verify(PublicKey key, String sigProvider)
                throws CRLException, NoSuchAlgorithmException, InvalidKeyException, NoSuchProviderException, SignatureException {
            delegate.verify(key, sigProvider);
        }
        public int getVersion() { return delegate.getVersion(); }
        public Principal getIssuerDN() { return delegate.getIssuerDN(); }
        public Date getThisUpdate() { return delegate.getThisUpdate(); }
        public Date getNextUpdate() { return delegate.getNextUpdate(); }
        public X509CRLEntry getRevokedCertificate(BigInteger serialNumber) {
            return delegate.getRevokedCertificate(serialNumber);
        }
        public Set<? extends X509CRLEntry> getRevokedCertificates() {
            return delegate.getRevokedCertificates();
        }
        public byte[] getTBSCertList() throws CRLException { return delegate.getTBSCertList(); }
        public byte[] getSignature() { return delegate.getSignature(); }
        public String getSigAlgName() { return delegate.getSigAlgName(); }
        public String getSigAlgOID() { return delegate.getSigAlgOID(); }
        public byte[] getSigAlgParams() { return delegate.getSigAlgParams(); }
        public String toString() { return delegate.toString(); }
        public boolean isRevoked(Certificate cert) { return delegate.isRevoked(cert); }
        public boolean hasUnsupportedCriticalExtension() { return delegate.hasUnsupportedCriticalExtension(); }
        public Set<String> getCriticalExtensionOIDs() { return delegate.getCriticalExtensionOIDs(); }
        public Set<String> getNonCriticalExtensionOIDs() { return delegate.getNonCriticalExtensionOIDs(); }
        public byte[] getExtensionValue(String oid) { return delegate.getExtensionValue(oid); }
    }

    static class RecordView extends X509CRLEntry {
        final X509CRLEntry delegate;
        RecordView(X509CRLEntry delegate) { super(); this.delegate = delegate; }
        public byte[] getEncoded() throws CRLException { return delegate.getEncoded(); }
        public BigInteger getSerialNumber() { return delegate.getSerialNumber(); }
        public Date getRevocationDate() { return delegate.getRevocationDate(); }
        public boolean hasExtensions() { return delegate.hasExtensions(); }
        public String toString() { return delegate.toString(); }
        public boolean hasUnsupportedCriticalExtension() { return delegate.hasUnsupportedCriticalExtension(); }
        public Set<String> getCriticalExtensionOIDs() { return delegate.getCriticalExtensionOIDs(); }
        public Set<String> getNonCriticalExtensionOIDs() { return delegate.getNonCriticalExtensionOIDs(); }
        public byte[] getExtensionValue(String oid) { return delegate.getExtensionValue(oid); }
    }

    static class PathView extends CertPath {
        final CertPath delegate;
        PathView(CertPath delegate) { super(delegate.getType()); this.delegate = delegate; }
        public Iterator<String> getEncodings() { return delegate.getEncodings(); }
        public byte[] getEncoded() throws CertificateEncodingException { return delegate.getEncoded(); }
        public byte[] getEncoded(String encoding) throws CertificateEncodingException {
            return delegate.getEncoded(encoding);
        }
        public List<? extends Certificate> getCertificates() { return delegate.getCertificates(); }
        protected Object writeReplace() throws ObjectStreamException { return super.writeReplace(); }
    }

    static class Encoded extends javax.security.cert.Certificate {
        final javax.security.cert.Certificate delegate;
        Encoded(javax.security.cert.Certificate delegate) { super(); this.delegate = delegate; }
        public byte[] getEncoded() throws javax.security.cert.CertificateEncodingException { return delegate.getEncoded(); }
        public void verify(PublicKey key)
                throws javax.security.cert.CertificateException, NoSuchAlgorithmException, InvalidKeyException, NoSuchProviderException, SignatureException {
            delegate.verify(key);
        }
        public void verify(PublicKey key, String sigProvider)
                throws javax.security.cert.CertificateException, NoSuchAlgorithmException, InvalidKeyException, NoSuchProviderException, SignatureException {
            delegate.verify(key, sigProvider);
        }
        public String toString() { return delegate.toString(); }
        public PublicKey getPublicKey() { return delegate.getPublicKey(); }
    }

    static class Historical extends javax.security.cert.X509Certificate {
        final X509Certificate delegate;
        Historical(X509Certificate delegate) { super(); this.delegate = delegate; }
        public int getVersion() { return delegate.getVersion() - 1; }
        public BigInteger getSerialNumber() { return delegate.getSerialNumber(); }
        public Principal getIssuerDN() { return delegate.getIssuerDN(); }
        public Principal getSubjectDN() { return delegate.getSubjectDN(); }
        public Date getNotBefore() { return delegate.getNotBefore(); }
        public Date getNotAfter() { return delegate.getNotAfter(); }
        public String getSigAlgName() { return delegate.getSigAlgName(); }
        public String getSigAlgOID() { return delegate.getSigAlgOID(); }
        public byte[] getSigAlgParams() { return delegate.getSigAlgParams(); }
        public void checkValidity() throws javax.security.cert.CertificateExpiredException,
                javax.security.cert.CertificateNotYetValidException {
            checkValidity(new Date());
        }
        public void checkValidity(Date date) throws javax.security.cert.CertificateExpiredException,
                javax.security.cert.CertificateNotYetValidException {
            try { delegate.checkValidity(date); }
            catch (CertificateExpiredException e) { throw new javax.security.cert.CertificateExpiredException(e.getMessage()); }
            catch (CertificateNotYetValidException e) {
                throw new javax.security.cert.CertificateNotYetValidException(e.getMessage());
            }
        }
        public byte[] getEncoded() throws javax.security.cert.CertificateEncodingException {
            try { return delegate.getEncoded(); }
            catch (CertificateEncodingException e) {
                throw new javax.security.cert.CertificateEncodingException(e.getMessage());
            }
        }
        public PublicKey getPublicKey() { return delegate.getPublicKey(); }
        public String toString() { return delegate.toString(); }
        public void verify(PublicKey key) throws javax.security.cert.CertificateException,
                NoSuchAlgorithmException, InvalidKeyException, NoSuchProviderException, SignatureException {
            try { delegate.verify(key); }
            catch (CertificateException e) { throw new javax.security.cert.CertificateException(e.getMessage()); }
        }
        public void verify(PublicKey key, String provider) throws javax.security.cert.CertificateException,
                NoSuchAlgorithmException, InvalidKeyException, NoSuchProviderException, SignatureException {
            try { delegate.verify(key, provider); }
            catch (CertificateException e) { throw new javax.security.cert.CertificateException(e.getMessage()); }
        }
    }

    static class Exchange implements java.security.Certificate {
        X509Certificate value;
        Exchange(X509Certificate value) { this.value = value; }
        public Principal getGuarantor() { return value.getIssuerX500Principal(); }
        public Principal getPrincipal() { return value.getSubjectX500Principal(); }
        public PublicKey getPublicKey() { return value.getPublicKey(); }
        public String getFormat() { return value.getType(); }
        public void encode(OutputStream out) throws IOException {
            try { out.write(value.getEncoded()); }
            catch (CertificateEncodingException e) { throw new IOException(e); }
        }
        public void decode(InputStream in) throws IOException {
            try { value = (X509Certificate) CertificateFactory.getInstance("X.509").generateCertificate(in); }
            catch (CertificateException e) { throw new IOException(e); }
        }
        public String toString(boolean detailed) {
            return detailed ? value.toString() : value.getSubjectX500Principal().getName();
        }
    }

    static class CertPathBuilderBridge extends CertPathBuilderSpi {
        final CertPathBuilder delegate;
        CertPathBuilderBridge(CertPathBuilder delegate) { super(); this.delegate = delegate; }
        public CertPathBuilderResult engineBuild(CertPathParameters params)
                throws CertPathBuilderException, InvalidAlgorithmParameterException {
            return delegate.build(params);
        }
    }

    static class LocalCertPathBuilder extends CertPathBuilder {
        LocalCertPathBuilder(CertPathBuilder delegate) {
            super(new CertPathBuilderBridge(delegate), delegate.getProvider(), delegate.getAlgorithm());
        }
    }

    static class CertPathValidatorBridge extends CertPathValidatorSpi {
        final CertPathValidator delegate;
        CertPathValidatorBridge(CertPathValidator delegate) { super(); this.delegate = delegate; }
        public CertPathValidatorResult engineValidate(CertPath certPath, CertPathParameters params)
                throws CertPathValidatorException, InvalidAlgorithmParameterException {
            return delegate.validate(certPath, params);
        }
    }

    static class LocalCertPathValidator extends CertPathValidator {
        LocalCertPathValidator(CertPathValidator delegate) {
            super(new CertPathValidatorBridge(delegate), delegate.getProvider(), delegate.getAlgorithm());
        }
    }

    static class CertificateFactoryBridge extends CertificateFactorySpi {
        final CertificateFactory delegate;
        CertificateFactoryBridge(CertificateFactory delegate) { super(); this.delegate = delegate; }
        public Certificate engineGenerateCertificate(InputStream inStream) throws CertificateException {
            return delegate.generateCertificate(inStream);
        }
        public Collection<? extends Certificate> engineGenerateCertificates(InputStream inStream)
                throws CertificateException {
            return delegate.generateCertificates(inStream);
        }
        public CRL engineGenerateCRL(InputStream inStream) throws CRLException {
            return delegate.generateCRL(inStream);
        }
        public Collection<? extends CRL> engineGenerateCRLs(InputStream inStream) throws CRLException {
            return delegate.generateCRLs(inStream);
        }
    }

    static class LocalCertificateFactory extends CertificateFactory {
        LocalCertificateFactory(CertificateFactory delegate) {
            super(new CertificateFactoryBridge(delegate), delegate.getProvider(), delegate.getType());
        }
    }

    static class CertStoreBridge extends CertStoreSpi {
        final CertStore delegate;
        CertStoreBridge(CertStore delegate) throws InvalidAlgorithmParameterException {
            super(delegate.getCertStoreParameters()); this.delegate = delegate;
        }
        public Collection<? extends Certificate> engineGetCertificates(CertSelector selector)
                throws CertStoreException {
            return delegate.getCertificates(selector);
        }
        public Collection<? extends CRL> engineGetCRLs(CRLSelector selector) throws CertStoreException {
            return delegate.getCRLs(selector);
        }
    }

    static class LocalCertStore extends CertStore {
        LocalCertStore(CertStore delegate) throws InvalidAlgorithmParameterException {
            super(new CertStoreBridge(delegate), delegate.getProvider(), delegate.getType(), delegate.getCertStoreParameters());
        }
    }

    static class Usage extends PKIXCertPathChecker {
        Usage() { super(); }
        public boolean isForwardCheckingSupported() { return true; }
        public void init(boolean forward) {}
        public Set<String> getSupportedExtensions() { return Set.of("2.5.29.15"); }
        public void check(Certificate cert, Collection<String> unresolved) throws CertPathValidatorException {
            boolean[] usage = ((X509Certificate) cert).getKeyUsage();
            if (usage == null || !usage[0]) throw new CertPathValidatorException("no digital signature");
            if (unresolved != null && unresolved.contains("2.5.29.15")) unresolved.remove("2.5.29.15");
        }
        public Object clone() { return super.clone(); }
    }

    static class LocalRevocations extends PKIXRevocationChecker {
        final X509CRL list;
        LocalRevocations(X509CRL list) { super(); this.list = list; }
        public void init(boolean forward) throws CertPathValidatorException {
            if (forward) throw new CertPathValidatorException("reverse only");
        }
        public boolean isForwardCheckingSupported() { return false; }
        public Set<String> getSupportedExtensions() { return Set.of(); }
        public void check(Certificate cert, Collection<String> unresolved) throws CertPathValidatorException {
            if (list.isRevoked(cert)) throw new CertPathValidatorException("local revocation");
        }
        public List<CertPathValidatorException> getSoftFailExceptions() { return List.of(); }
    }
}
