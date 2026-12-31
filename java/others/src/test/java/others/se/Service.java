// SPDX-License-Identifier: Apache-2.0
package others.se;

import java.lang.annotation.*;
import jakarta.decorator.*;
import jakarta.enterprise.context.Dependent;
import jakarta.enterprise.inject.*;
import jakarta.enterprise.inject.spi.Bean;
import jakarta.inject.Inject;
import jakarta.interceptor.*;

public interface Service {
    String read();

    @Dependent class Standard implements Service {
        public String read() { return "standard"; }
    }

    @Alternative @Dependent class Preferred implements Service {
        public String read() { return "preferred"; }
    }

    @Stereotype @Alternative @Retention(RetentionPolicy.RUNTIME) @Target(ElementType.TYPE)
    @interface Special {}

    @Special @Dependent class SpecialService implements Service {
        public String read() { return "special"; }
    }

    @Decorator abstract class Brackets implements Service {
        @Inject @Delegate Service next;
        @Inject @Decorated Bean<Service> decorated;
        public String read() { return decorated.getBeanClass().getSimpleName() + "[" + next.read() + "]"; }
    }

    @InterceptorBinding @Retention(RetentionPolicy.RUNTIME) @Target({ElementType.TYPE, ElementType.METHOD})
    @interface Logged {}

    @Logged @Interceptor class Log {
        @Inject @Intercepted Bean<?> intercepted;
        @AroundInvoke public Object wrap(InvocationContext call) throws Exception {
            return "logged:" + intercepted.getBeanClass().getSimpleName() + ":" + call.proceed();
        }
    }

    @Dependent class Reader {
        @Inject Service service;
        @Logged public String value() { return service.read(); }
    }
}
