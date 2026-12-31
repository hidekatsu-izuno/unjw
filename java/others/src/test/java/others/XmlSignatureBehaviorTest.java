// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import java.math.BigInteger;
import java.security.*;
import java.util.*;
import javax.xml.crypto.*;
import javax.xml.crypto.dom.*;
import javax.xml.crypto.dsig.*;
import javax.xml.crypto.dsig.dom.*;
import javax.xml.crypto.dsig.keyinfo.*;
import javax.xml.crypto.dsig.spec.*;
import java.security.spec.AlgorithmParameterSpec;
import static others.InvocationEvidence.observed;
import javax.xml.parsers.DocumentBuilderFactory;
import org.junit.jupiter.api.Test;
import org.w3c.dom.*;
import static org.junit.jupiter.api.Assertions.*;

class XmlSignatureBehaviorTest {
    private final XMLSignatureFactory factory = XMLSignatureFactory.getInstance();
    private final KeyInfoFactory keys = new Keys(KeyInfoFactory.getInstance("DOM"));

    private static Document document() throws Exception {
        var doc = DocumentBuilderFactory.newDefaultNSInstance().newDocumentBuilder().newDocument();
        doc.appendChild(doc.createElementNS(null, "invoice"));
        return doc;
    }

    private static KeyPair pair() throws Exception {
        var generator = KeyPairGenerator.getInstance("EC");
        generator.initialize(256);
        return generator.generateKeyPair();
    }

    private SignedInfo signedInfo(Reference ref) throws Exception {
        var canonical = factory.newCanonicalizationMethod(CanonicalizationMethod.EXCLUSIVE, (XMLStructure) null);
        var algorithm = factory.newSignatureMethod(SignatureMethod.ECDSA_SHA256, null);
        return factory.newSignedInfo(canonical, algorithm, List.of(ref), "terms");
    }

    @Test void signatureValueAndReferencedElementAreValidatedSeparately() throws Exception {
        var doc = document();
        var root = doc.getDocumentElement();
        var item = doc.createElementNS(null, "total");
        item.setAttributeNS(null, "id", "amount");
        item.setTextContent("150");
        root.appendChild(item);
        var footer = root.appendChild(doc.createElementNS(null, "footer"));
        var pair = pair();
        var publicKey = InvocationEvidence.observed(PublicKey.class, pair.getPublic());
        var keyInfo = keys.newKeyInfo(List.of(keys.newKeyValue(publicKey)));
        var ref = factory.newReference("#amount", factory.newDigestMethod(DigestMethod.SHA256, null));
        var note = new DOMStructure(doc.createElementNS(null, "receipt"));
        var property = factory.newSignatureProperty(List.of(note), "#approval", "note");
        var properties = factory.newSignatureProperties(List.of(property), "metadata");
        var object = factory.newXMLObject(List.of(properties), "notes", null, null);
        var sig = factory.newXMLSignature(signedInfo(ref), keyInfo, List.of(object), "approval", "proof");
        var signingKey = InvocationEvidence.observed(PrivateKey.class, pair.getPrivate());
        var sign = new DOMSignContext(signingKey, root, footer);
        sign.setIdAttributeNS(item, null, "id");
        sign.putNamespacePrefix(XMLSignature.XMLNS, "sig");
        sig.sign(observed(XMLSignContext.class, sign));
        Node node = item.getNextSibling();
        assertEquals("sig:Signature", node.getNodeName());
        assertSame(footer, node.getNextSibling());
        var validate = new DOMValidateContext(KeySelector.singletonKeySelector(pair.getPublic()), node);
        validate.setIdAttributeNS(item, null, "id");
        validate.setProperty("javax.xml.crypto.dsig.cacheReference", true);
        var parsed = factory.unmarshalXMLSignature(validate);
        assertTrue(parsed.validate(observed(XMLValidateContext.class, validate)));
        assertEquals("approval", parsed.getId());
        assertEquals("proof", parsed.getSignatureValue().getId());
        assertArrayEquals(sig.getSignatureValue().getValue(), parsed.getSignatureValue().getValue());
        assertEquals(pair.getPublic(), ((KeyValue) parsed.getKeyInfo().getContent().getFirst()).getPublicKey());
        var metadata = (SignatureProperties) parsed.getObjects().getFirst().getContent().getFirst();
        assertEquals("metadata", metadata.getId());
        var info = parsed.getSignedInfo();
        assertEquals("terms", info.getId());
        assertEquals(CanonicalizationMethod.EXCLUSIVE, info.getCanonicalizationMethod().getAlgorithm());
        assertEquals(SignatureMethod.ECDSA_SHA256, info.getSignatureMethod().getAlgorithm());
        var checked = info.getReferences().getFirst();
        assertEquals(DigestMethod.SHA256, checked.getDigestMethod().getAlgorithm());
        assertArrayEquals(checked.getDigestValue(), checked.getCalculatedDigestValue());
        var uri = (DOMURIReference) checked;
        assertEquals("#amount", uri.getHere().getNodeValue());
        var nodes = (NodeSetData<?>) InvocationEvidence.observed(Data.class, checked.getDereferencedData());
        var contents = new ArrayList<Object>();
        nodes.iterator().forEachRemaining(contents::add);
        assertTrue(contents.contains(item));

        // Validation results are cached on the signature, so parse a fresh instance.
        item.setTextContent("151");
        var changed = factory.unmarshalXMLSignature(new DOMStructure(node));
        var again = new DOMValidateContext(pair.getPublic(), root);
        again.setNode(node);
        assertSame(node, again.getNode());
        again.setIdAttributeNS(item, null, "id");
        assertTrue(changed.getSignatureValue().validate(again));
        assertFalse(changed.getSignedInfo().getReferences().getFirst().validate(again));
        assertFalse(changed.validate(again));
    }

