package nsk.jvmti.GetLocalVariableTable;

import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.assertEquals;

class LocalVariableTableTest {
    @Test
    void nativeAgentValidatesSlotsTypesAndScopes() {
        localtab001.check();
        assertEquals(0, localtab001.getRes());
    }
}
