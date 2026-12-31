// SPDX-License-Identifier: Apache-2.0
package others;

import java.lang.reflect.Method;
import java.util.*;
import jakarta.el.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

public class ExpressionBindingsTest {
    static class Functions extends FunctionMapper {
        final Map<String, Method> bindings = new HashMap<>();
        Functions() { super(); }
        public Method resolveFunction(String prefix, String name) { return bindings.get(prefix + ":" + name); }
        public void mapFunction(String prefix, String name, Method method) { bindings.put(prefix + ":" + name, method); }
    }

    static class Variables extends VariableMapper {
        final Map<String, ValueExpression> bindings = new HashMap<>();
        Variables() { super(); }
        public ValueExpression resolveVariable(String name) { return bindings.get(name); }
        public ValueExpression setVariable(String name, ValueExpression value) {
            return value == null ? bindings.remove(name) : bindings.put(name, value);
        }
    }

    static class Context extends ELContext {
        final CompositeELResolver resolver = new CompositeELResolver();
        final Functions functions = new Functions();
        final Variables variables = new Variables();
        Context() {
            super();
            resolver.add(new MapELResolver());
            resolver.add(new BeanELResolver());
        }
        public ELResolver getELResolver() { return resolver; }
        public FunctionMapper getFunctionMapper() { return functions; }
        public VariableMapper getVariableMapper() { return variables; }
    }

    final Context context = new Context();
    final ExpressionFactory factory = ExpressionFactory.newInstance();

    @Test void compiledExpressionsRetainTheOriginalVariableBinding() throws Exception {
        assertThrows(NullPointerException.class, () -> context.putContext(null, "invalid"));
        context.putContext(String.class, "local");
        assertEquals("local", context.getContext(String.class));
        context.functions.mapFunction("math", "positive", Math.class.getMethod("abs", int.class));
        var initial = factory.createValueExpression(-7, Integer.class);
        assertNull(context.variables.setVariable("delta", initial));
        var compiled = factory.createValueExpression(context, "#{math:positive(delta)}", Integer.class);
        assertSame(initial, context.variables.setVariable("delta", factory.createValueExpression(-3, Integer.class)));
        assertEquals(7, (Object) compiled.getValue(context));
        var current = factory.createValueExpression(context, "#{math:positive(delta)}", Integer.class);
        assertEquals(3, (Object) current.getValue(context));
    }

    public static class Item {
        public String label(String suffix) { return "code-" + suffix; }
    }

    @Test void explicitArgumentsOverrideTheInvocationArray() {
        context.variables.setVariable("item", factory.createValueExpression(new Item(), Item.class));
        var external = factory.createMethodExpression(context, "#{item.label}", String.class,
                new Class<?>[]{String.class});
        var inline = factory.createMethodExpression(context, "#{item.label('A')}", String.class,
                new Class<?>[]{String.class});
        assertFalse(external.isParametersProvided());
        assertTrue(inline.isParametersProvided());
        assertEquals("code-A", inline.invoke(context, new Object[]{"B"}));
        assertEquals("code-B", external.invoke(context, new Object[]{"B"}));
    }

    static class Size extends TypeConverter {
        Size() { super(); }
        public <T> T convertToType(ELContext context, Object value, Class<T> type) {
            if (value instanceof List<?> list && type == Integer.class) {
                context.setPropertyResolved(true);
                return type.cast(list.size());
            }
            return null;
        }
    }

    @Test void conversionOnlyMarksRecognizedPairsAsResolved() {
        TypeConverter sizes = new Size();
        assertNull(sizes.convertToType(context, "abc", Integer.class));
        assertFalse(context.isPropertyResolved());
        assertEquals(2, sizes.convertToType(context, List.of("a", "b"), Integer.class));
        assertTrue(context.isPropertyResolved());
    }
}
