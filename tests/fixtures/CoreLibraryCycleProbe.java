import java.io.*;
import java.util.*;

public class CoreLibraryCycleProbe {
    static class Key implements Serializable {
        Map<Object, String> map;
        String name = "ready";
        public int hashCode() { return name == null ? 0 : 1; }
    }

    static class Member implements Serializable {
        String name = "ready";
        Set<Member> set = new HashSet<>();
        public int hashCode() { return name.hashCode(); }
    }

    static class Base implements Serializable {
        Long id = 123L;
        Node parent;
        public int hashCode() { return id.hashCode(); }
    }

    static class Node extends Base {
        Set<Node> children = new HashSet<>();
    }

    static Object copy(Object original) throws Exception {
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        try (ObjectOutputStream out = new ObjectOutputStream(bytes)) {
            out.writeObject(original);
        }
        try (ObjectInputStream in = new ObjectInputStream(new ByteArrayInputStream(bytes.toByteArray()))) {
            return in.readObject();
        }
    }

    public static void main(String[] args) throws Exception {
        Key key = new Key();
        key.map = new HashMap<>();
        key.map.put(key, "owner");
        Key result = (Key) copy(key);
        if (!"owner".equals(result.map.get(result))) throw new AssertionError("bucket");

        key.map = new LinkedHashMap<>();
        key.map.put("first", "first");
        key.map.put(key, "owner");
        key.map.put(null, "last");
        result = (Key) copy(key);
        if (!"owner".equals(result.map.get(result))
                || !Arrays.asList("first", result, null).equals(new ArrayList<>(result.map.keySet()))) {
            throw new AssertionError("order");
        }

        Member member = new Member();
        member.set.add(member);
        Member restored = (Member) copy(member);
        if (!restored.set.contains(restored)) throw new AssertionError("self reference");

        Node child = new Node();
        child.parent = new Node();
        child.parent.children.add(child);
        Node restoredChild = (Node) copy(child);
        if (!restoredChild.parent.children.contains(restoredChild)) throw new AssertionError("parent");
    }
}
