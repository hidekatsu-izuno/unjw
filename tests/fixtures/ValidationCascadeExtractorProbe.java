import jakarta.validation.*;
import jakarta.validation.constraints.NotNull;
import jakarta.validation.valueextraction.*;
import java.util.*;

public class ValidationCascadeExtractorProbe {
    static class Box<T> {
        @NotNull String wrapper;
        T content;
        Box(T value) {content = value;}
    }
    static class Child { @NotNull String name; }
    public static class Reader implements ValueExtractor<Box<@ExtractedValue ?>> {
        static int calls;
        public void extractValues(Box<?> box, ValueReceiver out) {
            calls++;
            out.indexedValue("item", 2, box.content);
        }
    }
    static class Single {
        @NotNull String wrapper;
        Child child = new Child();
    }
    public static class SingleReader implements ValueExtractor<@ExtractedValue(type=Child.class) Single> {
        public void extractValues(Single value, ValueReceiver out) {
            Reader.calls++;
            out.value(null, value.child);
        }
    }
    static class SingleForm {
        @Valid Single single = new Single();
    }
    static class Legacy {
        @Valid Box<Child> field = new Box<>(new Child());
        @Valid Box<Child> empty = new Box<>(null);
        @Valid Box<Child> absent;
    }
    static class Typed {
        Box<@Valid Child> field = new Box<>(new Child());
    }
    static class Both {
        @Valid Box<@Valid Child> field = new Box<>(new Child());
    }
    static class SubBox<T> extends Box<T> {
        SubBox(T value) { super(value); }
    }
    static class Inherited {
        @Valid SubBox<Child> legacy = new SubBox<>(new Child());
        SubBox<@Valid Child> typed = new SubBox<>(new Child());
        @Valid SubBox<@Valid Child> both = new SubBox<>(new Child());
    }
    static void show(Validator v, Object form) {
        Reader.calls=0;
        var paths = new ArrayList<String>();
        try {
            for (var failure : v.validate(form)) paths.add(failure.getPropertyPath().toString());
        } catch (ValidationException error) { paths.add(error.getClass().getSimpleName()); }
        Collections.sort(paths);
        System.out.println(paths + "/" + Reader.calls);
    }
    public @Valid Box<Child> submit(@Valid Box<Child> item) { return item; }

    static void executable(Validator validator) throws Exception {
        var method = ValidationCascadeExtractorProbe.class.getMethod("submit", Box.class);
        var bean = new ValidationCascadeExtractorProbe();
        var box = new Box<>(new Child());
        var executable = validator.forExecutables();
        var paths = new ArrayList<String>();
        Reader.calls = 0;
        for (var failure : executable.validateParameters(bean, method, new Object[]{box}))
            paths.add(failure.getPropertyPath().toString());
        for (var failure : executable.validateReturnValue(bean, method, box))
            paths.add(failure.getPropertyPath().toString());
        Collections.sort(paths);
        System.out.println(paths + "/" + Reader.calls);
    }
    public static void main(String[] args) throws Exception {
        try (var xml = Validation.buildDefaultValidatorFactory();
             var plain = Validation.byDefaultProvider().configure().ignoreXmlConfiguration().buildValidatorFactory();
             var configured = Validation.byDefaultProvider().configure().ignoreXmlConfiguration()
                   .addValueExtractor(new Reader()).buildValidatorFactory()) {
            Validator first = plain.getValidator();
            show(first, new SingleForm());
            show(plain.usingContext().addValueExtractor(new SingleReader()).getValidator(), new SingleForm());
            for (Validator v : List.of(first, xml.getValidator(), configured.getValidator(),
                    plain.usingContext().addValueExtractor(new Reader()).getValidator(), first)) {
                show(v, new Legacy());
                show(v, new Both());
                show(v, new Typed());
                show(v, new Inherited());
                executable(v);
            }
        }
    }
}
