import java.io.InputStream;
import java.lang.invoke.MethodHandles;
import java.util.function.IntUnaryOperator;

public final class DefinedCallbackArrayProbe {
    public interface Step {
        int advance(int n);
        default int twice(int n) { return advance(advance(n)); }
    }

    public static final class Body {
        private static int calls;

        public static Object[] create(int offset) {
            Step action = n -> { calls++; return n + offset; };
            IntUnaryOperator op = n -> { calls++; return n * offset; };
            Step singleton = n -> n - 1;
            Object[] items = {action, op, action, null, singleton};
            items[3] = items;
            return items;
        }

        public static int count() { return calls; }
    }

    public static void main(String[] args) throws Exception {
        try (InputStream in = DefinedCallbackArrayProbe.class.getResourceAsStream("/callback-body.bin")) {
            Class<?> cls = MethodHandles.lookup().defineHiddenClass(in.readAllBytes(), false).lookupClass();
            Object[] items = (Object[]) cls.getMethod("create", int.class).invoke(null, 3);
            System.out.println("identity:" + (items[0] == items[2]) + ":" + (items[3] == items));
            System.out.println("types:" + (items[0] instanceof Step) + ":" + (items[1] instanceof IntUnaryOperator));
            Step step = (Step) items[0];
            System.out.println("step:" + step.advance(1) + ":" + step.twice(3));
            System.out.println("operator:" + ((IntUnaryOperator) items[1]).applyAsInt(4));
            System.out.println("singleton:" + ((Step) items[4]).advance(8));
            System.out.println("calls:" + cls.getMethod("count").invoke(null));
        }
    }
}
