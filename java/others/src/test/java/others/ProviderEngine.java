// SPDX-License-Identifier: Apache-2.0
package others;

import java.lang.reflect.InvocationTargetException;
import java.security.Provider;

// Resolve protected methods on the public SPI, never on implementation classes.
final class ProviderEngine<T> {
    final Class<T> api;
    final T instance;

    ProviderEngine(Class<T> api, Provider provider, String algorithm) throws Exception {
        this.api = api;
        String service = api.getSimpleName().replaceFirst("Spi$", "");
        instance = api.cast(provider.getService(service, algorithm).newInstance(null));
    }

    ProviderEngine(Class<T> api, T instance) {
        this.api = api;
        this.instance = instance;
    }

    static Class<?>[] types(Class<?>... parameters) { return parameters; }

    Object call(String name, Class<?>[] parameters, Object... args) throws Exception {
        var method = api.getDeclaredMethod(name, parameters);
        method.setAccessible(true);
        try {
            var value = method.invoke(instance, args);
            InvocationEvidence.record(method);
            return value;
        } catch (InvocationTargetException failure) {
            if (failure.getCause() instanceof Exception cause) throw cause;
            throw failure;
        }
    }

    Object call(String name) throws Exception { return call(name, types()); }
}