    @Test void detachedReceiptUsesTheSuppliedDigestAndLocalByteSource() throws Exception {
        var pair = pair();
        var bytes = "paid".getBytes(java.nio.charset.StandardCharsets.UTF_8);
        var digest = MessageDigest.getInstance("SHA-256").digest(bytes);
        var ref = factory.newReference("urn:receipt", factory.newDigestMethod(DigestMethod.SHA256, null),
                List.of(), null, "receipt", digest);
        digest[0] ^= 1;
        var root = document().getDocumentElement();
        var selector = KeySelector.singletonKeySelector(pair.getPrivate());
        var sign = new DOMSignContext(selector, root);
        sign.setURIDereferencer((uri, ctx) -> fail("Precomputed digest must not read the receipt"));
        var signature = factory.newXMLSignature(signedInfo(ref), null);
        signature.sign(sign);
        var validate = new DOMValidateContext(pair.getPublic(), root.getFirstChild());
        var requests = new ArrayList<String>();
        validate.setURIDereferencer((uri, ctx) -> {
            requests.add(uri.getURI());
            return new OctetStreamData(new ByteArrayInputStream(bytes));
        });
        assertTrue(factory.unmarshalXMLSignature(validate).validate(validate));
        assertEquals(List.of("urn:receipt"), requests);
    }

    @Test void selectorAndPositionFollowContextChangesBeforeSigning() throws Exception {
        var pair = pair();
        var root = document().getDocumentElement();
        var before = root.appendChild(root.getOwnerDocument().createElementNS(null, "end"));
        var selector = KeySelector.singletonKeySelector(pair.getPrivate());
        var sign = new DOMSignContext(selector, root, before);
        assertSame(root, sign.getParent());
        assertSame(before, sign.getNextSibling());
        sign.setNextSibling(null);
        sign.setParent(before);
        assertSame(before, sign.getParent());
        assertNull(sign.getNextSibling());
        assertThrows(NullPointerException.class, () -> sign.setParent(null));

        DOMCryptoContext dom = new Context();
        dom.setBaseURI("urn:invoice");
        assertThrows(IllegalArgumentException.class, () -> dom.setBaseURI("bad uri"));
        assertEquals("urn:invoice", dom.getBaseURI());
        assertNull(dom.getURIDereferencer());
        assertNull(dom.getProperty("invoice"));
        assertNull(dom.put("invoice", before));
        assertSame(before, dom.put("invoice", root));
        assertSame(root, dom.get("invoice"));
        assertEquals("fallback", dom.getNamespacePrefix("urn:test", "fallback"));
        assertNull(dom.putNamespacePrefix("urn:test", "inv"));
        assertEquals("inv", dom.getNamespacePrefix("urn:test", null));
        dom.setDefaultNamespacePrefix("base");
        assertEquals("base", dom.getDefaultNamespacePrefix());
        dom.setKeySelector(selector);
        assertSame(selector, dom.getKeySelector());
        XMLCryptoContext context = dom;
        assertEquals("base", context.getDefaultNamespacePrefix());
        context.setKeySelector(KeySelector.singletonKeySelector(pair.getPublic()));
        AlgorithmMethod method = factory.newSignatureMethod(SignatureMethod.ECDSA_SHA256, null);
        assertNull(method.getParameterSpec());
        var result = context.getKeySelector().select(null, KeySelector.Purpose.VERIFY, method, context);
        assertSame(pair.getPublic(), result.getKey());
    }

