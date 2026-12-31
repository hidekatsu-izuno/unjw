// SPDX-License-Identifier: Apache-2.0

package others;

import java.io.*;
import java.util.*;
import javax.script.*;
import org.junit.jupiter.api.Test;
import static javax.script.ScriptContext.*;
import static org.junit.jupiter.api.Assertions.*;

class ScriptScopeTest {
    // The test language consists of a single variable name. AbstractScriptEngine
    // supplies the overload dispatch and controls the scope used for evaluation.
    private static class Lookup extends AbstractScriptEngine {
        Lookup() { super(); }
        Lookup(Bindings bindings) { super(bindings); }
        public Bindings createBindings() { return new SimpleBindings(); }
        public ScriptEngineFactory getFactory() { return null; }

        public Object eval(String key, ScriptContext context) {
            return context.getAttribute(key);
        }

        public Object eval(Reader reader, ScriptContext context) throws ScriptException {
            try {
                return eval(new BufferedReader(reader).readLine(), context);
            } catch (IOException failure) {
                throw new ScriptException(failure);
            }
        }

        ScriptContext active() { return context; }

        ScriptContext temporary(Bindings local) {
            return getScriptContext(local);
        }
    }

    @Test
    void localBindingsShadowGlobalWithoutMutatingTheParent() throws Exception {
        SimpleBindings globals = new SimpleBindings();
        globals.put("name", "global");
        SimpleBindings locals = new SimpleBindings();
        locals.put("name", "local");
        AbstractScriptEngine engine = new Lookup(locals);
        engine.setBindings(globals, GLOBAL_SCOPE);
        assertSame(globals, engine.getBindings(GLOBAL_SCOPE));
        assertEquals("local", engine.eval("name"));
        assertEquals("local", engine.eval(new StringReader("name")));
        SimpleBindings temporary = new SimpleBindings();
        assertEquals("global", engine.eval("name", temporary));
        temporary.put("name", "temporary");
        assertEquals("temporary", engine.eval(new StringReader("name"), temporary));
        assertEquals("local", engine.get("name"));
        engine.put("name", "updated");
        assertEquals("updated", locals.get("name"));
        assertEquals("global", globals.get("name"));
        assertThrows(NullPointerException.class, () -> engine.eval("name", (Bindings) null));
    }

    @Test
    void temporaryContextsReuseStreamsAndGlobalBindings() {
        var source = new SimpleScriptContext();
        source.setBindings(new SimpleBindings(), GLOBAL_SCOPE);
        var input = new StringReader("data");
        var output = new StringWriter();
        var errors = new StringWriter();
        source.setReader(input);
        source.setWriter(output);
        source.setErrorWriter(errors);
        assertSame(input, source.getReader());
        assertSame(output, source.getWriter());
        assertSame(errors, source.getErrorWriter());
        Lookup lookup = new Lookup();
        AbstractScriptEngine engine = lookup;
        engine.setContext(source);
        assertSame(source, engine.getContext());
        var local = new SimpleBindings();
        ScriptContext temporary = lookup.temporary(local);
        assertSame(local, temporary.getBindings(ENGINE_SCOPE));
        assertSame(source.getBindings(GLOBAL_SCOPE), temporary.getBindings(GLOBAL_SCOPE));
        assertSame(input, temporary.getReader());
        assertSame(output, temporary.getWriter());
        assertSame(errors, temporary.getErrorWriter());
        temporary.setErrorWriter(new StringWriter());
        assertSame(errors, source.getErrorWriter());
    }

    @Test
    void explicitContextOverridesEngineStateForOneEvaluation() throws Exception {
        ScriptEngine engine = new Lookup();
        var current = new SimpleScriptContext();
        engine.setContext(current);
        Bindings bindings = new SimpleBindings();
        bindings.putAll(Map.of("a", 1));
        assertTrue(bindings.containsKey("a"));
        engine.setBindings(bindings, ENGINE_SCOPE);
        var other = new SimpleScriptContext();
        other.setAttribute("a", 2, ENGINE_SCOPE);
        assertEquals(2, engine.eval("a", other));
        assertEquals(2, engine.eval(new StringReader("a"), other));
        assertSame(current, engine.getContext());
        assertEquals(1, engine.getContext().getAttribute("a", ENGINE_SCOPE));
    }

    @Test
    void lookupOrderChangesAfterRemoval() {
        SimpleScriptContext context = new SimpleScriptContext();
        assertEquals(List.of(ENGINE_SCOPE, GLOBAL_SCOPE), context.getScopes());
        context.setBindings(new SimpleBindings(), GLOBAL_SCOPE);
        context.setAttribute("item", "outer", GLOBAL_SCOPE);
        context.setAttribute("item", "inner", ENGINE_SCOPE);
        assertEquals(ENGINE_SCOPE, context.getAttributesScope("item"));
        assertEquals("outer", context.getAttribute("item", GLOBAL_SCOPE));
        assertEquals("inner", context.getAttribute("item"));
        assertEquals("inner", context.removeAttribute("item", ENGINE_SCOPE));
        assertEquals(GLOBAL_SCOPE, context.getAttributesScope("item"));
        assertEquals("outer", context.getAttribute("item"));
        assertThrows(IllegalArgumentException.class, () -> context.getBindings(999));
        assertThrows(NullPointerException.class, () -> context.setBindings(null, ENGINE_SCOPE));
    }

    @Test
    void bindingViewsReflectChangesAndRejectInvalidNames() {
        SimpleBindings values = new SimpleBindings();
        assertThrows(IllegalArgumentException.class, () -> values.put("", 1));
        assertThrows(NullPointerException.class, () -> values.put(null, 1));
        values.put("one", 1);
        values.put("two", 2);
        assertTrue(values.containsKey("two"));
        assertTrue(values.containsValue(2));
        Set<String> keys = values.keySet();
        Collection<Object> contents = values.values();
        assertEquals(2, values.entrySet().size());
        assertEquals(1, values.remove("one"));
        assertEquals(Set.of("two"), keys);
        values.clear();
        assertTrue(values.isEmpty());
        assertTrue(contents.isEmpty());
        ScriptEngineManager manager = new ScriptEngineManager();
        manager.setBindings(values);
        manager.put("shared", 7);
        assertEquals(7, values.get("shared"));
    }

    @Test void temporaryEvaluationDoesNotReplaceTheInstalledContext() throws Exception {
        var engine = new Lookup();
        var installed = new SimpleScriptContext();
        installed.setAttribute("color", "blue", ENGINE_SCOPE);
        engine.setContext(installed);
        assertEquals("red", engine.eval("color", new SimpleBindings(Map.of("color", "red"))));
        assertSame(installed, engine.active());
        assertEquals("blue", engine.eval("color"));
    }
}
