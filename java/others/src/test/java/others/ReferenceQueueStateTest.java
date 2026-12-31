// SPDX-License-Identifier: Apache-2.0
package others;

import java.lang.ref.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class ReferenceQueueStateTest {
    static class Copyable extends SoftReference<String> implements Cloneable {
        Copyable(String value, ReferenceQueue<String> queue) { super(value, queue); }
        Object copy() throws CloneNotSupportedException { return super.clone(); }
    }

    @Test void identityAndQueueMembershipChangeIndependentlyOfEquality() {
        var queue = new ReferenceQueue<String>();
        String value = new String("entry");
        try {
            SoftReference<String> soft = new Copyable(value, queue);
            Reference<String> reference = soft;
            assertSame(value, soft.get());
            assertTrue(reference.refersTo(value));
            assertFalse(reference.refersTo("entry"));
            assertThrows(CloneNotSupportedException.class, ((Copyable) soft)::copy);
            assertNull(queue.poll());
            assertTrue(reference.enqueue());
            assertNull(soft.get());
            assertTrue(reference.refersTo(null));
            assertFalse(reference.enqueue());
            assertSame(reference, queue.poll());
            assertNull(queue.poll());
        } finally { Reference.reachabilityFence(value); }
    }
}
