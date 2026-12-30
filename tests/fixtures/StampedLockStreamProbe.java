import java.io.*;
import java.util.Base64;
import java.util.concurrent.locks.StampedLock;

public class StampedLockStreamProbe {
    public static void main(String[] args) throws Exception {
        StampedLock lock = new StampedLock();
        long stamp = lock.writeLock();
        try {
            ByteArrayOutputStream bytes = new ByteArrayOutputStream();
            try (ObjectOutputStream out = new ObjectOutputStream(bytes)) {
                out.writeObject(lock);
            }
            System.out.println(Base64.getEncoder().encodeToString(bytes.toByteArray()));
            try (ObjectInputStream in = new ObjectInputStream(new ByteArrayInputStream(bytes.toByteArray()))) {
                StampedLock copy = (StampedLock) in.readObject();
                long optimistic = copy.tryOptimisticRead();
                if (optimistic == 0 || !copy.validate(optimistic) || !lock.isWriteLocked())
                    throw new AssertionError();
                long write = copy.tryWriteLock();
                if (write == 0 || copy.validate(optimistic)) throw new AssertionError();
                copy.unlockWrite(write);
                copy.asReadLock().lock();
                copy.asReadLock().unlock();
            }
        } finally {
            lock.unlockWrite(stamp);
        }
    }
}
