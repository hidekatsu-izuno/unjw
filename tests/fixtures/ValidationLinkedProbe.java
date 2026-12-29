import jakarta.validation.*;
import java.lang.annotation.*;
import java.util.*;

public class ValidationLinkedProbe {
    interface Extra {}
    @Retention(RetentionPolicy.RUNTIME)
    @Target({ElementType.FIELD, ElementType.TYPE_USE, ElementType.METHOD})
    @Constraint(validatedBy = {Generic.class, PrefixCheck.class})
    public @interface Prefix {
        String value() default "A";
        String alias() default "{value}";
        String message() default "expected {value}";
        Class<?>[] groups() default {};
        Class<? extends Payload>[] payload() default {};
    }
    public static class Generic implements ConstraintValidator<Prefix,Object> {
        public boolean isValid(Object value, ConstraintValidatorContext context) {
            return value == null;
        }
    }
    public static class PrefixCheck implements ConstraintValidator<Prefix,String> {
        String prefix;
        public void initialize(Prefix rule) { prefix = rule.value(); }
        public boolean isValid(String value, ConstraintValidatorContext context) {
            if (context.getClockProvider().getClock() == null) throw new AssertionError("clock");
            if (value == null || value.startsWith(prefix)) return true;
            if (value.isEmpty()) {
                context.disableDefaultConstraintViolation();
                context.buildConstraintViolationWithTemplate("empty").addConstraintViolation();
                context.buildConstraintViolationWithTemplate("missing prefix").addConstraintViolation();
            }
            if (value.equals("custom")) {
                context.buildConstraintViolationWithTemplate(value + " expected {value} or {value} {unknown}").addConstraintViolation();
            }
            if (value.equals("tokens")) {
                context.disableDefaultConstraintViolation();
                context.buildConstraintViolationWithTemplate(
                    value + " {alias} {value} \\{value\\} ${validatedValue}").addConstraintViolation();
                context.buildConstraintViolationWithTemplate(
                    value + " {value} {unfinished").addConstraintViolation();
            }
            if (value.equals("off")) context.disableDefaultConstraintViolation();
            if (!context.getDefaultConstraintMessageTemplate().equals("expected {value}"))
                throw new AssertionError("template");
            return false;
        }
    }
    static class Form {
        @Prefix("Z") String name = "wrong";
        @Prefix Object other = "A";
        List<@Prefix String> codes = Arrays.asList("AB", "", null, "B");
        @Prefix(value="X",groups=Extra.class) public String getExtra() { return "other"; }
    }
    static void show(Set<ConstraintViolation<Form>> violations) {
        List<String> rows = new ArrayList<>();
        for (ConstraintViolation<Form> v : violations)
            rows.add(v.getPropertyPath() + " " + v.getMessageTemplate() + " " + v.getMessage());
        Collections.sort(rows);
        System.out.println(rows);
    }
    public static void main(String[] args) {
        try (ValidatorFactory factory = Validation.buildDefaultValidatorFactory()) {
            if (factory.getClockProvider().getClock() == null) throw new AssertionError("factory clock");
            Validator validator = factory.getValidator();
            Form f = new Form();
            show(validator.validate(f));
            show(validator.validate(f, Extra.class));
            for (String text : new String[]{"", "custom", "tokens", "Zorro", "again", null})
                show(validator.validateValue(Form.class, "name", text));
            try { validator.validateValue(Form.class, "name", "off"); }
            catch (ValidationException ex) { System.out.println("no messages"); }
        }
    }
}
