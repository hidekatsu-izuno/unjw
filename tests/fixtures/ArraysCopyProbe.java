import java.lang.reflect.Array;
import java.util.Arrays;

public class ArraysCopyProbe {
    private static class Element {}

    public static void main(String[] args) {
        String[] original = { "first", "second", null };
        Object[] copy = Arrays.copyOf(original, 4);
        check(copy != original && copy.getClass() == String[].class);
        check(copy[0] == original[0] && copy[1] == original[1] && copy[3] == null);
        check(Arrays.copyOf(original, 0).getClass() == String[].class);
        check(Arrays.copyOfRange(original, 1, 5).getClass() == String[].class);
        check(Arrays.toString(Arrays.copyOfRange(original, 1, 5)).equals("[second, null, null, null]"));
        check(Arrays.toString(Arrays.copyOfRange(original, original.length, 5)).equals("[null, null]"));

        String[][] rows = { original };
        Object[][] rowCopy = Arrays.copyOf(rows, 2);
        check(rowCopy.getClass() == String[][].class && rowCopy[0] == original && rowCopy[1] == null);
        Object[] nestedPrimitives = Arrays.copyOf(new int[][] { { 2 } }, 2);
        check(nestedPrimitives.getClass() == int[][].class && ((int[]) nestedPrimitives[0])[0] == 2);
        Object[] objects = Arrays.copyOf(original, 2, Object[].class);
        check(objects.getClass() == Object[].class);
        objects[0] = 12;
        CharSequence[] widened = Arrays.copyOfRange(original, 0, 4, CharSequence[].class);
        check(widened.getClass() == CharSequence[].class && widened[1] == original[1]);
        String[] narrowed = Arrays.copyOf(new Object[] { original[0], 12 }, 1, String[].class);
        check(narrowed[0] == original[0]);

        Object[] dynamic = (Object[]) Array.newInstance(Element.class, 1, 1, 1);
        Object[] dynamicCopy = Arrays.copyOf(dynamic, 3);
        check(dynamicCopy != dynamic && dynamicCopy.getClass() == dynamic.getClass());
        check(dynamicCopy[0] == dynamic[0] && dynamicCopy[2] == null);
        @SuppressWarnings("unchecked")
        Class<? extends Object[]> arrayClass = (Class<? extends Object[]>) dynamic.getClass();
        check(Arrays.copyOfRange(dynamic, 0, 2, arrayClass).getClass() == arrayClass);

        check(Arrays.copyOf(new boolean[] { true }, 2)[0]);
        check(!Arrays.copyOfRange(new boolean[] { true }, 1, 3)[0]);
        check(Arrays.copyOf(new byte[] { -1 }, 2)[0] == -1);
        check(Arrays.copyOfRange(new byte[] { -3, -5 }, 1, 3)[0] == -5);
        check(Arrays.copyOf(new char[] { '\uffff' }, 2)[0] == '\uffff');
        check(Arrays.copyOfRange(new char[] { 'x' }, 0, 2)[1] == 0);
        check(Arrays.copyOf(new short[] { -32 }, 2)[0] == -32);
        check(Arrays.copyOfRange(new short[] { -3 }, 1, 2)[0] == 0);
        check(Arrays.copyOf(new int[] { 5 }, 1)[0] == 5);
        check(Arrays.toString(Arrays.copyOfRange(new int[] { 1, 2 }, 1, 4)).equals("[2, 0, 0]"));
        check(Arrays.copyOf(new long[] { Long.MIN_VALUE }, 1)[0] == Long.MIN_VALUE);
        check(Arrays.copyOfRange(new long[] { Long.MAX_VALUE }, 0, 1)[0] == Long.MAX_VALUE);
        check(Float.floatToRawIntBits(Arrays.copyOf(new float[] { -0.0f }, 1)[0]) == 0x80000000);
        check(Float.isNaN(Arrays.copyOfRange(new float[] { Float.NaN }, 0, 1)[0]));
        check(Double.doubleToRawLongBits(Arrays.copyOf(new double[] { -0.0 }, 1)[0]) == Long.MIN_VALUE);
        check(Double.isInfinite(Arrays.copyOfRange(new double[] { Double.NEGATIVE_INFINITY }, 0, 1)[0]));

        expect(ArrayStoreException.class, () -> Arrays.copyOf(new Object[] { "x", 12 }, 3, String[].class));
        expect(ArrayIndexOutOfBoundsException.class, () -> Arrays.copyOfRange(original, -1, 2));
        expect(ArrayIndexOutOfBoundsException.class, () -> Arrays.copyOfRange(new int[1], 2, 2));
        expect(NullPointerException.class, () -> Arrays.copyOfRange((Object[]) null, 2, 1));
        expect(NullPointerException.class, () -> Arrays.copyOf(new Object[0], 0, null));
        expect(NegativeArraySizeException.class, () -> Arrays.copyOf(new short[0], -1));
        expect(IllegalArgumentException.class, () -> Arrays.copyOfRange(new int[0], 2, 1));
        // Extreme endpoints intentionally differ from OpenJDK. See OpenJdkArrayRangeProbe.
        System.out.println("array copies");
    }

    private static void expect(Class<? extends RuntimeException> type, Runnable action) {
        try {
            action.run();
            throw new AssertionError();
        } catch (RuntimeException failure) {
            if (failure.getClass() != type) throw failure;
        }
    }

    private static void check(boolean condition) {
        if (!condition) throw new AssertionError();
    }
}
