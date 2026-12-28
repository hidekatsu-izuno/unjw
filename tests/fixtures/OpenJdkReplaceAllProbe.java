import java.util.ArrayList;
import java.util.ConcurrentModificationException;
import java.util.Iterator;
import java.util.List;
import java.util.Vector;

public class OpenJdkReplaceAllProbe {
    static void exercise(List<Integer> list) {
        list.add(1);
        list.add(2);
        Iterator<Integer> it = list.iterator();
        it.next();
        List<Integer> view = list.subList(1, 2);
        list.replaceAll(x -> x + 1);
        if (it.next() != 3 || view.get(0) != 3) throw new AssertionError();
        try {
            list.replaceAll(x -> { list.add(9); return x; });
            throw new AssertionError("structural change went undetected");
        } catch (ConcurrentModificationException expected) {
        }
    }

    public static void main(String[] args) {
        exercise(new ArrayList<>());
        exercise(new Vector<>());
    }
}
