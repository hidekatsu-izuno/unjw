import jakarta.validation.*;
import jakarta.validation.constraints.NotNull;
import jakarta.validation.valueextraction.*;
import java.util.*;

public class ValidationRuntimeExtractorProbe {
    static class Child { @NotNull String name; }
    static class Box<T> {
        T item;
        Box(T item) { this.item = item; }
    }
    static class Special<A,B> extends Box<B> {
        Special(B item) { super(item); }
    }
    static class Deep<T> extends Special<String,T> {
        Deep(T item) { super(item); }
    }
    static String calls;
    public static class BaseReader implements ValueExtractor<Box<@ExtractedValue ?>> {
        public void extractValues(Box<?> box, ValueReceiver out) {
            calls += "B";
            out.indexedValue("base", 1, box.item);
        }
    }
    public static class SpecialReader implements ValueExtractor<Special<?,@ExtractedValue ?>> {
        public void extractValues(Special<?,?> box, ValueReceiver out) {
            calls += "S";
            out.indexedValue("special", 2, box.item);
        }
    }
    static class Typed { Box<@Valid Child> box = new Deep<>(new Child()); }
    static class Legacy { @Valid Box<Child> box = new Deep<>(new Child()); }
    static class Both { @Valid Box<@Valid Child> box = new Deep<>(new Child()); }
    static class Direct { Special<String,@Valid Child> box = new Deep<>(new Child()); }
    static class Ordinary { Box<@Valid Child> box = new Box<>(new Child()); }
    static class Element { Box<@NotNull Child> box = new Deep<>(null); }
    static class Nested { List<Box<@Valid Child>> boxes = List.of(new Box<>(new Child()),new Deep<>(new Child())); }

    static void show(Validator validator, Object form) {
        calls = "";
        var paths = new ArrayList<String>();
        try {
            for (var failure : validator.validate(form)) paths.add(failure.getPropertyPath().toString());
        } catch (ValidationException ex) { paths.add(ex.getClass().getSimpleName()); }
        Collections.sort(paths);
        System.out.println(form.getClass().getSimpleName() + paths + "/" + calls);
    }
    // Jakarta Validation 3.1 section 5.7.5.3 requires this specific exception.
    // Hibernate Validator 9.1.6.Final throws a plain ValidationException here.
    static void missing(Validator validator, Object bean) {
        calls = "";
        try {
            validator.validate(bean);
            throw new AssertionError("missing extractor accepted");
        } catch (ConstraintDeclarationException expected) {
            if (!calls.isEmpty()) throw new AssertionError(calls);
        }
    }
    public static void main(String[] args) {
        try (var factory = Validation.buildDefaultValidatorFactory()) {
            var base = factory.usingContext().addValueExtractor(new BaseReader()).getValidator();
            var both = factory.usingContext().addValueExtractor(new BaseReader()).addValueExtractor(new SpecialReader()).getValidator();
            var sub = factory.usingContext().addValueExtractor(new SpecialReader()).getValidator();
            if (args.length > 0 && args[0].equals("spec")) {
                missing(sub, new Ordinary());
                missing(sub, new Nested());
                return;
            }
            // Pass "trace" to compare the provider-specific legacy and error cases.
            boolean trace = args.length > 0;
            for (var v : List.of(base, both, sub, base)) {
                show(v,new Typed());
                if (v != sub || trace) {
                    show(v,new Legacy());
                    show(v,new Both());
                }
                show(v,new Direct());
                if (v != sub || trace) show(v,new Ordinary());
                show(v,new Element());
                if (v != sub || trace) show(v,new Nested());
            }
        }
    }
}
