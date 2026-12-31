// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import java.nio.charset.StandardCharsets;
import java.util.function.Consumer;
import javax.xml.crypto.*;
import javax.xml.crypto.dsig.*;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.parallel.ResourceLock;
import org.junit.jupiter.api.parallel.Resources;
import static org.junit.jupiter.api.Assertions.*;

@ResourceLock(Resources.SYSTEM_ERR)
class XmlDiagnosticTest {
    private final IOException cause = new IOException("missing receipt");

    private void check(Throwable error, Runnable standard, Consumer<PrintStream> bytes, Consumer<PrintWriter> chars) {
        var buffer = new ByteArrayOutputStream();
        try (var target = new PrintStream(buffer, true, StandardCharsets.UTF_8)) {
            var previous = System.err;
            try {
                System.setErr(target);
                standard.run();
            } finally {
                System.setErr(previous);
            }
            var report = buffer.toString(StandardCharsets.UTF_8);
            assertTrue(report.startsWith(error.toString()));
            assertTrue(report.contains("Caused by: " + cause));
            buffer.reset();
            bytes.accept(target);
            var explicit = buffer.toString(StandardCharsets.UTF_8);
            // JDK 25 prints the cause again after the no-argument overload dispatches
            // to the PrintStream overload on these two exception types.
            if (error instanceof XMLSignatureException || error instanceof TransformException) {
                var extra = new StringWriter();
                cause.printStackTrace(new PrintWriter(extra));
                assertEquals(explicit + extra, report);
            } else {
                assertEquals(explicit, report);
            }
            var text = new StringWriter();
            try (var writer = new PrintWriter(text)) { chars.accept(writer); }
            assertEquals(explicit, text.toString());
        }
    }

    @Test void bindingErrorsReportLinkedCausesToBothDefaultAndExplicitStreams() {
        var binding = new jakarta.xml.bind.JAXBException("binding", cause);
        var constraint = new jakarta.xml.bind.TypeConstraintException("constraint", cause);
        var original = System.err;
        var bytes = new ByteArrayOutputStream();
        try (var stream = new PrintStream(bytes)) {
            System.setErr(stream);
            binding.printStackTrace();
            String report = bytes.toString();
            assertTrue(report.contains("binding"));
            assertTrue(report.contains(cause.toString()));
            bytes.reset();
            binding.printStackTrace(stream);
            assertEquals(report, bytes.toString());
            bytes.reset();
            constraint.printStackTrace();
            assertTrue(bytes.toString().contains("constraint"));
            assertTrue(bytes.toString().contains(cause.toString()));
        } finally {
            System.setErr(original);
        }
    }

    @Test void xpathDiagnosticsIncludeExpressionFailureInAllDestinations() {
        var ex = new javax.xml.xpath.XPathException(cause);
        var original = System.err;
        var bytes = new ByteArrayOutputStream();
        try (var stream = new PrintStream(bytes)) {
            try {
                System.setErr(stream);
                ex.printStackTrace();
                assertTrue(bytes.toString().contains(cause.toString()));
                bytes.reset();
                new javax.xml.transform.TransformerException("template", cause).printStackTrace();
                assertTrue(bytes.toString().contains("template"));
                assertTrue(bytes.toString().contains(cause.toString()));
            } finally { System.setErr(original); }
            bytes.reset();
            ex.printStackTrace(stream);
            var text = new StringWriter();
            ex.printStackTrace(new PrintWriter(text));
            assertTrue(text.toString().contains(ex.toString()));
            assertEquals(text.toString(), bytes.toString());
        }
    }

    @Test void keySelectionFailureRetainsTheUnderlyingReadError() {
        var ex = new KeySelectorException("selection", cause);
        check(ex, ex::printStackTrace, ex::printStackTrace, ex::printStackTrace);
    }

    @Test void marshalFailureRetainsTheUnderlyingReadError() {
        var ex = new MarshalException("marshalling", cause);
        check(ex, ex::printStackTrace, ex::printStackTrace, ex::printStackTrace);
    }

    @Test void mechanismFailureRetainsTheUnderlyingReadError() {
        var ex = new NoSuchMechanismException("provider", cause);
        check(ex, ex::printStackTrace, ex::printStackTrace, ex::printStackTrace);
    }

    @Test void referenceFailureRetainsTheUnderlyingReadError() {
        var ex = new URIReferenceException("dereference", cause);
        check(ex, ex::printStackTrace, ex::printStackTrace, ex::printStackTrace);
    }

    @Test void transformFailureRetainsTheUnderlyingReadError() {
        var ex = new TransformException("transform", cause);
        check(ex, ex::printStackTrace, ex::printStackTrace, ex::printStackTrace);
    }

    @Test void signatureFailureRetainsTheUnderlyingReadError() {
        var ex = new XMLSignatureException("sign", cause);
        check(ex, ex::printStackTrace, ex::printStackTrace, ex::printStackTrace);
    }
}
