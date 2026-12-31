// SPDX-License-Identifier: Apache-2.0
package others;

import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class VirtualMachineErrorTest {
    private static class Failure extends VirtualMachineError {
        Failure() { super(); }
        Failure(String message) { super(message); }
        Failure(Throwable cause) { super(cause); }
        Failure(String message, Throwable cause) { super(message, cause); }
    }

    @Test void lateCauseKeepsTheOriginalMessage() {
        var cause = new Exception("cause");
        var empty = new Failure();
        empty.initCause(cause);
        assertNull(empty.getMessage());
        assertSame(cause, empty.getCause());
        var named = new Failure("failure");
        named.initCause(cause);
        assertEquals("failure", named.getMessage());
        assertSame(cause, named.getCause());
    }

    @Test void explicitCauseLocksInitializationEvenWhenNull() {
        var cause = new Exception("cause");
        var derived = new Failure(cause);
        assertEquals(cause.toString(), derived.getMessage());
        assertSame(cause, derived.getCause());
        var named = new Failure("failure", null);
        assertNull(named.getCause());
        assertEquals("failure", named.getMessage());
        assertThrows(IllegalStateException.class, () -> named.initCause(cause));
    }
}
