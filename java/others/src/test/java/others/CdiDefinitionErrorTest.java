// SPDX-License-Identifier: Apache-2.0
package others;

import jakarta.enterprise.context.Dependent;
import jakarta.enterprise.event.Observes;
import jakarta.enterprise.inject.Produces;
import jakarta.enterprise.inject.spi.*;
import jakarta.inject.Inject;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.params.ParameterizedTest;
import org.junit.jupiter.params.provider.EnumSource;
import static org.junit.jupiter.api.Assertions.*;

public class CdiDefinitionErrorTest {
    @Dependent public static class Source {
        @Produces Integer number() { return 17; }
        void consume(@Observes String message) {}
    }
    @Dependent public static class Client {
        @Inject Integer number;
    }

    enum Phase { ATTRIBUTES, INJECTION_TARGET, INJECTION_POINT, BEAN, PRODUCER, OBSERVER, DISCOVERY }

    public static class Reject implements Extension {
        final Phase phase;
        final IllegalStateException problem;
        Reject(Phase phase) {
            this.phase = phase;
            problem = new IllegalStateException("rejected during " + phase);
        }
        void attributes(@Observes ProcessBeanAttributes<Client> event) {
            if (phase == Phase.ATTRIBUTES) event.addDefinitionError(problem);
        }
        void target(@Observes ProcessInjectionTarget<Client> event) {
            if (phase == Phase.INJECTION_TARGET) event.addDefinitionError(problem);
        }
        void point(@Observes ProcessInjectionPoint<Client, Integer> event) {
            if (phase == Phase.INJECTION_POINT) event.addDefinitionError(problem);
        }
        void bean(@Observes ProcessBean<Client> event) {
            if (phase == Phase.BEAN) event.addDefinitionError(problem);
        }
        void producer(@Observes ProcessProducer<Source, Integer> event) {
            if (phase == Phase.PRODUCER) event.addDefinitionError(problem);
        }
        void observer(@Observes ProcessObserverMethod<String, Source> event) {
            if (phase == Phase.OBSERVER) event.addDefinitionError(problem);
        }
        void discovery(@Observes AfterBeanDiscovery event) {
            if (phase == Phase.DISCOVERY) event.addDefinitionError(problem);
        }
    }

    @ParameterizedTest @EnumSource(Phase.class)
    void reportedDefinitionErrorPreventsDeploymentAndPreservesItsCause(Phase phase) {
        var extension = new Reject(phase);
        var failure = assertThrows(DefinitionException.class, () -> {
            try (var deployment = new CdiDeployment(extension, Source.class, Client.class)) {
                fail("accepted " + phase);
            }
        });
        Throwable cause = failure;
        while (cause.getCause() != null && cause != extension.problem) cause = cause.getCause();
        assertTrue(java.util.Arrays.asList(cause.getSuppressed()).contains(extension.problem), cause::toString);
    }

    @Test void theSameComponentsAreUsableWithoutTheRejection() {
        try (var deployment = new CdiDeployment(new Extension() {}, Source.class, Client.class)) {
            assertEquals(17, deployment.manager.createInstance().select(Client.class).get().number);
        }
    }
}
