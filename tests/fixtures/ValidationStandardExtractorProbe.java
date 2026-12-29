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
    static class Reordered<A,B> extends ArrayList<B> {}
    static class ReorderedSet<A,B> extends HashSet<B> {}
    static class Fixed<A> extends Reordered<A,String> {}
    static class Irrelevant {
        Reordered<@NotNull Integer,String> notAnElement = new Reordered<>();
    }
    static class Sequences {
        ReorderedSet<Integer,@NotNull String> set = new ReorderedSet<>();
        @Valid Reordered<Integer,Child> children = new Reordered<>();
        @Valid ReorderedSet<Integer,Child> members = new ReorderedSet<>();
        @jakarta.validation.constraints.NotBlank(payload=Unwrapping.Unwrap.class)
        Reordered<Integer,String> unwrapped = new Reordered<>();
        @jakarta.validation.constraints.NotBlank(payload=Unwrapping.Unwrap.class)
        Fixed<Integer> fixed = new Fixed<>();
        Sequences() {
            set.add(null);
            children.add(new Child());
            members.add(new Child());
            unwrapped.add("");
            fixed.add("");
        }
    }
    static class Projected {
        ArrayList<@NotNull String> list = new ArrayList<>();
        Items<@NotNull String> items = new Items<>();
        Reordered<Integer, @NotNull String> reordered = new Reordered<>();
        Projected() {
            list.add(null);
            items.add(null);
            reordered.add(null);
        }
    }
    static class Reversed<V,K> extends HashMap<K,V> {}
    static class KeysOf<T> extends Reversed<String,T> {}
    static class ReversedFields {
        Reversed<@NotNull String,String> values = new Reversed<>();
        Reversed<String,@NotNull String> keys = new Reversed<>();
        KeysOf<@NotNull String> inherited = new KeysOf<>();
        @Valid Reversed<Child,String> children = new Reversed<>();
        ReversedFields() {
            values.put("v", null);
            keys.put(null, "k");
            inherited.put(null, "i");
            children.put("child", new Child());
        }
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
    static void positions(Validator validator, Object bean) {
        var rows = new ArrayList<String>();
        for (var violation : validator.validate(bean)) {
            String property = null;
            for (var node : violation.getPropertyPath()) {
                if (node.getKind() == ElementKind.PROPERTY) property = node.getName();
                if (node.getKind() == ElementKind.CONTAINER_ELEMENT) {
                    var element = node.as(Path.ContainerElementNode.class);
                    rows.add(property + "/" + element.getContainerClass().getSimpleName()
                        + "/" + element.getTypeArgumentIndex());
                }
            }
        }
        Collections.sort(rows);
        System.out.println(rows);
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
            positions(plain, new Projected());
            positions(plain, new ReversedFields());
            show(plain, new Sequences());
            try {
                show(plain, new Irrelevant());
                throw new AssertionError("unrelated type parameter accepted");
            } catch (ConstraintDeclarationException expected) {
                System.out.println("unrelated type parameter rejected");
            }
            var subtype = factory.usingContext().addValueExtractor(new ItemReader()).getValidator();
            var overrides = factory.usingContext().addValueExtractor(new ListReader())
                .addValueExtractor(new KeyReader()).addValueExtractor(new OptionalReader()).getValidator();
            var both = factory.usingContext().addValueExtractor(new ListReader())
                .addValueExtractor(new ItemReader()).getValidator();
            for (var v : List.of(plain, subtype, overrides, both, plain)) {
                show(v, new Plain());
                show(v, new Projected());
                show(v, new ReversedFields());
                show(v, new Mixed());
                show(v, new Keys());
                show(v, new Maybe());
            }
        }
    }
}
