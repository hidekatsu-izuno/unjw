import java.nio.file.Path;
import java.nio.file.Paths;

public class PathReleaseProbe {
    public static void main(String[] args) throws Exception {
        for (String invalid : new String[] {"bad\uD800", "\uDC00", "bad\0name"}) {
            try {
                Paths.get(invalid);
                throw new AssertionError("accepted invalid path");
            } catch (java.nio.file.InvalidPathException expected) {
                System.out.println(expected.getIndex() + ":" + invalid.equals(expected.getInput()));
            }
        }
        String[] names = {"", "a", "a/", "a//b", "a/b", "a/é", "a/ê", "a/日", "a/𐀀", "a/𐀁", "a/𐀁😀"};
        for (String name : names) {
            Path left = Paths.get(name);
            System.out.println(left.hashCode() + ":" + left.equals(null) + ":" + left.equals(name));
            for (String other : names) {
                Path right = Paths.get(other);
                System.out.println(left.compareTo(right) + ":" + left.equals(right));
            }
        }
        Path base = Paths.get("x/y");
        System.out.println(base.resolve("z"));
        System.out.println(base.resolveSibling("z"));
        for (Path item : base) System.out.println(item);
        System.out.println(Path.class.getMethod("resolve", String.class).isDefault());
        try {
            System.out.println(Path.class.getMethod("resolve", String.class, String[].class).isVarArgs());
        } catch (NoSuchMethodException expected) {
            System.out.println("old");
        }
    }
}
