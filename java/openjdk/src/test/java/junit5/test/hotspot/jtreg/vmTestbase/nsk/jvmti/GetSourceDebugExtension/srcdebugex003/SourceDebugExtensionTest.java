package nsk.jvmti.GetSourceDebugExtension;

import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.assertEquals;

class SourceDebugExtensionTest {
    @Test
    void nativeAgentReadsSourceDebugAttribute() {
        assertEquals(0, srcdebugex003.getSrcDebugX(false));
    }
}
