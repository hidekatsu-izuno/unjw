// SPDX-License-Identifier: Apache-2.0
package others;

import java.beans.*;
import java.io.*;
import java.nio.charset.StandardCharsets;
import java.util.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

public class BeanPersistenceTest {
    public static class Invoice {
        private final int id;
        private String label = "";
        public Invoice(int id) { this.id = id; }
        public int getId() { return id; }
        public String getLabel() { return label; }
        public void setLabel(String value) { label = value; }
    }

    private static class InvoiceDelegate extends PersistenceDelegate {
        final List<String> events = new ArrayList<>();
        InvoiceDelegate() { super(); }
        protected boolean mutatesTo(Object oldValue, Object copy) {
            return super.mutatesTo(oldValue, copy) && ((Invoice) oldValue).getId() == ((Invoice) copy).getId();
        }
        protected Expression instantiate(Object oldValue, Encoder encoder) {
            InvocationEvidence.callback();
            events.add("create");
            return new Expression(oldValue, Invoice.class, "new", new Object[]{((Invoice) oldValue).getId()});
        }
        protected void initialize(Class<?> type, Object oldValue, Object copy, Encoder encoder) {
            super.initialize(type, oldValue, copy, encoder);
            var source = (Invoice) oldValue;
            if (!source.getLabel().equals(((Invoice) copy).getLabel())) {
                events.add("update");
                encoder.writeStatement(new Statement(source, "setLabel", new Object[]{source.getLabel()}));
            }
        }
    }

    @Test void delegateReusesTheCopyAndOnlyEmitsChanges() {
        var delegate = new InvoiceDelegate();
        var encoder = new Encoder();
        encoder.setPersistenceDelegate(Invoice.class, delegate);
        var invoice = new Invoice(8);
        assertFalse(delegate.mutatesTo(invoice, new Invoice(9)));
        assertFalse(delegate.mutatesTo(invoice, "unrelated"));
        PersistenceDelegate policy = delegate;
        policy.writeObject(invoice, encoder);
        var copy = (Invoice) encoder.get(invoice);
        assertNotSame(invoice, copy);
        assertEquals(8, copy.getId());
        invoice.setLabel("ready");
        policy.writeObject(invoice, encoder);
        policy.writeObject(invoice, encoder);
        assertSame(copy, encoder.get(invoice));
        assertEquals("ready", copy.getLabel());
        assertEquals(List.of("create", "update"), delegate.events);
    }

    private static class ById extends DefaultPersistenceDelegate {
        ById() { super(new String[]{"id"}); }
        protected boolean mutatesTo(Object source, Object copy) {
            return super.mutatesTo(source, copy) && ((Invoice) source).getId() == ((Invoice) copy).getId();
        }
        protected void initialize(Class<?> type, Object source, Object copy, Encoder encoder) {
            super.initialize(type, source, copy, encoder);
        }
    }

    @Test void constructorPropertiesAndMutableStateRoundTripWithSharedIdentity() {
        var bytes = new ByteArrayOutputStream();
        var errors = new ArrayList<Exception>();
        var original = new Invoice(42);
        original.setLabel("請求 & <確認>");
        try (var encoder = new XMLEncoder(bytes, "UTF-8", true, 0)) {
            encoder.setExceptionListener(errors::add);
            encoder.setPersistenceDelegate(Invoice.class, new ById());
            encoder.writeObject(original);
            encoder.writeObject(original);
        }
        assertTrue(errors.isEmpty(), errors::toString);
        var xml = bytes.toString(StandardCharsets.UTF_8);
        assertTrue(xml.contains("&amp;"));
        assertTrue(xml.contains("&lt;確認&gt;"));
        var decoder = new XMLDecoder(new ByteArrayInputStream(bytes.toByteArray()), null, errors::add);
        try {
            var copy = (Invoice) decoder.readObject();
            assertEquals(42, copy.getId());
            assertEquals(original.getLabel(), copy.getLabel());
            assertSame(copy, decoder.readObject());
        } finally {
            decoder.close();
        }
        assertTrue(errors.isEmpty(), errors::toString);
    }

    public static class Owner {
        private final Invoice current = new Invoice(18);
        public Invoice getCurrent() { return current; }
        public void mark(String label) { current.setLabel(label); }
    }

    @Test void ownerExpressionsAreResolvedAgainstTheReceivingObject() {
        var source = new Owner();
        var bytes = new ByteArrayOutputStream();
        var errors = new ArrayList<Exception>();
        try (var encoder = new XMLEncoder(bytes)) {
            encoder.setExceptionListener(errors::add);
            encoder.setOwner(source);
            var statement = new Statement(source, "mark", new Object[]{"received"});
            assertTrue(statement.toString().contains("mark"));
            encoder.writeStatement(statement);
            var expression = new Expression(source.getCurrent(), source, "getCurrent", new Object[0]);
            assertTrue(expression.toString().contains("getCurrent"));
            encoder.writeExpression(expression);
            encoder.writeObject(source.getCurrent());
        }
        assertTrue(errors.isEmpty(), errors::toString);
        var destination = new Owner();
        try (var decoder = new XMLDecoder(new ByteArrayInputStream(bytes.toByteArray()), destination)) {
            decoder.setExceptionListener(errors::add);
            assertSame(destination.getCurrent(), decoder.readObject());
            assertEquals("received", destination.getCurrent().getLabel());
        }
        assertTrue(errors.isEmpty(), errors::toString);
    }

    @Test void encoderBindsTheExpressionResultOnceAndUsesItForUpdates() {
        var encoder = new Encoder();
        var source = new Invoice(11);
        encoder.setPersistenceDelegate(Invoice.class, new ById());
        var create = new Expression(source, Invoice.class, "new", new Object[]{11});
        encoder.writeExpression(create);
        var copy = (Invoice) encoder.get(source);
        assertEquals(11, copy.getId());
        encoder.writeExpression(create);
        assertSame(copy, encoder.get(source));
        encoder.writeStatement(new Statement(source, "setLabel", new Object[]{"duplicate"}));
        assertEquals("duplicate", copy.getLabel());
        assertEquals("", source.getLabel());
    }
}
