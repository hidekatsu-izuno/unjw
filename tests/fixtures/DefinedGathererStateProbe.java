import java.util.stream.Gatherer;

public final class DefinedGathererStateProbe extends ClassLoader {
    public static final class Reader {
        public static Object[] values() {
            Gatherer.Integrator<Void, Integer, Integer> step = (state, item, out) -> out.push(item);
            return new Object[] { Gatherer.defaultInitializer(), Gatherer.defaultCombiner(),
                    Gatherer.defaultFinisher(), Gatherer.of(step).combiner() };
        }
    }

    private Object[] read() throws Exception {
        try (var input = getResourceAsStream("Reader.bin")) {
            byte[] bytes = input.readAllBytes();
            Class<?> reader = defineClass("DefinedGathererStateProbe$Reader", bytes, 0, bytes.length);
            return (Object[]) reader.getMethod("values").invoke(null);
        }
    }

    public static void main(String[] args) throws Exception {
        Object[] first = new DefinedGathererStateProbe().read();
        Gatherer.Integrator<Void, Integer, Integer> step = (state, item, out) -> out.push(item);
        Object[] main = { Gatherer.defaultInitializer(), Gatherer.defaultCombiner(),
                Gatherer.defaultFinisher(), Gatherer.of(step).combiner() };
        Object[] last = new DefinedGathererStateProbe().read();
        for (int i = 0; i < main.length; ++i) {
            if (main[i] == null || first[i] == null || last[i] == null) throw new AssertionError(i);
            System.out.println(i + " " + (main[i] == first[i]) + " " + (main[i] == last[i]));
        }
    }
}
