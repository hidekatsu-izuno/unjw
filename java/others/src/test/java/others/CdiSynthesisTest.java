// SPDX-License-Identifier: Apache-2.0
package others;

import java.lang.annotation.*;
import java.time.DayOfWeek;
import java.util.*;
import jakarta.enterprise.context.Dependent;
import jakarta.enterprise.event.TransactionPhase;
import jakarta.enterprise.inject.*;
import jakarta.enterprise.inject.build.compatible.spi.*;
import jakarta.enterprise.inject.spi.EventContext;
import jakarta.enterprise.lang.model.AnnotationInfo;
import jakarta.inject.Qualifier;
import org.jboss.weld.lite.extension.translator.LiteExtensionTranslator;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

public class CdiSynthesisTest {
    @Qualifier @Retention(RetentionPolicy.RUNTIME)
    public @interface Label { String value(); }

    @Label("east")
    static class East {}

    @Dependent
    public static class Log {
        final List<String> entries = new ArrayList<>();
    }

    public record Message(String text, Log log) {}

    public static class Creator implements SyntheticBeanCreator<Message> {
        public Message create(Instance<Object> instances, Parameters params) {
            Log log = instances.select(Log.class).get();
            assertEquals("fallback", params.get("missing", String.class, "fallback"));
            assertEquals(Log.class, params.get("type", Class.class));
            assertArrayEquals(new Class<?>[]{Log.class}, params.get("types", Class[].class));
            assertEquals("east", params.get("label", Label.class).value());
            assertEquals("east", assertInstanceOf(Label.class, params.get("tags", Annotation[].class)[0]).value());
            log.entries.add("created");
            return new Message(params.get("text", String.class), log);
        }
    }

    public static class Disposer implements SyntheticBeanDisposer<Message> {
        public void dispose(Message value, Instance<Object> instances, Parameters params) {
            value.log.entries.add("disposed:" + params.get("text", String.class));
        }
    }

    public static class Recorder implements SyntheticObserver<Message> {
        public void observe(EventContext<Message> context, Parameters params) {
            Message message = context.getEvent();
            assertEquals(true, params.get("enabled", Boolean.class));
            assertArrayEquals(new boolean[]{true, false}, params.get("flags", boolean[].class));
            assertArrayEquals(new int[]{1, 2}, params.get("counts", int[].class));
            assertArrayEquals(new long[]{5L, 6L}, params.get("times", long[].class));
            assertArrayEquals(new double[]{1.5, 2.5}, params.get("rates", double[].class));
            assertEquals(DayOfWeek.MONDAY, params.get("day", DayOfWeek.class));
            assertArrayEquals(new DayOfWeek[]{DayOfWeek.TUESDAY}, params.get("days", DayOfWeek[].class));
            assertEquals(Message.class, params.get("event", Class.class));
            assertArrayEquals(new Class<?>[]{Message.class}, params.get("events", Class[].class));
            assertEquals(Log.class, params.get("type", Class.class));
            assertArrayEquals(new Class<?>[]{Log.class}, params.get("types", Class[].class));
            assertEquals("east", params.get("label", Label.class).value());
            assertEquals("east", params.get("live", Label.class).value());
            assertEquals(1, params.get("tags", Annotation[].class).length);
            assertEquals(1, params.get("liveTags", Annotation[].class).length);
            message.log.entries.add(message.text + ":" + params.get("count", Integer.class)
                    + ":" + params.get("time", Long.class) + ":" + params.get("rate", Double.class));
        }
    }

    // Wrap the callbacks so the log records both Weld dispatch and application handling.
    public static class TracedCreator implements SyntheticBeanCreator<Message> {
        private final SyntheticBeanCreator<Message> delegate = new Creator();
        public Message create(Instance<Object> instances, Parameters params) {
            var message = delegate.create(instances, params);
            message.log.entries.add("published");
            return message;
        }
    }

    public static class TracedObserver implements SyntheticObserver<Message> {
        private final SyntheticObserver<Message> delegate = new Recorder();
        public void observe(EventContext<Message> context, Parameters params) throws Exception {
            context.getEvent().log.entries.add("observing");
            delegate.observe(context, params);
        }
    }

    public static class TracedDisposer implements SyntheticBeanDisposer<Message> {
        private final SyntheticBeanDisposer<Message> delegate = new Disposer();
        public void dispose(Message value, Instance<Object> instances, Parameters params) {
            delegate.dispose(value, instances, params);
            value.log.entries.add("released");
        }
    }

    public static class Register implements BuildCompatibleExtension {
        @Synthesis
        public void register(SyntheticComponents components, Types types) {
            var log = types.of(Log.class).asClass().declaration();
            var message = types.of(Message.class);
            var label = types.of(East.class).asClass().declaration().annotation(Label.class);
            Label live = East.class.getAnnotation(Label.class);
            var classes = new jakarta.enterprise.lang.model.declarations.ClassInfo[]{log};
            components.addBean(Message.class)
                    .type(message).scope(Dependent.class).qualifier(label)
                    .alternative(false).name("notification")
                    .withParam("text", "hello").withParam("type", log).withParam("types", classes)
                    .withParam("label", live).withParam("tags", new AnnotationInfo[]{label})
                    .createWith(TracedCreator.class).disposeWith(TracedDisposer.class);
            components.<Message>addObserver(message)
                    .declaringClass(log).qualifier(live).priority(42).async(false)
                    .transactionPhase(TransactionPhase.IN_PROGRESS)
                    .withParam("enabled", true).withParam("flags", new boolean[]{true, false})
                    .withParam("count", 2).withParam("counts", new int[]{1, 2})
                    .withParam("time", 7L).withParam("times", new long[]{5L, 6L})
                    .withParam("rate", 0.25).withParam("rates", new double[]{1.5, 2.5})
                    .withParam("day", DayOfWeek.MONDAY).withParam("days", new DayOfWeek[]{DayOfWeek.TUESDAY})
                    .withParam("event", Message.class).withParam("events", new Class<?>[]{Message.class})
                    .withParam("type", log).withParam("types", classes)
                    .withParam("label", label).withParam("live", live)
                    .withParam("tags", new AnnotationInfo[]{label}).withParam("liveTags", new Label[]{live})
                    .observeWith(TracedObserver.class);
        }
    }

    @Test void qualifiedEventReachesObserverBeforeDisposal() {
        var extension = new LiteExtensionTranslator(Set.of(Register.class), getClass().getClassLoader());
        try (var deployment = new CdiDeployment(extension, Log.class)) {
            var manager = deployment.manager;
            assertEquals(1, manager.getBeans("notification").size());
            var label = East.class.getAnnotation(Label.class);
            var messages = manager.createInstance().select(Message.class);
            assertTrue(messages.isUnsatisfied());
            var east = messages.select(label);
            Message value = east.get();
            assertEquals("hello", value.text);
            manager.getEvent().fire(value);
            assertEquals(List.of("created", "published"), value.log.entries);
            manager.getEvent().select(Message.class, label).fire(value);
            assertEquals(List.of("created", "published", "observing", "hello:2:7:0.25"), value.log.entries);
            east.destroy(value);
            assertEquals(List.of("created", "published", "observing", "hello:2:7:0.25", "disposed:hello", "released"), value.log.entries);
        }
    }
}