    @Test void issuerAndSerialSurviveKeyInfoMarshalling() throws Exception {
        var serial = new BigInteger("12345678901234567890");
        var issuer = keys.newX509IssuerSerial("CN=Example", serial);
        var info = keys.newKeyInfo(List.of(keys.newX509Data(List.of(issuer))));
        var parent = new DOMStructure(document().getDocumentElement());
        info.marshal(parent, null);
        var encoded = new DOMStructure(parent.getNode().getFirstChild());
        var data = (X509Data) keys.unmarshalKeyInfo(encoded).getContent().getFirst();
        var actual = (X509IssuerSerial) data.getContent().getFirst();
        assertEquals("CN=Example", actual.getIssuerName());
        assertEquals(serial, actual.getSerialNumber());
        assertEquals("DOM", factory.getMechanismType());
        assertFalse(factory.isFeatureSupported("urn:others:missing"));
        assertFalse(keys.isFeatureSupported("urn:others:missing"));
        assertFalse(encoded.isFeatureSupported("urn:others:missing"));
        XMLStructure structure = data;
        assertThrows(NullPointerException.class, () -> structure.isFeatureSupported(null));
    }

    @Test void base64ServiceWritesDecodedBytesToTheRequestedDestination() throws Exception {
        var element = document().createElementNS(XMLSignature.XMLNS, "Transform");
        element.setAttributeNS(null, "Algorithm", Transform.BASE64);
        var context = new Context();
        var structure = new DOMStructure(element);
        var service = TransformService.getInstance(Transform.BASE64, "DOM");
        service.init(structure, context);
        service.marshalParams(structure, context);
        var transform = factory.newTransform(Transform.BASE64, structure);
        var bytes = new ByteArrayOutputStream();
        var input = new ByteArrayInputStream(new byte[]{65, 81, 73, 68});
        assertNull(transform.transform(new OctetStreamData(input), context, bytes));
        assertArrayEquals(new byte[]{1, 2, 3}, bytes.toByteArray());
    }

    @Test void selectorRejectsUnavailableSigningMaterialBeforeReturningASignature() throws Exception {
        class Unavailable extends KeySelector {
            Unavailable() { super(); }
            public KeySelectorResult select(KeyInfo info, Purpose purpose, AlgorithmMethod algorithm,
                                            XMLCryptoContext context) throws KeySelectorException {
                assertSame(Purpose.SIGN, purpose);
                assertEquals(SignatureMethod.ECDSA_SHA256, algorithm.getAlgorithm());
                assertSame(this, context.getKeySelector());
                throw new KeySelectorException("no signing key");
            }
        }
        var root = document().getDocumentElement();
        var context = new DOMSignContext(new Unavailable(), root);
        var ref = factory.newReference("", factory.newDigestMethod(DigestMethod.SHA256, null));
        var signature = factory.newXMLSignature(signedInfo(ref), null);
        var failure = assertThrows(XMLSignatureException.class, () -> signature.sign(context));
        var reason = assertInstanceOf(KeySelectorException.class, failure.getCause());
        assertEquals("no signing key", reason.getMessage());
        assertNull(signature.getSignatureValue().getValue());
    }

    @Test void xpathFilterLabelsMatchTheMarshalledOperations() throws Exception {
        var filters = List.of(XPathType.Filter.INTERSECT, XPathType.Filter.SUBTRACT, XPathType.Filter.UNION);
        var expressions = filters.stream().map(filter -> new XPathType("/invoice", filter)).toList();
        var spec = new javax.xml.crypto.dsig.spec.XPathFilter2ParameterSpec(expressions);
        TransformService service = new Service(TransformService.getInstance(Transform.XPATH2, "DOM"));
        service.init(spec);
        assertSame(spec, InvocationEvidence.observed(javax.xml.crypto.dsig.spec.TransformParameterSpec.class,
                service.getParameterSpec()));
        var transform = document().createElementNS(XMLSignature.XMLNS, "Transform");
        service.marshalParams(new DOMStructure(transform), new Context());
        var nodes = transform.getElementsByTagNameNS(Transform.XPATH2, "XPath");
        assertEquals(3, nodes.getLength());
        for (int i = 0; i < nodes.getLength(); i++) {
            var node = (Element) nodes.item(i);
            assertEquals(filters.get(i).toString(), node.getAttribute("Filter"));
            assertEquals("/invoice", node.getTextContent());
        }
    }

