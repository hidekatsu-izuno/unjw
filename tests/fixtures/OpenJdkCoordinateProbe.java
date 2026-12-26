import java.lang.invoke.*;
import static java.lang.invoke.MethodHandles.*;

public class OpenJdkCoordinateProbe {
    static int fail(int offset, int x) throws Exception {
        if (x < 0) throw new Exception("checked");
        if (x == 0) throw new IllegalArgumentException();
        return x - offset;
    }

    static boolean guarded(VarHandle array) throws Throwable {
        MethodHandle f = lookup().findStatic(OpenJdkCoordinateProbe.class, "fail",
                MethodType.methodType(int.class, int.class, int.class));
        MethodHandle[] filters = {insertArguments(f, 0, 1)};
        MethodHandle original = filters[0];
        VarHandle adapted = filterCoordinates(array, 1, filters);
        if (filters[0] != original) return false;
        int[] a = {42};
        if ((int) adapted.get(a, 1) != 42) return false;
        try {
            int ignored = (int) adapted.get(a, 0);
            return false;
        } catch (IllegalArgumentException expected) {}
        try {
            int ignored = (int) adapted.get(a, -1);
        } catch (IllegalStateException expected) {
            return "checked".equals(expected.getCause().getMessage());
        } catch (Exception leaked) {
            return false;
        }
        return false;
    }

    static boolean endpoint(VarHandle array, int op) {
        try {
            VarHandle vh = op == 0 ? filterCoordinates(array, 2)
                    : op == 1 ? insertCoordinates(array, 2)
                    : collectCoordinates(array, 2, empty(MethodType.methodType(void.class)));
            return (int) vh.get(new int[]{37}, 0) == 37;
        } catch (IllegalArgumentException rejected) {
            return false;
        }
    }

    public static void main(String[] args) throws Throwable {
        VarHandle array = arrayElementVarHandle(int[].class);
        boolean rejected = false;
        try {
            insertCoordinates(array, 0, new Object[]{null});
        } catch (NullPointerException expected) {
            rejected = true;
        }
        System.out.println("JDK-8392515 " + rejected);
        boolean end = endpoint(array, 0) & endpoint(array, 1) & endpoint(array, 2);
        System.out.println("JDK-8392520 " + end);
        boolean wrapped = guarded(array);
        System.out.println("JDK-8392513 " + wrapped);
        if (!rejected || !end || !wrapped) throw new AssertionError();
    }
}
