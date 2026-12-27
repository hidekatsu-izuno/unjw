public class MemberArrayProbe {
    static int initializations;
    static class Member {
        static { initializations++; }
    }

    static Object[] allocate(int length) {
        return new Member[length];
    }

    public static void main(String[] args) {
        Object[] previous = null;
        for (int n : new int[] {-1, 2, 2, -2, 1}) {
            try {
                Object[] array = allocate(n);
                if (array == previous || array.length != n || array[0] != null
                        || array.getClass() != Member[].class
                        || array.clone().getClass().getComponentType() != Member.class) {
                    throw new AssertionError();
                }
                previous = array;
                try {
                    array[0] = new Object();
                    throw new AssertionError();
                } catch (ArrayStoreException expected) {
                    System.out.println(n);
                }
            } catch (NegativeArraySizeException expected) {
                System.out.println("negative");
            }
        }
        System.out.println(initializations);
        previous[0] = new Member();
        System.out.println(initializations);
    }
}
