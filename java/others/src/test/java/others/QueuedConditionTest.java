// SPDX-License-Identifier: Apache-2.0
package others;

import java.util.Date;
import java.util.concurrent.locks.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class QueuedConditionTest {
    private static class IntGate extends AbstractQueuedSynchronizer {
        IntGate() { super(); }
        @Override protected boolean tryAcquire(int amount) {
            if (!compareAndSetState(0, amount)) return false;
            setExclusiveOwnerThread(Thread.currentThread());
            return true;
        }
        @Override protected boolean tryRelease(int amount) {
            if (!isHeldExclusively() || amount != getState()) throw new IllegalMonitorStateException();
            setExclusiveOwnerThread(null);
            setState(0);
            return true;
        }
        @Override protected boolean isHeldExclusively() {
            return getExclusiveOwnerThread() == Thread.currentThread();
        }
        final ConditionObject changed = new ConditionObject();
    }

    private static class LongGate extends AbstractQueuedLongSynchronizer {
        LongGate() { super(); }
        @Override protected boolean tryAcquire(long amount) {
            if (!compareAndSetState(0, amount)) return false;
            setExclusiveOwnerThread(Thread.currentThread());
            return true;
        }
        @Override protected boolean tryRelease(long amount) {
            if (!isHeldExclusively() || amount != getState()) throw new IllegalMonitorStateException();
            setExclusiveOwnerThread(null);
            setState(0);
            return true;
        }
        @Override protected boolean isHeldExclusively() {
            return getExclusiveOwnerThread() == Thread.currentThread();
        }
        final class Queue extends ConditionObject {
            void verifyEmpty() {
                assertFalse(super.hasWaiters());
                assertEquals(0, super.getWaitQueueLength());
                assertTrue(super.getWaitingThreads().isEmpty());
            }
        }
        final Queue changed = new Queue();
    }

    @Test void timedOutWaitRestoresIntStateAndCleansWaiters() throws Exception {
        var gate = new IntGate();
        assertThrows(IllegalMonitorStateException.class, gate.changed::awaitUninterruptibly);
        assertThrows(IllegalMonitorStateException.class, gate.changed::await);
        gate.acquire(7);
        try {
            assertFalse(gate.changed.awaitUntil(new Date(0)));
            assertTrue(gate.isHeldExclusively());
            assertFalse(gate.hasWaiters(gate.changed));
            assertThrows(IllegalMonitorStateException.class, () -> gate.release(1));
        } finally {
            assertTrue(gate.release(7));
        }
    }

    @Test void timedOutWaitRestoresStateLargerThanAnInteger() throws Exception {
        var gate = new LongGate();
        long state = (1L << 40) + 7;
        assertThrows(IllegalMonitorStateException.class, gate.changed::awaitUninterruptibly);
        assertThrows(IllegalMonitorStateException.class, gate.changed::await);
        gate.acquire(state);
        try {
            assertFalse(gate.changed.awaitUntil(new Date(0)));
            assertTrue(gate.isHeldExclusively());
            gate.changed.verifyEmpty();
            assertThrows(IllegalMonitorStateException.class, () -> gate.release(7));
        } finally {
            assertTrue(gate.release(state));
        }
    }

    private static class NoModes extends AbstractQueuedSynchronizer {
        void verifyDefaults() {
            assertThrows(UnsupportedOperationException.class, () -> super.tryAcquire(1));
            assertThrows(UnsupportedOperationException.class, () -> super.tryRelease(1));
            assertThrows(UnsupportedOperationException.class, () -> super.tryAcquireShared(1));
            assertThrows(UnsupportedOperationException.class, () -> super.tryReleaseShared(1));
            assertThrows(UnsupportedOperationException.class, super::isHeldExclusively);
        }
    }

    private static class NoLongModes extends AbstractQueuedLongSynchronizer {
        void verifyDefaults() {
            assertThrows(UnsupportedOperationException.class, () -> super.tryAcquire(1L));
            assertThrows(UnsupportedOperationException.class, () -> super.tryRelease(1L));
            assertThrows(UnsupportedOperationException.class, () -> super.tryAcquireShared(1L));
            assertThrows(UnsupportedOperationException.class, () -> super.tryReleaseShared(1L));
            assertThrows(UnsupportedOperationException.class, super::isHeldExclusively);
        }
    }

    @Test void unsupportedModesFailBeforeAnyThreadQueues() {
        var small = new NoModes();
        var large = new NoLongModes();
        small.verifyDefaults();
        large.verifyDefaults();
        assertFalse(small.hasQueuedThreads());
        assertFalse(large.hasQueuedThreads());
    }
}
