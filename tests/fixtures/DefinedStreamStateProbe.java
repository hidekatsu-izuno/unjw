import java.util.List;
import java.util.stream.Stream;

public class DefinedStreamStateProbe extends ClassLoader {
    public static class Reader {
        public static long sum(Stream<Integer> values) {
            return values.mapToLong(Integer::longValue).sum();
        }

        public static List<Integer> copy(List<Integer> values) {
            return values.stream().toList();
        }

        public static Stream<Integer> source() {
            return Stream.concat(Stream.of(7, 8), java.util.Arrays.asList(9).stream());
        }
    }

    private Class<?> loadReader() throws Exception {
        try (var input = getResourceAsStream("Reader.bin")) {
            byte[] bytes = input.readAllBytes();
            return defineClass("DefinedStreamStateProbe$Reader", bytes, 0, bytes.length);
        }
    }

    public static void main(String[] args) throws Exception {
        var reader = new DefinedStreamStateProbe().loadReader();
        var source = reader.getMethod("source");
        System.out.println(reader.getMethod("copy", List.class).invoke(null, List.of(4, 5, 6)));
        System.out.println(reader.getMethod("sum", Stream.class).invoke(null, Stream.of(1, 2, 3)));
        System.out.println(((Stream<?>) source.invoke(null)).toList());
        System.out.println(((Stream<?>) source.invoke(null)).mapToLong(v -> (Integer) v).sum());
    }
}
