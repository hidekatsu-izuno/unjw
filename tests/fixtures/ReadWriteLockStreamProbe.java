import java.io.*;
import java.util.Base64;
import java.util.concurrent.locks.ReentrantReadWriteLock;

public class ReadWriteLockStreamProbe {
    public static void main(String[] args) throws Exception {
        for (boolean fair : new boolean[] {false, true}) {
            ReentrantReadWriteLock lock = new ReentrantReadWriteLock(fair);
            ByteArrayOutputStream bytes = new ByteArrayOutputStream();
            lock.writeLock().lock();
            lock.readLock().lock();
            try (ObjectOutputStream out = new ObjectOutputStream(bytes)) {
                out.writeObject(lock);
                out.writeObject(lock.readLock());
                out.writeObject(lock.writeLock());
            } finally {
                lock.readLock().unlock();
                lock.writeLock().unlock();
            }
            System.out.println(Base64.getEncoder().encodeToString(bytes.toByteArray()));
            try (ObjectInputStream in = new ObjectInputStream(new ByteArrayInputStream(bytes.toByteArray()))) {
                ReentrantReadWriteLock copy = (ReentrantReadWriteLock) in.readObject();
                if (copy.isFair() != fair || copy.isWriteLocked() || copy.getReadLockCount() != 0
                        || copy.readLock() != in.readObject() || copy.writeLock() != in.readObject())
                    throw new AssertionError();
                copy.readLock().lock();
                if (copy.getReadHoldCount() != 1 || copy.writeLock().tryLock()) throw new AssertionError();
                copy.readLock().unlock();
                if (!copy.writeLock().tryLock() || !copy.isWriteLocked()) throw new AssertionError();
                copy.writeLock().unlock();
            }
        }
    }
}
