import java.io.*;
import java.util.*;
import java.util.concurrent.*;

public class SkipListStreamProbe {
    @SuppressWarnings("unchecked")
    public static void main(String[] args) throws Exception {
        ConcurrentSkipListMap<String, String> map = new ConcurrentSkipListMap<>();
        map.put("b", "beta");
        map.put("a", "alpha");
        map.put("c", "gamma");
        ConcurrentNavigableMap<String, String> range = map.subMap("a", true, "c", false).descendingMap();
        ConcurrentSkipListSet<String> set = new ConcurrentSkipListSet<>(map.keySet());
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        try (ObjectOutputStream out = new ObjectOutputStream(bytes)) {
            out.writeObject(range);
            out.writeObject(map);
            out.writeObject(set.tailSet("b", true).descendingSet());
            out.writeObject(set);
        }
        System.out.println(Base64.getEncoder().encodeToString(bytes.toByteArray()));
        try (ObjectInputStream in = new ObjectInputStream(new ByteArrayInputStream(bytes.toByteArray()))) {
            ConcurrentNavigableMap<String, String> sub = (ConcurrentNavigableMap<String, String>) in.readObject();
            ConcurrentSkipListMap<String, String> root = (ConcurrentSkipListMap<String, String>) in.readObject();
            if (!sub.firstKey().equals("b") || sub.containsKey("c") || !root.equals(map))
                throw new AssertionError();
            sub.remove("a");
            if (root.containsKey("a")) throw new AssertionError();
            NavigableSet<String> subset = (NavigableSet<String>) in.readObject();
            NavigableSet<String> full = (NavigableSet<String>) in.readObject();
            if (!subset.first().equals("c") || subset.contains("a")) throw new AssertionError();
            full.remove("c");
            if (!subset.first().equals("b")) throw new AssertionError();
        }
    }
}
