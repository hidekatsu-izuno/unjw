import jakarta.validation.*;
import java.lang.annotation.*;

public class ValidationDeclaredValidatorProbe {
    @Retention(RetentionPolicy.RUNTIME)
    @Target({ElementType.METHOD, ElementType.PARAMETER})
    @Constraint(validatedBy = {Any.class, Text.class})
    public @interface Check {
        String message() default "checked";
        Class<?>[] groups() default {};
        Class<? extends Payload>[] payload() default {};
    }
    static int any, text;
    public static class Any implements ConstraintValidator<Check, Object> {
        public boolean isValid(Object value, ConstraintValidatorContext ctx) { any++; return false; }
    }
    public static class Text implements ConstraintValidator<Check, CharSequence> {
        public boolean isValid(CharSequence value, ConstraintValidatorContext ctx) { text++; return false; }
    }
    public interface Parent<T> {
        @Check T convert(@Check T value);
    }
    public static class Child implements Parent<String> {
        @jakarta.validation.constraints.NotNull public String convert(String v) { throw new AssertionError(); }
    }
    public static class Repeated implements Parent<String> {
        @Check public String convert(String value) { throw new AssertionError(); }
    }
    public interface Bounded<T extends CharSequence> {
        @Check T convert(@Check T value);
    }
    public static class Name implements Bounded<String> {
        public String convert(String value) { throw new AssertionError(); }
    }
    public interface Exact { @Check String convert(@Check String value); }
    public static class Twice implements Exact {
        @Check public String convert(String value) { throw new AssertionError(); }
    }
    public static class Base {
        @Check public String convert(@Check String value) { throw new AssertionError(); }
    }
    public static class OverrideAgain extends Base {
        @Check public String convert(String value) { throw new AssertionError(); }
    }
    public static void main(String[] args) throws Exception {
        try (var factory = Validation.buildDefaultValidatorFactory()) {
            var checks = factory.getValidator().forExecutables();
            for (var bean : new Object[]{new Child(), new Name(), new Repeated(), new Twice(), new OverrideAgain()}) {
                var parent = bean instanceof OverrideAgain ? Base.class : bean instanceof Twice ? Exact.class
                        : bean instanceof Name ? Bounded.class : Parent.class;
                var param = bean instanceof Twice || bean instanceof OverrideAgain ? String.class
                        : bean instanceof Name ? CharSequence.class : Object.class;
                var info = factory.getValidator().getConstraintsForClass(bean.getClass());
                System.out.println("metadata/" + info.getConstraintsForMethod("convert", String.class)
                        .getReturnValueDescriptor().getConstraintDescriptors().size());
                if (parent.isInterface()) {
                    any = text = 0;
                    var rows = checks.validateReturnValue(bean, parent.getMethod("convert", param), "text", parent);
                    for (var row : rows)
                        System.out.println("implicit/" + any + "/" + text + "/" + row.getConstraintDescriptor().getGroups().size());
                }
                for (var m : new java.lang.reflect.Method[]{parent.getMethod("convert", param),
                        bean.getClass().getMethod("convert", String.class)}) {
                    any = text = 0;
                    System.out.println(checks.validateParameters(bean, m, new Object[]{"text"}).size()
                            + " parameter " + any + "/" + text);
                    any = text = 0;
                    System.out.println(checks.validateReturnValue(bean, m, "text").size()
                            + " return " + any + "/" + text);
                }
            }
        }
    }
}
