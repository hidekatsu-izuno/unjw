// SPDX-License-Identifier: Apache-2.0
package others;

import jakarta.enterprise.inject.Instance;
import jakarta.enterprise.inject.se.*;
import jakarta.enterprise.inject.spi.*;
import jakarta.enterprise.util.TypeLiteral;
import java.lang.annotation.Annotation;
import java.util.*;
import others.se.Service;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class CdiBootstrapViewTest {
    static class Bootstrap extends SeContainerInitializer {
        final SeContainerInitializer target;
        Bootstrap() { super(); target = SeContainerInitializer.newInstance(); }
        public Bootstrap addBeanClasses(Class<?>... types) { target.addBeanClasses(types); return this; }
        public Bootstrap addPackages(Class<?>... types) { target.addPackages(types); return this; }
        public Bootstrap addPackages(boolean recurse, Class<?>... types) {
            target.addPackages(recurse, types);
            return this;
        }
        public Bootstrap addPackages(Package... packages) { target.addPackages(packages); return this; }
        public Bootstrap addPackages(boolean recurse, Package... packages) {
            target.addPackages(recurse, packages);
            return this;
        }
        public Bootstrap addExtensions(Extension... extensions) { target.addExtensions(extensions); return this; }
        @SafeVarargs public final Bootstrap addExtensions(Class<? extends Extension>... types) {
            target.addExtensions(types);
            return this;
        }
        public Bootstrap enableInterceptors(Class<?>... types) { target.enableInterceptors(types); return this; }
        public Bootstrap enableDecorators(Class<?>... types) { target.enableDecorators(types); return this; }
        public Bootstrap selectAlternatives(Class<?>... types) { target.selectAlternatives(types); return this; }
        @SafeVarargs public final Bootstrap selectAlternativeStereotypes(Class<? extends Annotation>... types) {
            target.selectAlternativeStereotypes(types);
            return this;
        }
        public Bootstrap addProperty(String name, Object value) { target.addProperty(name, value); return this; }
        public Bootstrap setProperties(Map<String, Object> properties) { target.setProperties(properties); return this; }
        public Bootstrap disableDiscovery() { target.disableDiscovery(); return this; }
        public Bootstrap setClassLoader(ClassLoader loader) { target.setClassLoader(loader); return this; }
        public SeContainer initialize() { return target.initialize(); }
    }

    static class Services extends CDI<Service> {
        final SeContainer container;
        final Instance<Service> selected;
        Services(SeContainer container) {
            super();
            this.container = container;
            selected = container.select(Service.class);
        }
        public BeanManager getBeanManager() { return container.getBeanManager(); }
        public Service get() { return selected.get(); }
        public Iterator<Service> iterator() { return selected.iterator(); }
        public Instance<Service> select(Annotation... qualifiers) { return selected.select(qualifiers); }
        public <U extends Service> Instance<U> select(Class<U> type, Annotation... qualifiers) {
            return selected.select(type, qualifiers);
        }
        public <U extends Service> Instance<U> select(TypeLiteral<U> type, Annotation... qualifiers) {
            return selected.select(type, qualifiers);
        }
        public boolean isUnsatisfied() { return selected.isUnsatisfied(); }
        public boolean isAmbiguous() { return selected.isAmbiguous(); }
        public void destroy(Service service) { selected.destroy(service); }
        public Handle<Service> getHandle() { return selected.getHandle(); }
        public Iterable<? extends Handle<Service>> handles() { return selected.handles(); }
    }

    @Test void explicitDiscoveryLimitsLookupToTheConfiguredService() {
        var bootstrap = new Bootstrap().disableDiscovery().addBeanClasses(Service.Standard.class)
                .addProperty("org.jboss.weld.bootstrap.concurrentDeployment", false);
        try (var container = bootstrap.initialize()) {
            var services = new Services(container);
            assertTrue(services.isResolvable());
            assertTrue(services.select(Service.Preferred.class).isUnsatisfied());
            var beans = services.getBeanContainer();
            var resolved = beans.resolve(beans.getBeans(Service.class));
            assertSame(Service.Standard.class, resolved.getBeanClass());
            try (var handle = services.getHandle()) {
                assertEquals(resolved, handle.getBean());
                assertEquals("standard", handle.get().read());
            }
        }
    }
}
