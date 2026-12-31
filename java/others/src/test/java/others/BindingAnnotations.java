// SPDX-License-Identifier: Apache-2.0
package others;

import java.lang.annotation.Annotation;
import java.lang.reflect.*;
import java.util.*;
import jakarta.xml.bind.*;
import org.glassfish.jaxb.runtime.api.JAXBRIContext;
import org.glassfish.jaxb.runtime.v2.model.annotation.*;
import static org.junit.jupiter.api.Assertions.*;

final class BindingAnnotations {
    private final Map<Class<? extends Annotation>, Annotation> seen = new HashMap<>();

    // Observe annotations returned to the JAXB model builder during real context construction.
    JAXBContext context(Class<?>... roots) throws JAXBException {
        var delegate = new RuntimeInlineAnnotationReader();
        var reader = (RuntimeAnnotationReader) Proxy.newProxyInstance(getClass().getClassLoader(),
                new Class<?>[]{RuntimeAnnotationReader.class}, (proxy, method, args) -> {
                    try {
                        var result = method.invoke(delegate, args);
                        if (result instanceof Annotation a) seen.put(a.annotationType(), a);
                        if (result instanceof Annotation[] annotations)
                            for (var a : annotations) seen.put(a.annotationType(), a);
                        return result;
                    } catch (InvocationTargetException error) {
                        throw error.getCause();
                    }
                });
        return new org.glassfish.jaxb.runtime.v2.JAXBContextFactory()
                .createContext(roots, Map.of(JAXBRIContext.ANNOTATION_READER, reader));
    }

    <A extends Annotation> A used(Class<A> type) {
        assertTrue(seen.containsKey(type), type.getName());
        return InvocationEvidence.observed(type, seen.get(type));
    }
}
