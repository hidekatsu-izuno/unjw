// SPDX-License-Identifier: Apache-2.0
package others;

import jakarta.enterprise.context.Dependent;
import jakarta.enterprise.inject.build.compatible.spi.*;
import org.jboss.weld.lite.extension.translator.LiteExtensionTranslator;
import java.util.List;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

public class CdiExtensionTest {
    @Dependent
    public static class Source {
        public String text() { return "ok"; }
    }

    public static class Rewrite implements BuildCompatibleExtension {
        @Enhancement(types = Source.class)
        public void change(ClassConfig config) {
            config.addAnnotation(jakarta.inject.Named.class);
        }
    }

    @Test void enhancementChangesLookupByName() {
        var extension = new LiteExtensionTranslator(List.of(Rewrite.class), getClass().getClassLoader());
        try (var deployment = new CdiDeployment(extension, Source.class)) {
            assertEquals(1, deployment.manager.getBeans("source").size());
            assertEquals("ok", deployment.manager.createInstance().select(Source.class).get().text());
        }
    }
}
