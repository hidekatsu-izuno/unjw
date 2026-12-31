// SPDX-License-Identifier: Apache-2.0
package others;

import java.lang.annotation.*;
import java.util.*;
import jakarta.enterprise.context.Dependent;
import jakarta.enterprise.inject.*;
import jakarta.enterprise.inject.build.compatible.spi.*;
import jakarta.enterprise.inject.spi.EventContext;
import jakarta.enterprise.invoke.Invoker;
import jakarta.inject.Qualifier;
import org.jboss.weld.lite.extension.translator.LiteExtensionTranslator;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

public class CdiInvokerTest {
    @Retention(RetentionPolicy.RUNTIME) @Qualifier
    public @interface Selected {}
    @Retention(RetentionPolicy.RUNTIME) @Stereotype
    public @interface Generated {}
    @Retention(RetentionPolicy.RUNTIME) @Stereotype
    public @interface Routed {}

    @Dependent @Selected public static class Formatter {
        public String label(String value) { return "[" + value + "]"; }
    }
    public record Entry(List<String> values) {}

    private static String call(Parameters params, String input) {
        var single = params.get("method", Invoker.class);
        var many = params.get("methods", Invoker[].class);
        assertEquals(1, many.length);
        try {
            return (String) single.invoke(null, new Object[]{many[0].invoke(null, new Object[]{input})});
        } catch (Exception failure) { throw new AssertionError(failure); }
    }

    public static class Create implements SyntheticBeanCreator<Entry> {
        public Entry create(Instance<Object> lookup, Parameters params) {
            var tag = params.get("tag", Selected.class);
            assertEquals(tag, params.get("tags", Annotation[].class)[0]);
            return new Entry(new ArrayList<>(List.of(call(params, "init"))));
        }
    }
    public static class Receive implements SyntheticObserver<Entry> {
        public void observe(EventContext<Entry> event, Parameters params) {
            event.getEvent().values.add(call(params, "notice"));
        }
    }
    public static class Build implements BuildCompatibleExtension {
        private InvokerInfo invoke;
        @Registration(types = Formatter.class)
        public void find(BeanInfo bean, InvokerFactory invokers) {
            var method = bean.declaringClass().methods().stream().filter(m -> m.name().equals("label"))
                    .findFirst().orElseThrow();
            invoke = InvocationEvidence.observed(InvokerInfo.class,
                    invokers.createInvoker(bean, method).withInstanceLookup().build());
        }

        @Synthesis
        public void add(SyntheticComponents components, Types types) {
            var info = types.of(Formatter.class).asClass().declaration().annotation(Selected.class);
            var literal = Formatter.class.getAnnotation(Selected.class);
            assertNotNull(invoke);
            components.addBean(Entry.class).type(Entry.class).scope(Dependent.class)
                    .qualifier(literal).alternative(true).priority(25)
                    .stereotype(Generated.class).stereotype(types.of(Routed.class).asClass().declaration())
                    .withParam("tag", info).withParam("tags", new Selected[]{literal})
                    .withParam("method", invoke).withParam("methods", new InvokerInfo[]{invoke})
                    .createWith(Create.class);
            components.<Entry>addObserver(Entry.class).qualifier(info)
                    .withParam("method", invoke).withParam("methods", new InvokerInfo[]{invoke})
                    .observeWith(Receive.class);
        }
    }

    @Test void syntheticCreatorAndQualifiedObserverUseRegisteredInvokers() {
        var extension = new LiteExtensionTranslator(Set.of(Build.class), getClass().getClassLoader());
        try (var deployment = new CdiDeployment(extension, Formatter.class)) {
            var manager = deployment.manager;
            var selected = Formatter.class.getAnnotation(Selected.class);
            var bean = manager.resolve(manager.getBeans(Entry.class, selected));
            assertTrue(bean.isAlternative());
            assertEquals(Set.of(Generated.class, Routed.class), bean.getStereotypes());
            var entry = manager.createInstance().select(Entry.class, selected).get();
            assertEquals(List.of("[[init]]"), entry.values());
            manager.getEvent().fire(entry);
            assertEquals(1, entry.values().size());
            manager.getEvent().select(Entry.class, selected).fire(entry);
            assertEquals(List.of("[[init]]", "[[notice]]"), entry.values());
        }
    }
}
