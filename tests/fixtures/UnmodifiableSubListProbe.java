import java.util.*;

public class UnmodifiableSubListProbe {
    static void check(List<Integer> base) {
        List<Integer> view = Collections.unmodifiableList(base).subList(1, 4).subList(1, 3);
        base.set(2, 42);
        System.out.println((view instanceof RandomAccess) + "/" + view);
        for (int value : view) System.out.println(value);
        try {
            view.remove(0);
            throw new AssertionError();
        } catch (UnsupportedOperationException expected) {
            System.out.println("read-only");
        }
        try {
            view.subList(0, 3);
            throw new AssertionError();
        } catch (IndexOutOfBoundsException expected) {
            System.out.println("range checked");
        }
    }
    public static void main(String[] args) {
        List<Integer> input = Arrays.asList(1, 2, 3, 4);
        check(new ArrayList<>(input));
        check(new LinkedList<>(input));
    }
}
