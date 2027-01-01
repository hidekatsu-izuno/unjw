import java.awt.Color;
import java.util.List;
import javax.swing.internal.AccumulativeRunnable;
import javax.swing.internal.BakedArrayList;
import javax.swing.internal.PrintColorUIResource;

public class SwingInternalSupport {
    static class Queue extends AccumulativeRunnable<String> {
        int submitted;
        protected void submit() { submitted++; }
        protected void run(List<String> args) {
            System.out.println(submitted + " " + (args == null ? "null" : args.size()));
            if (args != null && !args.isEmpty()) System.out.println(args.get(0));
        }
    }

    public static void main(String[] args) {
        Queue queue = new Queue();
        queue.add("foo", "bar");
        queue.add("baz");
        queue.run();
        queue.run();
        queue.add();
        queue.run();
        BakedArrayList<String> list = new BakedArrayList<>(2);
        list.add("a");
        list.add("b");
        System.out.println(list.hashCode());
        list.cacheHashCode();
        BakedArrayList<String> copy = new BakedArrayList<>(list);
        System.out.println(list.hashCode() + " " + copy.hashCode() + " " + list.equals(copy));
        list.add("c");
        System.out.println(list.hashCode() + " " + list.equals(copy));
        PrintColorUIResource color = new PrintColorUIResource(0x333333, Color.BLACK);
        System.out.println(color.getRGB() + " " + (color.getPrintColor() == Color.BLACK));
        color = new PrintColorUIResource(0x112233, null);
        System.out.println(color.getPrintColor() == color);
    }
}