    static class Context extends DOMCryptoContext {
        Context() { super(); }
    }

    @Test void factoriesRespectAlgorithmSpecificParameters() throws Exception {
        var factory = new Signatures(this.factory);
        var prefixes = new ExcC14NParameterSpec(List.of("ds"));
        var canonical = factory.newCanonicalizationMethod(CanonicalizationMethod.EXCLUSIVE, prefixes);
        assertSame(prefixes, observed(C14NMethodParameterSpec.class, canonical.getParameterSpec()));
        var length = new HMACParameterSpec(256);
        var method = factory.newSignatureMethod(SignatureMethod.HMAC_SHA256, length);
        assertSame(length, observed(SignatureMethodParameterSpec.class, method.getParameterSpec()));
        DigestMethodParameterSpec unsupported = new DigestMethodParameterSpec() {};
        assertThrows(InvalidAlgorithmParameterException.class, () ->
                factory.newDigestMethod(DigestMethod.SHA256, unsupported));
        assertSame(unsupported, observed(DigestMethodParameterSpec.class, factory.lastDigestParameters));
        assertNull(factory.newDigestMethod(DigestMethod.SHA256, null).getParameterSpec());
    }

    static class Signatures extends XMLSignatureFactory {
        AlgorithmParameterSpec lastDigestParameters;
        final XMLSignatureFactory delegate;
        Signatures(XMLSignatureFactory delegate) { super(); this.delegate = delegate; }
        public XMLSignature newXMLSignature(SignedInfo si, KeyInfo ki) {
            return delegate.newXMLSignature(si, ki);
        }
        public XMLSignature newXMLSignature(SignedInfo si, KeyInfo ki, List<? extends XMLObject> objects, String id, String signatureValueId) {
            return delegate.newXMLSignature(si, ki, objects, id, signatureValueId);
        }
        public Reference newReference(String uri, DigestMethod dm) { return delegate.newReference(uri, dm); }
        public Reference newReference(String uri, DigestMethod dm, List<? extends Transform> transforms, String type, String id) {
            return delegate.newReference(uri, dm, transforms, type, id);
        }
        public Reference newReference(String uri, DigestMethod dm, List<? extends Transform> transforms, String type, String id, byte[] digestValue) {
            return delegate.newReference(uri, dm, transforms, type, id, digestValue);
        }
        public Reference newReference(String uri, DigestMethod dm, List<? extends Transform> appliedTransforms, Data result, List<? extends Transform> transforms, String type, String id) {
            return delegate.newReference(uri, dm, appliedTransforms, result, transforms, type, id);
        }
        public SignedInfo newSignedInfo(CanonicalizationMethod cm, SignatureMethod sm, List<? extends Reference> references) {
            return delegate.newSignedInfo(cm, sm, references);
        }
        public SignedInfo newSignedInfo(CanonicalizationMethod cm, SignatureMethod sm, List<? extends Reference> references, String id) {
            return delegate.newSignedInfo(cm, sm, references, id);
        }
        public XMLObject newXMLObject(List<? extends XMLStructure> content, String id, String mimeType, String encoding) {
            return delegate.newXMLObject(content, id, mimeType, encoding);
        }
        public Manifest newManifest(List<? extends Reference> references) {
            return delegate.newManifest(references);
        }
        public Manifest newManifest(List<? extends Reference> references, String id) {
            return delegate.newManifest(references, id);
        }
        public SignatureProperty newSignatureProperty(List<? extends XMLStructure> content, String target, String id) {
            return delegate.newSignatureProperty(content, target, id);
        }
        public SignatureProperties newSignatureProperties(List<? extends SignatureProperty> properties, String id) {
            return delegate.newSignatureProperties(properties, id);
        }
        public DigestMethod newDigestMethod(String algorithm, DigestMethodParameterSpec params)
                throws NoSuchAlgorithmException, InvalidAlgorithmParameterException {
            lastDigestParameters = params;
            return delegate.newDigestMethod(algorithm, params);
        }
        public SignatureMethod newSignatureMethod(String algorithm, SignatureMethodParameterSpec params)
                throws NoSuchAlgorithmException, InvalidAlgorithmParameterException {
            return delegate.newSignatureMethod(algorithm, params);
        }
        public Transform newTransform(String algorithm, TransformParameterSpec params)
                throws NoSuchAlgorithmException, InvalidAlgorithmParameterException {
            return delegate.newTransform(algorithm, params);
        }
        public Transform newTransform(String algorithm, XMLStructure params)
                throws NoSuchAlgorithmException, InvalidAlgorithmParameterException {
            return delegate.newTransform(algorithm, params);
        }
        public CanonicalizationMethod newCanonicalizationMethod( String algorithm, C14NMethodParameterSpec params)
                throws NoSuchAlgorithmException, InvalidAlgorithmParameterException {
            return delegate.newCanonicalizationMethod(algorithm, params);
        }
        public CanonicalizationMethod newCanonicalizationMethod( String algorithm, XMLStructure params)
                throws NoSuchAlgorithmException, InvalidAlgorithmParameterException {
            return delegate.newCanonicalizationMethod(algorithm, params);
        }
        public XMLSignature unmarshalXMLSignature(XMLValidateContext context) throws MarshalException {
            return delegate.unmarshalXMLSignature(context);
        }
        public XMLSignature unmarshalXMLSignature(XMLStructure xmlStructure) throws MarshalException {
            return delegate.unmarshalXMLSignature(xmlStructure);
        }
        public boolean isFeatureSupported(String feature) { return delegate.isFeatureSupported(feature); }
        public URIDereferencer getURIDereferencer() { return delegate.getURIDereferencer(); }
    }

