import jakarta.validation.*;
import jakarta.validation.constraints.NotNull;
import jakarta.validation.valueextraction.*;
import java.util.*;

public class ValidationUnwrapSelectionProbe {
    static class Box<T> { T item; }
    static class Sub<T> extends Box<T> {}
    static class Pair<A,B> {}
    static String calls;
    @UnwrapByDefault
    public static class Auto implements ValueExtractor<Box<@ExtractedValue ?>> {
        public void extractValues(Box<?> value, ValueReceiver out) {
            calls += "A";
            out.value(null, value.item);
        }
    }
    public static class Manual implements ValueExtractor<Box<@ExtractedValue ?>> {
        public void extractValues(Box<?> value, ValueReceiver out) {
            calls += "M";
            out.value(null, value.item);
        }
    }
    public static class Specific implements ValueExtractor<Sub<@ExtractedValue ?>> {
        public void extractValues(Sub<?> value, ValueReceiver out) {
            calls += "S";
            out.value(null, value.item);
        }
    }
    public static class First implements ValueExtractor<Pair<@ExtractedValue ?,?>> {
        public void extractValues(Pair<?,?> value, ValueReceiver out) {
            calls += "F";
            out.value("first", null);
        }
    }
    public static class Last implements ValueExtractor<Pair<?,@ExtractedValue ?>> {
        public void extractValues(Pair<?,?> value, ValueReceiver out) {
            calls += "L";
            out.value("last", null);
        }
    }
    public static class CustomList implements ValueExtractor<List<@ExtractedValue ?>> {
        public void extractValues(List<?> value, ValueReceiver out) {
            calls += "C";
            out.indexedValue("custom", 3, null);
        }
    }
    static class Direct { @NotNull Box<String> box = new Box<>(); }
    static class Explicit { @NotNull(payload=Unwrapping.Unwrap.class) Box<String> box = new Box<>(); }
    static class Skip { @NotNull(payload=Unwrapping.Skip.class) Box<String> box = new Box<>(); }
    static class Child { @NotNull Sub<String> box = new Sub<>(); }
    static class ChildExplicit { @NotNull(payload=Unwrapping.Unwrap.class) Sub<String> box = new Sub<>(); }
    static class Two { @NotNull(payload=Unwrapping.Unwrap.class) Pair<Integer,String> pair = new Pair<>(); }
    static class Standard { @NotNull(payload=Unwrapping.Unwrap.class) List<String> list = Collections.singletonList(null); }
    static void show(Validator v, Object bean) {
        calls = "";
        var paths = new ArrayList<String>();
        try {
            for (var e : v.validate(bean)) paths.add(e.getPropertyPath().toString());
        } catch (ValidationException e) { paths.add(e.getClass().getSimpleName()); }
        Collections.sort(paths);
        System.out.println(bean.getClass().getSimpleName() + paths + "/" + calls);
    }
    public static void main(String[] args) {
        try (var f = Validation.buildDefaultValidatorFactory()) {
            var plain = f.getValidator();
            var auto = f.usingContext().addValueExtractor(new Auto()).getValidator();
            var manual = f.usingContext().addValueExtractor(new Manual()).getValidator();
            var both = f.usingContext().addValueExtractor(new Auto()).addValueExtractor(new Specific()).getValidator();
            for (var v : List.of(plain,auto,manual,both,auto)) {
                show(v,new Direct());
                show(v,new Explicit());
                show(v,new Skip());
                show(v,new Child());
                show(v,new ChildExplicit());
            }
            show(plain, new Two());
            show(f.usingContext().addValueExtractor(new First()).getValidator(), new Two());
            show(f.usingContext().addValueExtractor(new Last()).getValidator(), new Two());
            show(f.usingContext().addValueExtractor(new First()).addValueExtractor(new Last()).getValidator(), new Two());
            show(plain, new Standard());
            show(f.usingContext().addValueExtractor(new CustomList()).getValidator(), new Standard());
        }
    }
}
