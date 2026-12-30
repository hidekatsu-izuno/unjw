import java.io.*;
import java.util.Base64;
import java.util.concurrent.Semaphore;

public class SemaphoreStreamProbe {
    public static void main(String[] args) throws Exception {
        for (boolean fair : new boolean[] {false, true}) {
            for (int permits : new int[] {-2, 0, 3}) {
                Semaphore original = new Semaphore(permits, fair);
                ByteArrayOutputStream bytes = new ByteArrayOutputStream();
                try (ObjectOutputStream out = new ObjectOutputStream(bytes)) {
                    out.writeObject(original);
                }
                System.out.println(Base64.getEncoder().encodeToString(bytes.toByteArray()));
                try (ObjectInputStream in = new ObjectInputStream(new ByteArrayInputStream(bytes.toByteArray()))) {
                    Semaphore restored = (Semaphore) in.readObject();
                    if (restored.isFair() != fair || restored.availablePermits() != permits)
                        throw new AssertionError();
                    restored.release(3);
                    if (!restored.tryAcquire() || restored.availablePermits() != permits + 2
                            || original.availablePermits() != permits)
                        throw new AssertionError();
                }
            }
        }
    }
}
