// SPDX-License-Identifier: Apache-2.0
package others;

import jakarta.enterprise.context.Dependent;
import jakarta.enterprise.event.Observes;
import jakarta.enterprise.inject.build.compatible.spi.*;
import java.util.*;
import org.jboss.weld.lite.extension.translator.LiteExtensionTranslator;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

public class CdiDiagnosticTest {
    public record Notice(List<String> deliveries) {}

    @Dependent
    public static class Listener {
        void receive(@Observes Notice event) { event.deliveries.add("received"); }
    }

    public static class Diagnostics implements BuildCompatibleExtension {
        @Registration(types = Listener.class)
        public void bean(BeanInfo info, Messages messages) {
            messages.info("registering listener", info);
            messages.warn("listener is dependent", info);
            messages.info("registering class", info.declaringClass());
            messages.warn("class is dependent", info.declaringClass());
        }

        @Registration(types = Notice.class)
        public void observer(ObserverInfo info, Messages messages) {
            messages.info("registering observer", info);
            messages.warn("synchronous observer", info);
        }
    }

    public static class RejectBean implements BuildCompatibleExtension {
        @Registration(types = Listener.class)
        public void reject(BeanInfo info, Messages messages) {
            messages.error("invalid listener bean", info);
        }
    }

    public static class RejectClass implements BuildCompatibleExtension {
        @Registration(types = Listener.class)
        public void reject(BeanInfo info, Messages messages) {
            messages.error("invalid listener class", info.declaringClass());
        }
    }

    public static class RejectObserver implements BuildCompatibleExtension {
        @Registration(types = Notice.class)
        public void reject(ObserverInfo info, Messages messages) {
            messages.error("invalid observer", info);
        }
    }

    private CdiDeployment deploy(Class<? extends BuildCompatibleExtension> extension) {
        return new CdiDeployment(new LiteExtensionTranslator(Set.of(extension), getClass().getClassLoader()),
                Listener.class);
    }

    @Test void warningsAllowDeliveryToRegisteredObserver() throws Exception {
        var registration = InvocationEvidence.observed(Registration.class,
                Diagnostics.class.getMethod("observer", ObserverInfo.class, Messages.class)
                        .getAnnotation(Registration.class));
        try (var deployment = deploy(Diagnostics.class)) {
            var event = new Notice(new ArrayList<>());
            var events = deployment.manager.getEvent();
            events.fire("ignored");
            events.fire(registration.types()[0].cast(event));
            assertEquals(List.of("received"), event.deliveries);
        }
    }

    @Test void errorsOnEachTargetPreventDeployment() {
        rejected(RejectBean.class, "invalid listener bean");
        rejected(RejectClass.class, "invalid listener class");
        rejected(RejectObserver.class, "invalid observer");
    }

    private void rejected(Class<? extends BuildCompatibleExtension> extension, String message) {
        var failure = assertThrows(RuntimeException.class, () -> {
            try (var deployment = deploy(extension)) {
                fail("Deployment accepted " + extension);
            }
        });
        assertTrue(failure.getMessage().contains(message), failure::toString);
    }
}
