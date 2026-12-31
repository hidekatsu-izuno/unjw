// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.StringReader;
import java.util.*;
import javax.xml.namespace.*;
import javax.xml.xpath.*;
import org.xml.sax.InputSource;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

public class XPathResolutionTest {
    public static class Factory extends XPathFactory {
        final XPathFactory factory = XPathFactory.newDefaultInstance();
        public Factory() { super(); }
        public boolean isObjectModelSupported(String model) { return factory.isObjectModelSupported(model); }
        public void setFeature(String name, boolean value) throws XPathFactoryConfigurationException {
            factory.setFeature(name, value);
        }
        public boolean getFeature(String name) throws XPathFactoryConfigurationException { return factory.getFeature(name); }
        public void setXPathVariableResolver(XPathVariableResolver variables) { factory.setXPathVariableResolver(variables); }
        public void setXPathFunctionResolver(XPathFunctionResolver functions) { factory.setXPathFunctionResolver(functions); }
        public XPath newXPath() { return factory.newXPath(); }
    }

    static InputSource sample() {
        return new InputSource(new StringReader("<data><n>7</n><n>4</n><n>9</n></data>"));
    }

    @Test void variableSelectsNodesInDocumentOrderAndEvaluationCanReturnAScalar() throws Exception {
        var factory = XPathFactory.newInstance(XPathFactory.DEFAULT_OBJECT_MODEL_URI);
        XPathVariableResolver variables = name -> name.equals(new QName("minimum")) ? 6 : null;
        factory.setXPathVariableResolver(variables);
        assertNull(variables.resolveVariable(new QName("unknown")));
        var path = factory.newXPath();
        XPathExpression selected = path.compile("/data/n[. > $minimum]");
        XPathEvaluationResult<?> result = selected.evaluateExpression(sample());
        assertEquals(XPathEvaluationResult.XPathResultType.NODESET, result.type());
        XPathNodes nodes = (XPathNodes) result.value();
        var it = nodes.iterator();
        assertEquals("7", it.next().getTextContent());
        assertEquals("9", it.next().getTextContent());
        assertFalse(it.hasNext());
        assertEquals(16.0, path.compile("sum(/data/n[. > $minimum])").evaluate(sample(), XPathConstants.NUMBER));
    }

    @Test void configuredFunctionResolvesByQualifiedNameAndArity() throws Exception {
        var factory = XPathFactory.newInstance(XPathFactory.DEFAULT_OBJECT_MODEL_URI,
                Factory.class.getName(), getClass().getClassLoader());
        var twice = new QName("urn:calc", "twice");
        XPathFunction function = values -> 2 * ((Number) values.getFirst()).doubleValue();
        XPathFunctionResolver resolver = (name, arity) -> twice.equals(name) && arity == 1 ? function : null;
        assertNull(resolver.resolveFunction(twice, 2));
        assertEquals(6.0, resolver.resolveFunction(twice, 1).evaluate(List.of(3)));
        factory.setXPathFunctionResolver(resolver);
        var path = factory.newXPath();
        path.setNamespaceContext(new NamespaceContext() {
            public String getNamespaceURI(String prefix) { return "c".equals(prefix) ? "urn:calc" : ""; }
            public String getPrefix(String uri) { return "urn:calc".equals(uri) ? "c" : null; }
            public Iterator<String> getPrefixes(String uri) {
                return "urn:calc".equals(uri) ? List.of("c").iterator() : Collections.emptyIterator();
            }
        });
        assertEquals(40.0, path.evaluate("c:twice(sum(/data/n))", sample(), XPathConstants.NUMBER));
    }
}
