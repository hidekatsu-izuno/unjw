// SPDX-License-Identifier: Apache-2.0
package others;

import java.lang.annotation.*;
import jakarta.el.ExpressionFactory;
import jakarta.el.StandardELContext;
import jakarta.enterprise.context.Dependent;
import jakarta.enterprise.event.Observes;
import jakarta.enterprise.inject.*;
import jakarta.enterprise.inject.spi.*;
import jakarta.enterprise.inject.literal.NamedLiteral;
import jakarta.inject.*;
import jakarta.interceptor.*;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.params.ParameterizedTest;
import org.junit.jupiter.params.provider.EnumSource;
import static org.junit.jupiter.api.Assertions.*;

public class CdiDiscoveryTest {
    @Retention(RetentionPolicy.RUNTIME) @Target({ElementType.TYPE, ElementType.METHOD})
    public @interface Trace {}

    @Retention(RetentionPolicy.RUNTIME) @Target({ElementType.TYPE, ElementType.FIELD})
    public @interface Remote {}

    @Retention(RetentionPolicy.RUNTIME) @Target(ElementType.TYPE)
    public @interface Endpoint {}

    @Trace @jakarta.interceptor.Interceptor
    public static class Prefix {
        @AroundInvoke public Object decorate(InvocationContext context) throws Exception {
            return "seen:" + context.proceed();
        }
    }

    public interface Channel { String read(); }
    @Dependent public static class Local implements Channel {
        public String read() { return "local"; }
    }
    @Dependent @Alternative public static class Preferred implements Channel {
        public String read() { return "preferred"; }
    }
    @Endpoint @Remote public static class Network implements Channel {
        public String read() { return "network"; }
    }
    @Dependent public static class Reader {
        @Inject Channel standard;
        @Remote @Inject Channel remote;
    }
    @Dependent public static class Manual {
        public String read() { return "manual"; }
        public final String fixed() { return "fixed"; }
    }

    enum Registration { DIRECT, MODEL, CONFIGURATOR }
    public static class Discovery implements Extension {
        private final Registration strategy;
        Discovery(Registration strategy) { this.strategy = strategy; }
        public void before(@Observes BeforeBeanDiscovery event, BeanManager manager) {
            switch (strategy) {
                case DIRECT -> {
                    event.addQualifier(Remote.class);
                    event.addInterceptorBinding(Trace.class);
                }
                case MODEL -> {
                    event.addQualifier(manager.createAnnotatedType(Remote.class));
                    event.addInterceptorBinding(manager.createAnnotatedType(Trace.class));
                }
                case CONFIGURATOR -> {
                    event.configureQualifier(Remote.class);
                    event.configureInterceptorBinding(Trace.class);
                }
            }
            event.addStereotype(Endpoint.class, Dependent.Literal.INSTANCE);
            event.addAnnotatedType(Network.class, "network");
        }
        public void after(@Observes AfterTypeDiscovery event) {
            event.getAlternatives().add(Preferred.class);
            event.getInterceptors().add(Prefix.class);
            assertTrue(event.getDecorators().isEmpty());
            event.addAnnotatedType(Reader.class, "reader").add(NamedLiteral.of("client"));
        }
    }

    private CdiDeployment deploy(Registration strategy) {
        return new CdiDeployment(new Discovery(strategy), Local.class, Preferred.class, Prefix.class);
    }

    @ParameterizedTest @EnumSource(Registration.class)
    void discoveredQualifierAndEnabledAlternativeChooseDifferentServices(Registration strategy) {
        try (var deployment = deploy(strategy)) {
            var manager = deployment.manager;
            assertEquals(1, manager.getBeans("client").size());
            var reader = manager.createInstance().select(Reader.class).get();
            assertEquals("preferred", reader.standard.read());
            assertEquals("network", reader.remote.read());
            assertTrue(manager.isQualifier(Remote.class));
            assertTrue(manager.isStereotype(Endpoint.class));
        }
    }

    @ParameterizedTest @EnumSource(Registration.class)
    void interceptionFactoryWrapsOneInstanceAndLeavesFinalMethodsAlone(Registration strategy) {
        try (var deployment = deploy(strategy)) {
            var manager = deployment.manager;
            var context = manager.<Manual>createCreationalContext(null);
            try {
                var factory = manager.createInterceptionFactory(context, Manual.class);
                factory.ignoreFinalMethods().configure().filterMethods(m -> m.getJavaMember().getName().equals("read"))
                        .findFirst().orElseThrow().add(Prefix.class.getAnnotation(Trace.class));
                var original = new Manual();
                var wrapped = factory.createInterceptedInstance(original);
                assertEquals("seen:manual", wrapped.read());
                assertEquals("fixed", wrapped.fixed());
                assertEquals("manual", original.read());
                assertThrows(IllegalStateException.class, () -> factory.createInterceptedInstance(new Manual()));
            } finally { context.release(); }
        }
    }

    @Named("invoice") @Dependent
    public static class Invoice {
        public int getTotal() { return 23; }
    }

    @Test void expressionFactoryResolvesNamedCdiBeanProperties() {
        try (var deployment = new CdiDeployment(new Extension() {}, Invoice.class)) {
            var manager = deployment.manager;
            var factory = manager.wrapExpressionFactory(ExpressionFactory.newInstance());
            var context = new StandardELContext(factory);
            context.addELResolver(manager.getELResolver());
            var expression = factory.createValueExpression(context, "#{invoice.total * 2}", Long.class);
            assertEquals(46L, (Long) expression.getValue(context));
        }
    }
}
