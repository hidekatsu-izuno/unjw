public final class AffineRangeProbe {
    private static int affine(int count, int scale, int offset, int seed) {
        int total = seed;
        for (int i = 0; i < count; i++) total += (i - offset) * scale + i;
        return total;
    }

    private static int subtract(int count, int shift, int seed) {
        int total = seed;
        for (int i = 0; i < count; i++) total -= (3 - i) << shift;
        return total;
    }

    private static int constant(int count, int factor) {
        int total = 7;
        for (int i = 0; i < count; i++) total += factor;
        return total;
    }

    private static int quadratic(int count, int seed) {
        int total = seed;
        for (int i = 0; i < count; i++) total += (i + 1) * (i - 5);
        return total;
    }

    private static int variableShift(int count, int factor) {
        int total = 0;
        for (int i = 0; i < count; i++) total += factor << i;
        return total;
    }

    public static void main(String[] args) {
        for (int n : new int[] {Integer.MIN_VALUE, -1, 0, 1, 2, 3, 65536, 65538, 524289}) {
            for (int factor : new int[] {Integer.MIN_VALUE, -37, 0, 3, 32, Integer.MAX_VALUE}) {
                System.out.println(affine(n, factor, -17, 0x71234567));
                System.out.println(subtract(n, factor, -9));
                System.out.println(constant(n, factor));
                System.out.println(quadratic(n, factor));
                System.out.println(variableShift(n, factor));
            }
        }
        System.out.println(affine(Integer.MAX_VALUE, 123456789, -42, 17));
    }
}
