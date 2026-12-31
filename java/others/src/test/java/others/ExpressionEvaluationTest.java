// SPDX-License-Identifier: Apache-2.0
package others;

import java.util.*;
import jakarta.el.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class ExpressionEvaluationTest {
    private final ExpressionFactory factory = ExpressionFactory.newInstance();
    private final StandardELContext context = new StandardELContext(factory);

    @Test void listenerSeesTheResolvedMapKeyBetweenEvaluationCallbacks() {
        var trace = new ArrayList<String>();
        var data = Map.of("count", 4);
        context.getVariableMapper().setVariable("row", factory.createValueExpression(data, Map.class));
        var expression = factory.createValueExpression(context, "#{row.count + 2}", Long.class);
        class Trace extends EvaluationListener {
            Trace() { super(); }
            public void beforeEvaluation(ELContext ctx, String text) {
                super.beforeEvaluation(ctx, text);
                trace.add("before:" + text);
            }
            public void propertyResolved(ELContext ctx, Object base, Object key) {
                super.propertyResolved(ctx, base, key);
                if (base == data) trace.add("key:" + key);
            }
            public void afterEvaluation(ELContext ctx, String text) {
                super.afterEvaluation(ctx, text);
                trace.add("after:" + text);
            }
        }
        context.addEvaluationListener(new Trace());
        assertEquals(Long.valueOf(6), (Object) expression.getValue(context));
        assertEquals(List.of("before:#{row.count + 2}", "key:count", "after:#{row.count + 2}"), trace);
    }

    @Test void derivedContextCanReadParentBindingsAndEvaluateStreamPipeline() {
        var values = List.of(1, 2, 3, 4);
        context.getVariableMapper().setVariable("items", factory.createValueExpression(values, List.class));
        var child = new StandardELContext(context);
        assertNotNull(factory.getStreamELResolver());
        var sum = factory.createValueExpression(child, "#{items.stream().filter(n -> n > 2).sum()}", Long.class);
        assertEquals(Long.valueOf(7), (Object) sum.getValue(child));
        assertSame(values, context.getVariableMapper().resolveVariable("items").getValue(context));
    }
}
