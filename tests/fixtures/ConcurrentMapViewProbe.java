import java.io.*;
import java.util.*;
import java.util.concurrent.ConcurrentHashMap;

public class ConcurrentMapViewProbe {
    @SuppressWarnings("unchecked")
    public static void main(String[] args) throws Exception {
        ConcurrentHashMap<String, String> map = new ConcurrentHashMap<>();
        System.out.println(map.keySet());
        map.put("a", "first");
        System.out.println(map.keySet());
        System.out.println(map.values());
        System.out.println(map.entrySet());
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        try (ObjectOutputStream out = new ObjectOutputStream(bytes)) {
            out.writeObject(map.keySet("default"));
            out.writeObject(map.values());
            out.writeObject(map.entrySet());
            out.writeObject(map);
        }
        try (ObjectInputStream in = new ObjectInputStream(new ByteArrayInputStream(bytes.toByteArray()))) {
            ConcurrentHashMap.KeySetView<String, String> keys =
                (ConcurrentHashMap.KeySetView<String, String>) in.readObject();
            Collection<?> values = (Collection<?>) in.readObject();
            Set<?> entries = (Set<?>) in.readObject();
            if (keys.getMap() != in.readObject() || !keys.equals(map.keySet()))
                throw new AssertionError();
            if (!keys.add("b") || !values.remove("first")) throw new AssertionError();
            System.out.println(keys);
            System.out.println(values);
            System.out.println(entries);
            if (!entries.remove(new AbstractMap.SimpleEntry<>("b", "default")) || !keys.isEmpty())
                throw new AssertionError();
        }
    }
}
