import com.sun.nio.file.SensitivityWatchEventModifier;
import java.nio.file.*;
import java.nio.file.attribute.FileTime;
import java.util.concurrent.TimeUnit;
import static java.nio.file.StandardWatchEventKinds.*;

@SuppressWarnings("removal")
public class WatchLatencyProbe {
    private static final FileTime BASE = FileTime.fromMillis(1700000000000L);
    private final String hint;
    private final Path dir;
    private final WatchKey key;
    private long beforeCreate, beforeModify, beforeDelete;
    private long create = -1, modify = -1, delete = -1;
    private boolean briefCreate, briefDelete, restoredModify;

    private WatchLatencyProbe(WatchService service, SensitivityWatchEventModifier modifier)
            throws Exception {
        hint = modifier == null ? "DEFAULT" : modifier.name();
        dir = Files.createDirectory(Paths.get(hint));
        for (String name : new String[]{"modified", "restored"}) {
            Files.setLastModifiedTime(Files.write(dir.resolve(name), new byte[]{1}), BASE);
        }
        // An exclusive create must leave the existing file intact.
        Path existing = dir.resolve("modified");
        try {
            Files.createFile(existing);
            throw new AssertionError("duplicate create succeeded");
        } catch (FileAlreadyExistsException expected) {
            if (Files.size(existing) != 1) throw new AssertionError("file was truncated");
        }
        WatchEvent.Kind<?>[] kinds = {ENTRY_CREATE, ENTRY_MODIFY, ENTRY_DELETE};
        key = modifier == null ? dir.register(service, kinds) : dir.register(service, kinds, modifier);
    }

    private void change() throws Exception {
        Path brief = Files.createFile(dir.resolve("brief"));
        Files.delete(brief);
        Path restored = Files.write(dir.resolve("restored"), new byte[]{2});
        Files.setLastModifiedTime(restored, BASE);
        if (!Files.getLastModifiedTime(restored).equals(BASE)) throw new AssertionError("mtime");
        beforeModify = System.nanoTime();
        Files.write(dir.resolve("modified"), new byte[]{3});
        beforeCreate = System.nanoTime();
        Files.createFile(dir.resolve("persistent"));
    }

    private void drain(long now) throws Exception {
        boolean remove = false;
        for (WatchEvent<?> event : key.pollEvents()) {
            if (event.kind() == OVERFLOW || event.count() < 1) throw new AssertionError("overflow");
            Path relative = (Path) event.context();
            if (relative.isAbsolute()) throw new AssertionError(relative);
            String file = relative.toString();
            if (file.equals("brief")) {
                briefCreate |= event.kind() == ENTRY_CREATE;
                briefDelete |= event.kind() == ENTRY_DELETE;
            } else if (file.equals("restored")) {
                restoredModify |= event.kind() == ENTRY_MODIFY;
            } else if (file.equals("modified")) {
                if (event.kind() == ENTRY_MODIFY && modify < 0) modify = now - beforeModify;
            } else if (file.equals("persistent")) {
                if (event.kind() == ENTRY_CREATE && create < 0) {
                    create = now - beforeCreate;
                    remove = true;
                } else if (event.kind() == ENTRY_DELETE) {
                    if (create < 0 || remove) throw new AssertionError("premature delete");
                    if (delete < 0) delete = now - beforeDelete;
                }
            } else {
                throw new AssertionError(hint + " unexpected event " + file);
            }
        }
        if (!key.reset()) throw new AssertionError("invalid key");
        if (remove) {
            beforeDelete = System.nanoTime();
            Files.delete(dir.resolve("persistent"));
        }
    }

    private boolean complete() {
        return create >= 0 && modify >= 0 && delete >= 0;
    }

    public static void main(String[] args) throws Exception {
        try (WatchService service = FileSystems.getDefault().newWatchService()) {
            // One service with four keys exercises independent deadlines. A
            // LOW hint may need two 30-second polls on older polling JDKs.
            WatchLatencyProbe[] probes = {
                new WatchLatencyProbe(service, null),
                new WatchLatencyProbe(service, SensitivityWatchEventModifier.HIGH),
                new WatchLatencyProbe(service, SensitivityWatchEventModifier.MEDIUM),
                new WatchLatencyProbe(service, SensitivityWatchEventModifier.LOW)
            };
            for (WatchLatencyProbe probe : probes) probe.change();
            long start = System.nanoTime();
            int pending = probes.length;
            while (pending > 0) {
                long left = 75000 - (System.nanoTime() - start) / 1000000;
                WatchKey ready = left <= 0 ? null : service.poll(left, TimeUnit.MILLISECONDS);
                long now = System.nanoTime();
                if (ready == null) {
                    for (WatchLatencyProbe probe : probes) {
                        if (!probe.complete()) throw new AssertionError(probe.hint
                                + " create=" + probe.create + " modify=" + probe.modify
                                + " delete=" + probe.delete);
                    }
                    throw new AssertionError("missing key");
                }
                WatchLatencyProbe active = null;
                for (WatchLatencyProbe probe : probes) {
                    if (ready == probe.key) active = probe;
                }
                if (active == null || active.dir != ready.watchable())
                    throw new AssertionError("wrong key");
                boolean complete = active.complete();
                active.drain(now);
                if (!complete && active.complete()) pending--;
            }
            for (WatchLatencyProbe probe : probes) {
                System.out.println("hint=" + probe.hint + " create_us=" + probe.create / 1000
                        + " modify_us=" + probe.modify / 1000 + " delete_us=" + probe.delete / 1000
                        + " brief_create=" + probe.briefCreate + " brief_delete=" + probe.briefDelete
                        + " restored_modify=" + probe.restoredModify);
            }
        }
    }
}
