// SPDX-License-Identifier: Apache-2.0
package others;

import java.lang.annotation.*;
import java.util.*;
import jakarta.enterprise.context.NormalScope;
import jakarta.enterprise.context.spi.*;
import jakarta.enterprise.inject.build.compatible.spi.*;
import jakarta.enterprise.inject.spi.Extension;
import jakarta.inject.Scope;
import org.jboss.weld.lite.extension.translator.LiteExtensionTranslator;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

public class CdiContextRegistrationTest {
    @Scope @Retention(RetentionPolicy.RUNTIME)
    public @interface Batch {}
    @NormalScope @Retention(RetentionPolicy.RUNTIME)
    public @interface Page {}

    public abstract static class Cache implements AlterableContext {
        private final Map<Contextual<?>, Object> instances = new HashMap<>();
        private final Map<Contextual<?>, Runnable> cleanup = new HashMap<>();
        public boolean isActive() { return true; }
        @SuppressWarnings("unchecked")
        public <T> T get(Contextual<T> bean) { return (T) instances.get(bean); }
        public <T> T get(Contextual<T> bean, CreationalContext<T> creation) {
            var present = get(bean);
            if (present != null || creation == null) return present;
            var value = bean.create(creation);
            instances.put(bean, value);
            cleanup.put(bean, () -> bean.destroy(value, creation));
            return value;
        }
        public void destroy(Contextual<?> bean) {
            instances.remove(bean);
            var action = cleanup.remove(bean);
            if (action != null) action.run();
        }
    }
    public static class Batches extends Cache {
        public Class<? extends Annotation> getScope() { return Batch.class; }
    }
    public static class Pages extends Cache {
        public Class<? extends Annotation> getScope() { return Page.class; }
    }

    public static class Portable implements Extension {}

    @SkipIfPortableExtensionPresent(Portable.class)
    public static class AlternativeScopes implements BuildCompatibleExtension {
        @Discovery
        public void unexpected(ScannedClasses classes) { throw new AssertionError("portable alternative present"); }
    }

    public static class Scopes implements BuildCompatibleExtension {
        @Discovery
        public void add(MetaAnnotations annotations) {
            annotations.addContext(Batch.class, Batches.class);
            annotations.addContext(Page.class, true, Pages.class);
        }
    }

    @Batch public static class Job {}
    @Page public static class Document {
        private int count;
        public int increment() { return ++count; }
    }

    @Test void contextRegistrationDistinguishesDirectReferencesAndNormalScopeProxies() {
        var skip = InvocationEvidence.observed(SkipIfPortableExtensionPresent.class,
                AlternativeScopes.class.getAnnotation(SkipIfPortableExtensionPresent.class));
        assertSame(Portable.class, skip.value());
        assertTrue(Extension.class.isAssignableFrom(skip.value()));
        var extension = new LiteExtensionTranslator(Set.of(Scopes.class, AlternativeScopes.class), getClass().getClassLoader());
        try (var deployment = new CdiDeployment(extension, Job.class, Document.class)) {
            var manager = deployment.manager;
            InvocationEvidence.observed(Scope.class, Batch.class.getAnnotation(Scope.class));
            assertFalse(manager.isNormalScope(Batch.class));
            assertTrue(manager.isNormalScope(Page.class));
            var jobs = manager.createInstance().select(Job.class);
            var job = jobs.get();
            assertSame(job, jobs.get());
            var batch = assertInstanceOf(AlterableContext.class, manager.getContext(Batch.class));
            batch.destroy(manager.resolve(manager.getBeans(Job.class)));
            assertNotSame(job, jobs.get());
            var docs = manager.createInstance().select(Document.class);
            var doc = docs.get();
            assertEquals(1, doc.increment());
            assertEquals(2, docs.get().increment());
            docs.destroy(doc);
            assertEquals(1, doc.increment());
        }
    }
}
