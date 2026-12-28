import jakarta.validation.*;
import jakarta.validation.valueextraction.*;
import java.lang.annotation.*;
import java.util.*;

public class ValidationGenericUnwrapProbe {
    @Retention(RetentionPolicy.RUNTIME)
    @Target({ElementType.FIELD, ElementType.METHOD, ElementType.PARAMETER, ElementType.TYPE_USE})
    @Constraint(validatedBy={Any.class, Text.class})
    public @interface Check {
        String message() default "check";
        Class<?>[] groups() default {};
        Class<? extends Payload>[] payload() default {};
    }
    public static class Any implements ConstraintValidator<Check,Object> {
        public boolean isValid(Object value, ConstraintValidatorContext c) { return true; }
    }
    public static class Text implements ConstraintValidator<Check,CharSequence> {
        public boolean isValid(CharSequence value, ConstraintValidatorContext c) { return false; }
    }
    static class Pair<A,B> {
        final B second;
        Pair(B second) { this.second = second; }
    }
    static class Swap<X,Y> extends Pair<Y,X> {
        Swap(X value) { super(value); }
    }
    static class Deep<P,Q> extends Swap<P,Q> {
        Deep(P value) { super(value); }
    }
    @Check Deep<String,Object> inherited = new Deep<>("inherited");
    @Check Deep<Object,String> inheritedObject = new Deep<>("ignored");
    Deep<@Check String,Object> byArgument = new Deep<>("argument");
    interface Source<T> { T read(); }
    interface Middle<T> extends Source<T> {}
    static class SourceImpl<A,B> implements Middle<B> {
        final B value;
        SourceImpl(B value) { this.value = value; }
        public B read() { return value; }
    }
    @UnwrapByDefault
    public static class FromSource implements ValueExtractor<Source<@ExtractedValue ?>> {
        public void extractValues(Source<?> value, ValueReceiver receiver) {
            receiver.value(null, value.read());
        }
    }
    @Check SourceImpl<Object,String> fromInterface = new SourceImpl<>("interface");
    SourceImpl<Object,@Check String> typedInterface = new SourceImpl<>("type");
    @UnwrapByDefault
    public static class Second implements ValueExtractor<Pair<?, @ExtractedValue ?>> {
        public void extractValues(Pair<?,?> pair, ValueReceiver receiver) {
            receiver.value(null, pair.second);
        }
    }
    @Check Pair<Integer,String> pair = new Pair<>("second");
    @Check Pair<String,Object> other = new Pair<>("ignored");
    List<@Check(payload=Unwrapping.Unwrap.class) Optional<String>> nested = List.of(Optional.of("nested"));
    @Check(payload=Unwrapping.Unwrap.class) Optional<String> text = Optional.of("abc");
    @Check(payload=Unwrapping.Unwrap.class) Optional<String> empty = Optional.empty();
    @Check(payload=Unwrapping.Unwrap.class) Optional<Object> erased = Optional.of("abc");
    @Check(payload=Unwrapping.Unwrap.class) List<String> items = List.of("abc");
    @Check(payload=Unwrapping.Unwrap.class) public Optional<String> getTitle() { return text; }

    @Check(payload=Unwrapping.Unwrap.class)
    public Optional<String> echo(@Check(payload=Unwrapping.Unwrap.class) Optional<String> input) {
        throw new AssertionError();
    }

    public static void main(String[] args) throws Exception {
        try (ValidatorFactory factory = Validation.buildDefaultValidatorFactory()) {
            var bean = new ValidationGenericUnwrapProbe();
            var validator = factory.getValidator();
            var errors = validator.validate(bean);
            List<String> rows = new ArrayList<>();
            for (var e : errors) rows.add(e.getPropertyPath()+"="+e.getInvalidValue());
            Collections.sort(rows);
            System.out.println(rows);
            var method = ValidationGenericUnwrapProbe.class.getMethod("echo", Optional.class);
            var ev = validator.forExecutables();
            System.out.println(ev.validateParameters(bean, method, new Object[]{bean.text}).size());
            System.out.println(ev.validateReturnValue(bean, method, bean.empty).size());
        }
    }
}
