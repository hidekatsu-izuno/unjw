import java.io.*;
import java.util.*;

public class TreeMapRangeStreamProbe {
    @SuppressWarnings("unchecked")
    public static void main(String[] args) throws Exception {
        TreeMap<String, String> root = new TreeMap<>();
        root.put("c", "three");
        root.put("a", "one");
        root.put("b", "two");
        NavigableMap<String, String> range = root.subMap("a", true, "c", false);
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        try (ObjectOutputStream out = new ObjectOutputStream(bytes)) {
            out.writeObject(range);
            out.writeObject(range.descendingMap());
            out.writeObject(root.headMap("b", true));
            out.writeObject(root.descendingMap());
            out.writeObject(root);
        }
        System.out.println(Base64.getEncoder().encodeToString(bytes.toByteArray()));
        try (ObjectInputStream in = new ObjectInputStream(new ByteArrayInputStream(bytes.toByteArray()))) {
            NavigableMap<String, String> forward = (NavigableMap<String, String>) in.readObject();
            NavigableMap<String, String> backward = (NavigableMap<String, String>) in.readObject();
            NavigableMap<String, String> head = (NavigableMap<String, String>) in.readObject();
            NavigableMap<String, String> reverse = (NavigableMap<String, String>) in.readObject();
            TreeMap<String, String> map = (TreeMap<String, String>) in.readObject();
            if (!forward.firstKey().equals("a") || !backward.firstKey().equals("b")
                    || !head.lastKey().equals("b") || !reverse.firstKey().equals("c")
                    || forward.containsKey("c") || backward.containsKey("c"))
                throw new AssertionError();
            backward.remove("a");
            if (map.containsKey("a") || forward.containsKey("a") || head.size() != 1)
                throw new AssertionError();
            map.put("a", "updated");
            if (!"updated".equals(backward.lastEntry().getValue())) throw new AssertionError();
        }
    }
}
