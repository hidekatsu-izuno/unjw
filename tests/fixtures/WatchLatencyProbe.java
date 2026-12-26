import com.sun.nio.file.SensitivityWatchEventModifier;
import java.nio.file.*;
import java.util.concurrent.TimeUnit;
import static java.nio.file.StandardWatchEventKinds.*;

@SuppressWarnings("removal")
public class WatchLatencyProbe {
    public static void main(String[] args) throws Exception {
        Path dir = Files.createDirectory(Paths.get("timing"));
        try (WatchService service = FileSystems.getDefault().newWatchService()) {
            WatchKey key = dir.register(service, new WatchEvent.Kind<?>[] {ENTRY_CREATE, ENTRY_DELETE},
                    SensitivityWatchEventModifier.HIGH);
            long start = System.nanoTime();
            Path transientFile = Files.createFile(dir.resolve("brief"));
            Files.delete(transientFile);
            long before = System.nanoTime();
            Files.createFile(dir.resolve("persistent"));
            long created = -1;
            long deleted = -1;
            boolean briefCreate = false;
            boolean briefDelete = false;
            while (deleted < 0) {
                long left = 16000 - (System.nanoTime() - start) / 1000000;
                if (left <= 0 || service.poll(Math.min(8000, left), TimeUnit.MILLISECONDS) != key)
                    throw new AssertionError(created < 0 ? "missing create" : "missing delete");
                long now = System.nanoTime();
                boolean remove = false;
                for (WatchEvent<?> event : key.pollEvents()) {
                    if (event.kind() == OVERFLOW) throw new AssertionError("overflow");
                    String file = event.context().toString();
                    if (file.equals("brief")) {
                        briefCreate |= event.kind() == ENTRY_CREATE;
                        briefDelete |= event.kind() == ENTRY_DELETE;
                    } else if (file.equals("persistent")) {
                        if (event.kind() == ENTRY_CREATE && created < 0) {
                            created = now - before;
                            remove = true;
                        } else if (event.kind() == ENTRY_DELETE) {
                            if (created < 0 || remove) throw new AssertionError("premature delete");
                            deleted = now - before;
                        }
                    }
                }
                if (!key.reset()) throw new AssertionError("invalid key");
                if (remove) {
                    before = System.nanoTime();
                    Files.delete(dir.resolve("persistent"));
                }
            }
            System.out.println("create_us=" + created / 1000 + " delete_us=" + deleted / 1000
                    + " brief_create=" + briefCreate + " brief_delete=" + briefDelete);
        }
    }
}
