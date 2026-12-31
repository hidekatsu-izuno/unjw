// SPDX-License-Identifier: Apache-2.0
package others;

import jakarta.enterprise.event.*;
import jakarta.enterprise.inject.Any;
import jakarta.enterprise.inject.Default;
import jakarta.enterprise.inject.spi.*;
import jakarta.enterprise.inject.spi.configurator.ObserverMethodConfigurator;
import jakarta.inject.Named;
import jakarta.enterprise.inject.literal.NamedLiteral;
import java.util.*;
import org.jboss.weld.bootstrap.events.configurator.ObserverMethodConfiguratorImpl;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

public class CdiObserverTest implements Extension {
    private static EventContext<String> event(String value) {
        return new EventContext<>() {
            public String getEvent() { return value; }
            public EventMetadata getMetadata() { throw new AssertionError("metadata not requested"); }
        };
    }

    public void receive(@Observes(during = TransactionPhase.AFTER_SUCCESS) @Named("source") String text) {}

    @Test void methodMetadataAndCallbackSurviveCopy() throws Exception {
        var events = new ArrayList<String>();
        var source = new ObserverMethodConfiguratorImpl<String>(this);
        ObserverMethodConfigurator<String> config = source;
        var method = getClass().getMethod("receive", String.class);
        var annotation = method.getParameters()[0].getAnnotation(Observes.class);
        config.read(method)
                .priority(123).notifyWith(context -> events.add(context.getEvent()));
        ObserverMethod<String> observer = source.complete();
        assertEquals(String.class, observer.getObservedType());
        assertEquals(TransactionPhase.AFTER_SUCCESS, observer.getTransactionPhase());
        assertEquals(annotation.during(), observer.getTransactionPhase());
        assertEquals(annotation.notifyObserver(), observer.getReception());
        assertEquals(Set.of(NamedLiteral.of("source")), observer.getObservedQualifiers());
        var target = new ObserverMethodConfiguratorImpl<String>(this);
        ObserverMethodConfigurator<String> copy = target;
        copy.read(observer).priority(99).notifyWith(context -> events.add("copy:" + context.getEvent()));
        var second = target.complete();
        assertEquals(123, observer.getPriority());
        assertEquals(99, second.getPriority());
        assertEquals(observer.getObservedQualifiers(), second.getObservedQualifiers());
        observer.notify(event("first"));
        second.notify(event("second"));
        assertEquals(List.of("first", "copy:second"), events);
    }

    @Test void replacingQualifiersDropsEarlierSelections() {
        var target = new ObserverMethodConfiguratorImpl<String>(this);
        ObserverMethodConfigurator<String> config = target;
        config.beanClass(getClass()).observedType(String.class)
                .reception(Reception.ALWAYS).transactionPhase(TransactionPhase.IN_PROGRESS)
                .async(true).qualifiers(NamedLiteral.of("old"))
                .qualifiers(Set.of(Any.Literal.INSTANCE))
                .addQualifier(NamedLiteral.of("new"))
                .addQualifiers(Set.of(Default.Literal.INSTANCE))
                .addQualifiers(Any.Literal.INSTANCE)
                .notifyWith(context -> fail("observer must not run during construction"));
        var observer = target.complete();
        assertTrue(observer.isAsync());
        assertEquals(getClass(), observer.getBeanClass());
        assertEquals(Reception.ALWAYS, observer.getReception());
        assertEquals(TransactionPhase.IN_PROGRESS, observer.getTransactionPhase());
        assertEquals(Set.of(NamedLiteral.of("new"), Any.Literal.INSTANCE, Default.Literal.INSTANCE),
                observer.getObservedQualifiers());
    }
}
