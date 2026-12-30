import java.io.*;
import java.util.*;
import java.util.concurrent.*;

public class CopyOnWriteViewsProbe {
    @SuppressWarnings("unchecked")
    private static <T> T copy(T object) throws Exception {
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        try (ObjectOutputStream out = new ObjectOutputStream(bytes)) {
            out.writeObject(object);
        }
        System.out.println(Base64.getEncoder().encodeToString(bytes.toByteArray()));
        try (ObjectInputStream in = new ObjectInputStream(new ByteArrayInputStream(bytes.toByteArray()))) {
            return (T) in.readObject();
        }
    }

    public static void main(String[] args) throws Exception {
        CopyOnWriteArrayList<String> list = new CopyOnWriteArrayList<>();
        if (!copy(list).isEmpty()) throw new AssertionError();
        list.addAll(Arrays.asList("a", "a", "b", null, "c", "d", "a"));
        List<String> sub = list.subList(1, 6);
        Iterator<String> old = sub.iterator();
        if (!sub.remove("a") || sub.remove("a")) throw new AssertionError();
        sub.add("e");
        if (!sub.removeIf(x -> x == null || x.equals("d"))) throw new AssertionError();
        System.out.println(list);
        while (old.hasNext()) System.out.println(old.next());
        if (!sub.retainAll(Arrays.asList("c", "e"))) throw new AssertionError();
        if (!sub.removeAll(Collections.singleton("e"))) throw new AssertionError();
        System.out.println(list);
        list.add(null);
        CopyOnWriteArrayList<String> result = copy(list);
        result.add("new");
        System.out.println(result);
        CopyOnWriteArraySet<String> set = copy(new CopyOnWriteArraySet<>(list));
        if (!set.add("new") || set.add("new")) throw new AssertionError();
        System.out.println(set);
    }
}
