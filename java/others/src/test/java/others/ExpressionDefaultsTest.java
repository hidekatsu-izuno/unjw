// SPDX-License-Identifier: Apache-2.0
package others;

import java.util.*;
import jakarta.el.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class ExpressionDefaultsTest {
    static class BaseFactory extends ExpressionFactory {
        final ExpressionFactory delegate = ExpressionFactory.newInstance();
        BaseFactory() { super(); }
        public ValueExpression createValueExpression(Object value, Class<?> type) {
            return delegate.createValueExpression(value, type);
        }
        public ValueExpression createValueExpression(ELContext context, String expression, Class<?> type) {
            return delegate.createValueExpression(context, expression, type);
        }
        public MethodExpression createMethodExpression(ELContext context, String text, Class<?> result, Class<?>[] args) {
            return delegate.createMethodExpression(context, text, result, args);
        }
        public <T> T coerceToType(Object value, Class<T> type) { return delegate.coerceToType(value, type); }
    }

    static class ReadOnly extends ELResolver {
        final Map<String, Object> values;
        ReadOnly(Map<String, Object> values) { super(); this.values = values; }
        public Object getValue(ELContext ctx, Object base, Object key) {
            if (base != null || !values.containsKey(key)) return null;
            ctx.setPropertyResolved(base, key);
            return values.get(key);
        }
        public boolean isReadOnly(ELContext ctx, Object base, Object key) {
            getValue(ctx, base, key);
            return ctx.isPropertyResolved();
        }
        public Class<?> getType(ELContext ctx, Object base, Object key) {
            getValue(ctx, base, key);
            return null;
        }
        public void setValue(ELContext ctx, Object base, Object key, Object value) {
            if (isReadOnly(ctx, base, key)) throw new PropertyNotWritableException();
        }
        public Class<?> getCommonPropertyType(ELContext ctx, Object base) { return base == null ? String.class : null; }
    }

    @Test void baseFactoryCanEvaluateReadOnlyBindingsWithoutPredefinedFunctions() {
        ExpressionFactory factory = new BaseFactory();
        assertNull(factory.getInitFunctionMap());
        var context = new ExpressionBindingsTest.Context();
        context.resolver.add(new ReadOnly(Map.of("count", 3)));
        var expression = factory.createValueExpression(context, "#{count}", Integer.class);
        assertEquals(3, (Object) expression.getValue(context));
        assertTrue(expression.isReadOnly(context));
        assertThrows(PropertyNotWritableException.class, () -> expression.setValue(context, 9));
        assertEquals(3, (Object) expression.getValue(context));
    }

    static class Text extends Expression {
        final String text;
        Text(String value) { super(); text = value; }
        public String getExpressionString() { return text; }
        public boolean isLiteralText() { return true; }
        public boolean equals(Object other) { return other instanceof Text t && text.equals(t.text); }
        public int hashCode() { return text.hashCode(); }
    }

    static class Slot extends ValueExpression {
        String value;
        Slot() { super(); }
        public String getExpressionString() { return "#{slot}"; }
        public boolean isLiteralText() { return false; }
        public boolean equals(Object other) { return this == other; }
        public int hashCode() { return System.identityHashCode(this); }
        @SuppressWarnings("unchecked")
        public <T> T getValue(ELContext ctx) { return (T) value; }
        public void setValue(ELContext ctx, Object data) { value = ctx.convertToType(data, String.class); }
        public boolean isReadOnly(ELContext ctx) { return false; }
        public Class<?> getType(ELContext ctx) { return String.class; }
        public Class<?> getExpectedType() { return String.class; }
    }

    static class Append extends MethodExpression {
        final ValueExpression slot;
        Append(ValueExpression slot) { super(); this.slot = slot; }
        public String getExpressionString() { return "#{slot.concat}"; }
        public boolean isLiteralText() { return false; }
        public boolean equals(Object other) { return other instanceof Append a && slot.equals(a.slot); }
        public int hashCode() { return slot.hashCode(); }
        public MethodInfo getMethodInfo(ELContext ctx) {
            return new MethodInfo("concat", String.class, new Class<?>[]{String.class});
        }
        public Object invoke(ELContext ctx, Object[] arguments) {
            return slot.<String>getValue(ctx).concat((String) arguments[0]);
        }
    }

    @Test void customVariableCanBeAssignedThroughAnExpressionAndReadByAMethod() {
        var factory = ExpressionFactory.newInstance();
        var context = new StandardELContext(factory);
        ValueExpression slot = new Slot();
        context.getVariableMapper().setVariable("slot", slot);
        var binding = factory.createValueExpression(context, "#{slot}", String.class);
        binding.setValue(context, 12);
        assertNull(slot.getValueReference(context));
        MethodExpression append = new Append(slot);
        assertFalse(append.isParametersProvided());
        Map<Expression, String> suffixes = Map.of(new Text("weight"), "kg");
        assertEquals("12kg", append.invoke(context, new Object[]{suffixes.get(new Text("weight"))}));
        assertEquals("12", (Object) binding.getValue(context));
    }
}
