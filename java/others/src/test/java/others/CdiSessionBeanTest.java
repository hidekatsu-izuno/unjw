// SPDX-License-Identifier: Apache-2.0
package others;

import java.util.*;
import jakarta.enterprise.event.Observes;
import jakarta.enterprise.inject.spi.*;
import org.jboss.weld.ejb.spi.*;
import org.jboss.weld.ejb.api.SessionObjectReference;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

public class CdiSessionBeanTest {
    public interface Calculator { int twice(int number); }

    @jakarta.ejb.Stateless(name = "Double")
    public static class Doubling implements Calculator {
        public int twice(int number) { return number * 2; }
    }

    static class Descriptor implements EjbDescriptor<Doubling> {
        public Class<Doubling> getBeanClass() { return Doubling.class; }
        public Collection<BusinessInterfaceDescriptor<?>> getLocalBusinessInterfaces() {
            BusinessInterfaceDescriptor<Calculator> business = () -> Calculator.class;
            return List.of(business);
        }
        public Collection<BusinessInterfaceDescriptor<?>> getRemoteBusinessInterfaces() { return List.of(); }
        public String getEjbName() { return Doubling.class.getAnnotation(jakarta.ejb.Stateless.class).name(); }
        public Collection<java.lang.reflect.Method> getRemoveMethods() { return List.of(); }
        public boolean isStateless() { return true; }
        public boolean isSingleton() { return false; }
        public boolean isStateful() { return false; }
        public boolean isMessageDriven() { return false; }
        public boolean isPassivationCapable() { return false; }
    }

    static class LocalServices implements EjbServices {
        public SessionObjectReference resolveEjb(EjbDescriptor<?> descriptor) {
            assertEquals(Doubling.class, descriptor.getBeanClass());
            return new SessionObjectReference() {
                public <S> S getBusinessObject(Class<S> type) { return type.cast(new Doubling()); }
                public void remove() { throw new UnsupportedOperationException(); }
                public boolean isRemoved() { return false; }
            };
        }
        public void registerInterceptors(EjbDescriptor<?> bean, InterceptorBindings bindings) {}
        public void cleanup() {}
    }

    static class Probe implements Extension {
        String name;
        SessionBeanType type;
        void discover(@Observes ProcessSessionBean<?> event) {
            name = event.getEjbName();
            type = event.getSessionBeanType();
        }
    }

    @Test void weldReportsTheSessionBeanAndResolvesItsLocalInterface() {
        var probe = new Probe();
        try (var deployment = new CdiDeployment(probe, new LocalServices(), List.of(new Descriptor()), Doubling.class)) {
            assertEquals("Double", probe.name);
            assertEquals(SessionBeanType.STATELESS, probe.type);
            var beans = deployment.manager.createInstance();
            assertTrue(beans.select(Doubling.class).isUnsatisfied());
            assertEquals(14, beans.select(Calculator.class).get().twice(7));
        }
    }
}
