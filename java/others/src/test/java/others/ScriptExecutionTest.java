// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.StringWriter;
import java.util.*;
import javax.script.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

public class ScriptExecutionTest {
    private final ScriptEngineFactory factory = new ScriptEngineManager().getEngineFactories().stream()
            .filter(f -> f.getNames().contains("nashorn")).findFirst().orElseThrow();

    @Test void registeredExtensionsAndMimeTypesShareOnlyManagerGlobals() throws Exception {
        var registry = new ScriptEngineManager(ClassLoader.getPlatformClassLoader());
        registry.put("scopeValue", 27);
        String type = factory.getMimeTypes().getFirst();
        String extension = factory.getExtensions().getFirst();
        assertNull(registry.getEngineByExtension(extension));
        assertNull(registry.getEngineByMimeType(type));
        registry.registerEngineExtension(extension, factory);
        registry.registerEngineMimeType(type, factory);
        var first = registry.getEngineByExtension(extension);
        var second = registry.getEngineByMimeType(type);
        assertNotSame(first, second);
        first.eval("var localValue = scopeValue + 1");
        assertEquals(28, ((Number) first.get("localValue")).intValue());
        assertEquals("undefined", second.eval("typeof localValue"));
        assertEquals(27, second.eval("scopeValue"));
        assertEquals(factory.getEngineVersion(), factory.getParameter(ScriptEngine.ENGINE_VERSION));
        assertEquals(factory.getLanguageName(), factory.getParameter(ScriptEngine.LANGUAGE));
        assertEquals(factory.getLanguageVersion(), factory.getParameter(ScriptEngine.LANGUAGE_VERSION));
    }

    @Test void providerGeneratedProgramCallsAMethodAndWritesToTheSelectedWriter() throws Exception {
        var engine = factory.getScriptEngine();
        var output = new StringWriter();
        engine.getContext().setWriter(output);
        String call = factory.getMethodCallSyntax("value", "substring", "1", "4");
        String program = factory.getProgram("var value = 'apricot'", "var result = " + call,
                factory.getOutputStatement("complete"));
        engine.eval(program);
        assertEquals("pri", engine.get("result"));
        assertEquals("complete", output.toString().strip());
    }

    public interface Greeting { String greet(String name); }

    @Test void globalAndObjectAdaptersDispatchToDifferentFunctions() throws Exception {
        ScriptEngine engine = factory.getScriptEngine();
        Invocable calls = (Invocable) engine;
        assertNull(calls.getInterface(Greeting.class));
        Object receiver = engine.eval("""
                function greet(name) { return 'global ' + name; }
                ({prefix: 'object ', greet: function(name) { return this.prefix + name; }})
                """);
        assertEquals("global A", calls.getInterface(Greeting.class).greet("A"));
        assertEquals("object B", calls.getInterface(receiver, Greeting.class).greet("B"));
        assertThrows(NoSuchMethodException.class, () -> calls.invokeMethod(receiver, "absent"));
    }

    private static final class RecordingScript extends CompiledScript {
        private final CompiledScript delegate;
        private final List<ScriptContext> contexts = new ArrayList<>();
        RecordingScript(CompiledScript delegate) { super(); this.delegate = delegate; }
        public ScriptEngine getEngine() { return delegate.getEngine(); }
        public Object eval(ScriptContext context) throws ScriptException {
            contexts.add(context);
            return delegate.eval(context);
        }
    }

    @Test void compiledScriptUsesFreshBindingsWithoutReplacingEngineContext() throws Exception {
        var engine = factory.getScriptEngine();
        engine.put("value", 3);
        var script = new RecordingScript(((Compilable) engine).compile("value * 2"));
        var supplied = engine.createBindings();
        supplied.put("value", 8);
        assertEquals(16, ((Number) script.eval(supplied)).intValue());
        assertEquals(6, ((Number) script.eval()).intValue());
        assertSame(supplied, script.contexts.getFirst().getBindings(ScriptContext.ENGINE_SCOPE));
        assertSame(engine.getContext(), script.contexts.getLast());
        assertSame(engine.getContext().getWriter(), script.contexts.getFirst().getWriter());
        assertEquals(3, engine.get("value"));
    }

    @Test void customContextRedirectsInputAndOutputWithoutChangingTheEngine() throws Exception {
        class Session extends SimpleScriptContext {
            Session(StringWriter out, StringWriter errors) {
                reader = new java.io.StringReader("next");
                writer = out;
                errorWriter = errors;
                engineScope = new SimpleBindings();
                globalScope = new SimpleBindings();
                engineScope.put("tag", "local");
                globalScope.put("tag", "global");
                globalScope.put("number", 9);
            }
        }
        var engine = factory.getScriptEngine();
        var out = new StringWriter();
        var errors = new StringWriter();
        var session = new Session(out, errors);
        engine.put("tag", "engine");
        engine.eval("print(tag + number); context.getErrorWriter().write('warning')", session);
        assertEquals("local9", out.toString().strip());
        assertEquals("warning", errors.toString());
        assertEquals('n', session.getReader().read());
        assertEquals("engine", engine.get("tag"));
        assertNull(engine.get("number"));
    }
}
