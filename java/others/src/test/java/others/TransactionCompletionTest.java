// SPDX-License-Identifier: Apache-2.0
package others;

import com.sun.enterprise.transaction.*;
import jakarta.transaction.*;
import jakarta.enterprise.context.spi.*;
import jakarta.enterprise.event.Observes;
import jakarta.enterprise.inject.spi.AfterBeanDiscovery;
import jakarta.enterprise.inject.spi.Extension;
import java.util.*;
import org.junit.jupiter.api.*;
import static jakarta.transaction.Status.*;
import static org.junit.jupiter.api.Assertions.*;

public class TransactionCompletionTest {
    private final JavaEETransactionManagerSimplified local = new JavaEETransactionManagerSimplified();
    private final TransactionManager manager = local;
    private final TransactionSynchronizationRegistry registry = new TransactionSynchronizationRegistryImpl(manager);
    private final List<String> events = new ArrayList<>();

    @BeforeEach void setup() {
        local.setDelegate(new JavaEETransactionManagerSimplifiedDelegate());
    }

    @AfterEach void cleanup() throws Exception {
        try {
            int status = manager.getStatus();
            if (status == STATUS_ACTIVE || status == STATUS_MARKED_ROLLBACK) manager.rollback();
        } finally {
            local.shutdown();
        }
    }

    @TransactionScoped
    public static class Sequence implements java.io.Serializable {
        private int count;
        public int next() { return ++count; }
    }

    static class Scope implements Extension, Context {
        private final TransactionSynchronizationRegistry registry;
        Scope(TransactionSynchronizationRegistry registry) { this.registry = registry; }
        void register(@Observes AfterBeanDiscovery event) { event.addContext(this); }
        public Class<TransactionScoped> getScope() { return TransactionScoped.class; }
        public boolean isActive() { return registry.getTransactionKey() != null; }

        @SuppressWarnings("unchecked")
        public <T> T get(Contextual<T> bean) { return (T) registry.getResource(bean); }

        public <T> T get(Contextual<T> bean, CreationalContext<T> creation) {
            T existing = get(bean);
            if (existing != null || creation == null) return existing;
            T instance = bean.create(creation);
            registry.putResource(bean, instance);
            registry.registerInterposedSynchronization(new Synchronization() {
                public void beforeCompletion() {}
                public void afterCompletion(int status) { bean.destroy(instance, creation); }
            });
            return instance;
        }
    }

    @Test void transactionScopedProxyFollowsTheResumedTransaction() throws Exception {
        try (var deployment = new CdiDeployment(new Scope(registry), Sequence.class)) {
            var bean = deployment.manager.resolve(deployment.manager.getBeans(Sequence.class));
            InvocationEvidence.observed(TransactionScoped.class, bean.getBeanClass().getAnnotation(TransactionScoped.class));
            assertEquals(TransactionScoped.class, bean.getScope());
            var sequence = deployment.manager.createInstance().select(Sequence.class).get();
            assertThrows(jakarta.enterprise.context.ContextNotActiveException.class, sequence::next);
            manager.begin();
            assertEquals(1, sequence.next());
            var first = manager.suspend();
            try {
                manager.begin();
                assertEquals(1, sequence.next());
                manager.rollback();
            } finally {
                if (manager.getTransaction() != null) manager.rollback();
                manager.resume(first);
            }
            assertEquals(2, sequence.next());
            manager.commit();
            assertThrows(jakarta.enterprise.context.ContextNotActiveException.class, sequence::next);
        }
    }

    private Synchronization listener(String id) {
        return new Synchronization() {
            public void beforeCompletion() { InvocationEvidence.callback(); events.add("before:" + id); }
            public void afterCompletion(int outcome) { InvocationEvidence.callback(); events.add("after:" + id + ":" + outcome); }
        };
    }

    @Test void commitBracketsInterposedCallbacksAndDiscardsResources() throws Exception {
        assertEquals(STATUS_NO_TRANSACTION, manager.getStatus());
        manager.setTransactionTimeout(0);
        manager.begin();
        Transaction current = manager.getTransaction();
        current.registerSynchronization(listener("normal"));
        registry.registerInterposedSynchronization(listener("inner"));
        registry.putResource("key", "first");
        assertEquals(STATUS_ACTIVE, registry.getTransactionStatus());
        assertEquals("first", registry.getResource("key"));
        current.commit();
        assertEquals(List.of("before:normal", "before:inner", "after:inner:" + STATUS_COMMITTED,
                "after:normal:" + STATUS_COMMITTED), events);
        assertEquals(STATUS_NO_TRANSACTION, manager.getStatus());
        manager.begin();
        assertNull(registry.getResource("key"));
        manager.rollback();
    }

    @Test void rollbackOnlyForcesRollbackOnCommit() throws Exception {
        manager.begin();
        var current = manager.getTransaction();
        current.registerSynchronization(listener("local"));
        current.setRollbackOnly();
        assertTrue(registry.getRollbackOnly());
        assertEquals(STATUS_MARKED_ROLLBACK, manager.getStatus());
        assertThrows(RollbackException.class, manager::commit);
        assertEquals(List.of("after:local:" + STATUS_ROLLEDBACK), events);
        assertEquals(STATUS_NO_TRANSACTION, manager.getStatus());
    }

    @Test void suspendingAndResumingRestoresResourceIdentity() throws Exception {
        manager.begin();
        var token = new Object();
        registry.putResource("key", token);
        Transaction first = manager.suspend();
        assertEquals(STATUS_NO_TRANSACTION, manager.getStatus());
        assertThrows(IllegalStateException.class, manager::setRollbackOnly);
        manager.begin();
        assertNull(registry.getResource("key"));
        manager.setRollbackOnly();
        manager.rollback();
        manager.resume(first);
        assertSame(token, registry.getResource("key"));
        first.registerSynchronization(listener("first"));
        first.rollback();
        assertEquals(List.of("after:first:" + STATUS_ROLLEDBACK), events);
    }

    @Test void userTransactionAndManagerShareRollbackStatus() throws Exception {
        var facade = new UserTransactionImpl();
        facade.setForTesting(local, new org.glassfish.api.invocation.InvocationManagerImpl());
        UserTransaction user = facade;
        manager.begin();
        user.setRollbackOnly();
        assertEquals(STATUS_MARKED_ROLLBACK, registry.getTransactionStatus());
        manager.rollback();
        assertEquals(STATUS_NO_TRANSACTION, manager.getStatus());
    }
}
