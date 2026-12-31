// SPDX-License-Identifier: Apache-2.0
package others;

import java.util.*;
import java.util.concurrent.*;
import jakarta.enterprise.context.*;
import jakarta.enterprise.event.*;
import jakarta.enterprise.inject.spi.*;
import jakarta.enterprise.invoke.Invoker;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

public class CdiNotificationTest {
    public record Message(List<String> log) {
        Message() { this(new CopyOnWriteArrayList<>()); }
    }
    @Dependent public static class Observer {
        public void sync(@Observes Message message) { message.log().add("sync"); }
        public void async(@ObservesAsync Message message) { message.log().add("async"); }
    }

    @Test void asynchronousDeliveryUsesTheSelectedExecutorAndExcludesSynchronousObservers() throws Exception {
        var tasks = new ArrayDeque<Runnable>();
        Executor executor = tasks::add;
        var options = NotificationOptions.builder().setExecutor(executor).build();
        assertSame(executor, options.getExecutor());
        var extra = NotificationOptions.of("trace", "item");
        assertEquals("item", extra.get("trace"));
        assertNull(extra.getExecutor());
        try (var deployment = new CdiDeployment(new Extension() {}, Observer.class)) {
            var message = new Message();
            var events = deployment.manager.getEvent().select(Message.class);
            var metadata = Observer.class.getMethod("async", Message.class).getParameters()[0]
                    .getAnnotation(ObservesAsync.class);
            var async = deployment.manager.resolveObserverMethods(message).stream()
                    .filter(ObserverMethod::isAsync).findFirst().orElseThrow();
            assertEquals(metadata.notifyObserver(), async.getReception());
            events.fire(message);
            var result = events.fireAsync(message, options).toCompletableFuture();
            assertFalse(result.isDone());
            assertEquals(List.of("sync"), message.log());
            assertFalse(tasks.isEmpty());
            while (!tasks.isEmpty()) tasks.remove().run();
            assertSame(message, result.get(3, TimeUnit.SECONDS));
            assertEquals(List.of("sync", "async"), message.log());
        }
    }

    @Dependent public static class ContextObserver {
        public void start(@Observes @Initialized(RequestScoped.class) Message message) { message.log().add("start"); }
        public void before(@Observes @BeforeDestroyed(RequestScoped.class) Message message) { message.log().add("before"); }
        public void end(@Observes @Destroyed(RequestScoped.class) Message message) { message.log().add("end"); }
    }

    @Test void lifecycleQualifiersRouteOnlyTheRequestedScope() {
        try (var deployment = new CdiDeployment(new Extension() {}, ContextObserver.class)) {
            var message = new Message();
            var events = deployment.manager.getEvent().select(Message.class);
            Initialized initialized = Initialized.Literal.REQUEST;
            BeforeDestroyed before = BeforeDestroyed.Literal.of(initialized.value());
            Destroyed destroyed = Destroyed.Literal.of(before.value());
            assertEquals(RequestScoped.class, destroyed.value());
            assertEquals(RequestScoped.class, Destroyed.Literal.REQUEST.value());
            events.select(Initialized.Literal.SESSION).fire(message);
            events.select(initialized).fire(message);
            events.select(before).fire(message);
            events.select(destroyed).fire(message);
            events.select(Destroyed.Literal.APPLICATION).fire(message);
            assertEquals(List.of("start", "before", "end"), message.log());
        }
    }

    @Dependent public static class Formatter {
        public String format(Prefix prefix, String input) { return prefix.value() + input; }
    }
    @Dependent public static class Prefix {
        String value() { return "resolved:"; }
    }
    public static class Lookup implements Extension {
        Invoker<Formatter, ?> invoker;
        public void collect(@Observes ProcessManagedBean<Formatter> bean) {
            var method = bean.getAnnotatedBeanClass().getMethods().stream()
                    .filter(m -> m.getJavaMember().getName().equals("format")).findFirst().orElseThrow();
            invoker = bean.createInvoker(method).withInstanceLookup().withArgumentLookup(0).build();
        }
    }

    @Test void invokerResolvesReceiverAndOneParameterWhileLeavingTheOtherToTheCaller() throws Exception {
        var extension = new Lookup();
        try (var deployment = new CdiDeployment(extension, Formatter.class, Prefix.class)) {
            assertEquals("resolved:one", extension.invoker.invoke(null, new Object[]{null, "one"}));
            assertEquals("resolved:two", extension.invoker.invoke(null, new Object[]{null, "two"}));
        }
    }
}