    static class Keys extends KeyInfoFactory {
        final KeyInfoFactory delegate;
        Keys(KeyInfoFactory delegate) { super(); this.delegate = delegate; }
        public KeyInfo newKeyInfo(List<? extends XMLStructure> content) { return delegate.newKeyInfo(content); }
        public KeyInfo newKeyInfo(List<? extends XMLStructure> content, String id) {
            return delegate.newKeyInfo(content, id);
        }
        public KeyName newKeyName(String name) { return delegate.newKeyName(name); }
        public KeyValue newKeyValue(PublicKey key) throws KeyException { return delegate.newKeyValue(key); }
        public PGPData newPGPData(byte[] keyId) { return delegate.newPGPData(keyId); }
        public PGPData newPGPData(byte[] keyId, byte[] keyPacket, List<? extends XMLStructure> other) {
            return delegate.newPGPData(keyId, keyPacket, other);
        }
        public PGPData newPGPData(byte[] keyPacket, List<? extends XMLStructure> other) {
            return delegate.newPGPData(keyPacket, other);
        }
        public RetrievalMethod newRetrievalMethod(String uri) { return delegate.newRetrievalMethod(uri); }
        public RetrievalMethod newRetrievalMethod(String uri, String type, List<? extends Transform> transforms) {
            return delegate.newRetrievalMethod(uri, type, transforms);
        }
        public X509Data newX509Data(List<?> content) { return delegate.newX509Data(content); }
        public X509IssuerSerial newX509IssuerSerial(String issuerName, BigInteger serialNumber) {
            return delegate.newX509IssuerSerial(issuerName, serialNumber);
        }
        public boolean isFeatureSupported(String feature) { return delegate.isFeatureSupported(feature); }
        public URIDereferencer getURIDereferencer() { return delegate.getURIDereferencer(); }
        public KeyInfo unmarshalKeyInfo(XMLStructure xmlStructure) throws MarshalException {
            return delegate.unmarshalKeyInfo(xmlStructure);
        }
    }

    static class Service extends TransformService {
        final TransformService delegate;
        Service(TransformService delegate) { super(); this.delegate = delegate; }
        public void init(TransformParameterSpec params) throws InvalidAlgorithmParameterException {
            delegate.init(params);
        }
        public void marshalParams(XMLStructure parent, XMLCryptoContext context) throws MarshalException {
            delegate.marshalParams(parent, context);
        }
        public void init(XMLStructure parent, XMLCryptoContext context) throws InvalidAlgorithmParameterException {
            delegate.init(parent, context);
        }
        public AlgorithmParameterSpec getParameterSpec() {
            return delegate.getParameterSpec();
        }
        public Data transform(Data data, XMLCryptoContext context) throws TransformException {
            return delegate.transform(data, context);
        }
        public Data transform(Data data, XMLCryptoContext context, OutputStream os) throws TransformException {
            return delegate.transform(data, context, os);
        }
        public boolean isFeatureSupported(String feature) { return delegate.isFeatureSupported(feature); }
    }
}
