import jakarta.validation.*;
import jakarta.validation.constraints.NotNull;
import jakarta.validation.valueextraction.*;
import java.util.*;

public class ValidationStandardExtractorProbe {
    static class Child { @NotNull String name; }
    static class Items<T> extends ArrayList<T> {}
    public static class ItemReader implements ValueExtractor<Items<@ExtractedValue ?>> {
        public void extractValues(Items<?> value, ValueReceiver out) {
            out.indexedValue("item", 7, value.get(0));
        }
    }
    public static class ListReader implements ValueExtractor<List<@ExtractedValue ?>> {
        public void extractValues(List<?> value, ValueReceiver out) {
            out.indexedValue("custom", 5, value.get(0));
        }
    }
    public static class KeyReader implements ValueExtractor<Map<@ExtractedValue ?,?>> {
        public void extractValues(Map<?,?> value, ValueReceiver out) {
            out.keyedValue("key", "id", value.keySet().iterator().next());
        }
    }
    public static class OptionalReader implements ValueExtractor<Optional<@ExtractedValue ?>> {
        public void extractValues(Optional<?> value, ValueReceiver out) {
            out.value("custom", value.orElse(null));
        }
    }
    static class Plain {
        List<@Valid Child> children = List.of(new Child());
        List<@NotNull String> names = Arrays.asList((String)null);
        List<List<@NotNull String>> matrix = List.of(names);
    }
    static class Mixed {
        List<List<@Valid Child>> groups;
        Mixed() {
            var items = new Items<Child>();
            items.add(new Child());
            groups = List.of(items, List.of(new Child()));
        }
    }
    static class Keys {
        Map<@NotNull String, @NotNull String> values = Collections.singletonMap(null,null);
    }
    static class Maybe {
        Optional<@NotNull String> absent = Optional.empty();
        Optional<@Valid Child> present = Optional.of(new Child());
    }
    static void show(Validator v, Object bean) {
        var paths = new ArrayList<String>();
        for (var violation : v.validate(bean)) paths.add(violation.getPropertyPath().toString());
        Collections.sort(paths);
        System.out.println(bean.getClass().getSimpleName() + paths);
    }
    public static void main(String[] args) {
        try (var factory = Validation.buildDefaultValidatorFactory()) {
            var plain = factory.getValidator();
            var subtype = factory.usingContext().addValueExtractor(new ItemReader()).getValidator();
            var overrides = factory.usingContext().addValueExtractor(new ListReader())
                .addValueExtractor(new KeyReader()).addValueExtractor(new OptionalReader()).getValidator();
            var both = factory.usingContext().addValueExtractor(new ListReader())
                .addValueExtractor(new ItemReader()).getValidator();
            for (var v : List.of(plain, subtype, overrides, both, plain)) {
                show(v, new Plain());
                show(v, new Mixed());
                show(v, new Keys());
                show(v, new Maybe());
            }
        }
    }
}
