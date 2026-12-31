// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import java.util.Properties;
import javax.xml.transform.*;
import javax.xml.transform.sax.*;
import javax.xml.transform.stream.*;
import org.xml.sax.XMLFilter;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class TransformerPipelineTest {
    static class Stage extends Transformer {
        final Transformer delegate;
        Stage(Transformer delegate) { super(); this.delegate = delegate; }
        public void transform(Source xmlSource, Result outputTarget) throws TransformerException {
            delegate.transform(xmlSource, outputTarget);
        }
        public void setParameter(String name, Object value) { delegate.setParameter(name, value); }
        public Object getParameter(String name) { return delegate.getParameter(name); }
        public void clearParameters() { delegate.clearParameters(); }
        public void setURIResolver(URIResolver resolver) { delegate.setURIResolver(resolver); }
        public URIResolver getURIResolver() { return delegate.getURIResolver(); }
        public void setOutputProperties(Properties oformat) { delegate.setOutputProperties(oformat); }
        public Properties getOutputProperties() { return delegate.getOutputProperties(); }
        public void setOutputProperty(String name, String value) throws IllegalArgumentException {
            delegate.setOutputProperty(name, value);
        }
        public String getOutputProperty(String name) throws IllegalArgumentException {
            return delegate.getOutputProperty(name);
        }
        public void setErrorListener(ErrorListener listener) throws IllegalArgumentException {
            delegate.setErrorListener(listener);
        }
        public ErrorListener getErrorListener() { return delegate.getErrorListener(); }
    }

    static class Factory extends TransformerFactory {
        final TransformerFactory delegate;
        Factory(TransformerFactory delegate) { super(); this.delegate = delegate; }
        public Transformer newTransformer(Source source) throws TransformerConfigurationException {
            return delegate.newTransformer(source);
        }
        public Transformer newTransformer() throws TransformerConfigurationException {
            return delegate.newTransformer();
        }
        public Templates newTemplates(Source source) throws TransformerConfigurationException {
            return delegate.newTemplates(source);
        }
        public Source getAssociatedStylesheet(
                 Source source, String media, String title, String charset) throws TransformerConfigurationException {
            return delegate.getAssociatedStylesheet(source, media, title, charset);
        }
        public void setURIResolver(URIResolver resolver) { delegate.setURIResolver(resolver); }
        public URIResolver getURIResolver() { return delegate.getURIResolver(); }
        public void setFeature(String name, boolean value) throws TransformerConfigurationException {
            delegate.setFeature(name, value);
        }
        public boolean getFeature(String name) { return delegate.getFeature(name); }
        public void setAttribute(String name, Object value) { delegate.setAttribute(name, value); }
        public Object getAttribute(String name) { return delegate.getAttribute(name); }
        public void setErrorListener(ErrorListener listener) { delegate.setErrorListener(listener); }
        public ErrorListener getErrorListener() { return delegate.getErrorListener(); }
    }

    static class Events extends SAXTransformerFactory {
        final SAXTransformerFactory delegate;
        Events(SAXTransformerFactory delegate) { super(); this.delegate = delegate; }
        public TransformerHandler newTransformerHandler(Source src) throws TransformerConfigurationException {
            return delegate.newTransformerHandler(src);
        }
        public TransformerHandler newTransformerHandler(
                 Templates templates) throws TransformerConfigurationException {
            return delegate.newTransformerHandler(templates);
        }
        public TransformerHandler newTransformerHandler() throws TransformerConfigurationException {
            return delegate.newTransformerHandler();
        }
        public TemplatesHandler newTemplatesHandler() throws TransformerConfigurationException {
            return delegate.newTemplatesHandler();
        }
        public XMLFilter newXMLFilter(Source src) throws TransformerConfigurationException {
            return delegate.newXMLFilter(src);
        }
        public XMLFilter newXMLFilter(Templates templates) throws TransformerConfigurationException {
            return delegate.newXMLFilter(templates);
        }
        public Transformer newTransformer(Source source) throws TransformerConfigurationException {
            return delegate.newTransformer(source);
        }
        public Transformer newTransformer() throws TransformerConfigurationException {
            return delegate.newTransformer();
        }
        public Templates newTemplates(Source source) throws TransformerConfigurationException {
            return delegate.newTemplates(source);
        }
        public Source getAssociatedStylesheet(
                 Source source, String media, String title, String charset) throws TransformerConfigurationException {
            return delegate.getAssociatedStylesheet(source, media, title, charset);
        }
        public void setURIResolver(URIResolver resolver) { delegate.setURIResolver(resolver); }
        public URIResolver getURIResolver() { return delegate.getURIResolver(); }
        public void setFeature(String name, boolean value) throws TransformerConfigurationException {
            delegate.setFeature(name, value);
        }
        public boolean getFeature(String name) { return delegate.getFeature(name); }
        public void setAttribute(String name, Object value) { delegate.setAttribute(name, value); }
        public Object getAttribute(String name) { return delegate.getAttribute(name); }
        public void setErrorListener(ErrorListener listener) { delegate.setErrorListener(listener); }
        public ErrorListener getErrorListener() { return delegate.getErrorListener(); }
    }

    @Test void compiledTemplateReceivesEventsFromAnIdentityTransformAndResetsParameters() throws Exception {
        var provider = TransformerFactory.newDefaultInstance();
        var factory = new Factory(provider);
        var events = new Events(assertInstanceOf(SAXTransformerFactory.class, provider));
        var template = factory.newTemplates(new StreamSource(new StringReader("""
                <xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
                  <xsl:output method="text"/>
                  <xsl:param name="prefix" select="'default:'"/>
                  <xsl:template match="/">
                    <xsl:value-of select="concat($prefix, /item/@id)"/>
                  </xsl:template>
                </xsl:stylesheet>
                """)));
        var handler = events.newTransformerHandler(template);
        var output = new StringWriter();
        handler.setResult(new StreamResult(output));
        var transform = new Stage(handler.getTransformer());
        transform.setParameter("prefix", "event:");
        var identity = new Stage(factory.newTransformer());
        identity.transform(new StreamSource(new StringReader("<item id='7'/>")), new SAXResult(handler));
        assertEquals("event:7", output.toString());
        transform.clearParameters();
        var second = new StringWriter();
        transform.transform(new StreamSource(new StringReader("<item id='4'/>")), new StreamResult(second));
        assertEquals("default:4", second.toString());
    }
}
