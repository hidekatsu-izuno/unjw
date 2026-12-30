import com.sun.nio.file.ExtendedCopyOption;
import com.sun.nio.file.ExtendedOpenOption;
import com.sun.nio.file.ExtendedWatchEventModifier;
import com.sun.nio.file.SensitivityWatchEventModifier;
import java.nio.file.*;
import java.util.concurrent.TimeUnit;
import static java.nio.file.StandardWatchEventKinds.ENTRY_CREATE;
import static java.nio.file.StandardWatchEventKinds.ENTRY_DELETE;

@SuppressWarnings("removal")
public class ExtendedWatchProbe {
    static final class Hint implements WatchEvent.Modifier {
        public String name() { return "HIGH"; }
        public String toString() { return "HIGH"; }
    }

    static void rejected(Path dir, WatchService service, WatchEvent.Modifier... modifiers)
            throws Exception {
        try {
            dir.register(service, new WatchEvent.Kind<?>[]{ENTRY_DELETE}, modifiers);
            throw new AssertionError("custom modifier accepted");
        } catch (UnsupportedOperationException | NullPointerException expected) {
            System.out.println(expected.getClass().getSimpleName() + "/" + expected.getMessage());
        }
    }

    public static void main(String[] args) throws Exception {
        for (ExtendedOpenOption value : ExtendedOpenOption.values()) {
            OpenOption option = ExtendedOpenOption.valueOf(value.name());
            if (option != value) throw new AssertionError();
            System.out.println(value.ordinal() + "/" + value.name());
        }
        CopyOption copy = ExtendedCopyOption.valueOf("INTERRUPTIBLE");
        System.out.println(copy == ExtendedCopyOption.values()[0]);
        WatchEvent.Modifier tree = ExtendedWatchEventModifier.valueOf("FILE_TREE");
        System.out.println(tree == ExtendedWatchEventModifier.values()[0]);
        Path dir = Files.createDirectory(Paths.get("watched"));
        Path child = Files.createDirectory(dir.resolve("child"));
        WatchEvent.Kind<?>[] kinds = {ENTRY_CREATE};
        try (WatchService service = dir.getFileSystem().newWatchService()) {
            WatchKey first = null;
            for (SensitivityWatchEventModifier hint : SensitivityWatchEventModifier.values()) {
                WatchEvent.Modifier modifier = SensitivityWatchEventModifier.valueOf(hint.name());
                System.out.println(modifier.name() + "/" + hint.sensitivityValueInSeconds());
                WatchKey key = dir.register(service, kinds, modifier);
                if (first == null) first = key;
                if (key != first) throw new AssertionError("duplicate watch");
            }
            WatchEvent.Modifier high = SensitivityWatchEventModifier.HIGH;
            WatchEvent.Modifier custom = new Hint();
            rejected(dir, service, custom);
            rejected(dir, service, high, custom);
            rejected(dir, service, null, custom);
            rejected(dir, service, custom, null);
            rejected(dir.resolve("absent"), service, custom);
            WatchKey recursive = null;
            try {
                recursive = dir.register(service, kinds, high, tree);
            } catch (UnsupportedOperationException expected) {
                System.out.println("tree rejected");
            }
            if (recursive != null) {
                if (recursive != first) throw new AssertionError("changed key entering FILE_TREE");
                Files.createFile(child.resolve("nested"));
                if (service.poll(8, TimeUnit.SECONDS) != first)
                    throw new AssertionError("missing recursive event");
                // Changing coverage must not discard a queued notification.
                if (dir.register(service, kinds, high) != first)
                    throw new AssertionError("changed key leaving FILE_TREE");
                WatchEvent<?> nested = first.pollEvents().get(0);
                String path = nested.context().toString().replace('\\', '/');
                if (nested.kind() != ENTRY_CREATE || !path.equals("child/nested"))
                    throw new AssertionError("wrong recursive event " + path);
                System.out.println("tree " + path);
                if (!first.reset()) throw new AssertionError("invalid after FILE_TREE");
            }
            try {
                dir.register(service, kinds, high, null);
                throw new AssertionError("null modifier accepted");
            } catch (NullPointerException expected) {
                System.out.println("null rejected");
            }
            if (dir.register(service, kinds, high, SensitivityWatchEventModifier.LOW) != first)
                throw new AssertionError("multiple hints");
            // LOW can mean 30 seconds. Return to HIGH before waiting for a change.
            if (dir.register(service, kinds, high) != first) throw new AssertionError("changed key");
            Files.createFile(dir.resolve("file"));
            WatchKey ready = service.poll(8, TimeUnit.SECONDS);
            if (ready == null || ready != first) throw new AssertionError("missing event");
            WatchEvent<?> event = ready.pollEvents().get(0);
            System.out.println(event.kind().name() + "/" + event.context());
            service.close();
            try {
                dir.register(service, kinds, custom);
                throw new AssertionError("closed watch accepted");
            } catch (ClosedWatchServiceException expected) {
                System.out.println("closed before modifier");
            } catch (UnsupportedOperationException expected) {
                System.out.println("modifier before closed");
            }
            try {
                dir.register(service, kinds, high);
                throw new AssertionError("closed watch accepted valid modifier");
            } catch (ClosedWatchServiceException expected) {
                System.out.println("closed with valid modifier");
            }
            try {
                dir.register(service, new WatchEvent.Kind<?>[0], custom);
                throw new AssertionError("empty set accepted");
            } catch (IllegalArgumentException expected) {
                System.out.println("empty before closed");
            }
        }
    }
}
