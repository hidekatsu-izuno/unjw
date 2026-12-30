package example;

import jakarta.validation.*;
import java.io.ByteArrayInputStream;
import java.lang.annotation.Retention;
import java.lang.annotation.RetentionPolicy;
import java.nio.charset.StandardCharsets;

public class ValidationMappingValidatorChoiceProbe {
    @Retention(RetentionPolicy.RUNTIME)
    @Constraint(validatedBy = Original.class)
    public @interface Rule {
        String message() default "rule";
        Class<?>[] groups() default {};
        Class<? extends Payload>[] payload() default {};
    }

    public static class Original implements ConstraintValidator<Rule, Object> {
        public boolean isValid(Object value, ConstraintValidatorContext context) { return false; }
    }
    public static class Accept implements ConstraintValidator<Rule, String> {
        public boolean isValid(String value, ConstraintValidatorContext context) { return true; }
    }
    public static class Reject implements ConstraintValidator<Rule, String> {
        public boolean isValid(String value, ConstraintValidatorContext context) { return false; }
    }
    @Retention(RetentionPolicy.RUNTIME)
    @Constraint(validatedBy = {})
    public @interface Second {
        String message() default "second";
        Class<?>[] groups() default {};
        Class<? extends Payload>[] payload() default {};
    }
    public abstract static class Base<A extends java.lang.annotation.Annotation>
            implements ConstraintValidator<A, String> {}
    public static class CheckSecond extends Base<Second> {
        public boolean isValid(String value, ConstraintValidatorContext context) { return true; }
    }
    static class SecondInput { @Second String value = "value"; }
    static class Input { @Rule String value = "value"; }

    static Class<?> choice(boolean accept) {
        return accept ? Accept.class : Reject.class;
    }

    static ValidatorFactory factory(boolean accept, boolean include) {
        String xml = """
                <v:constraint-mappings xmlns:v="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
                  <v:constraint-definition annotation="example.ValidationMappingValidatorChoiceProbe$Rule">
                    <v:validated-by include-existing-validators="%s">
                      <v:value>%s</v:value>
                    </v:validated-by>
                  </v:constraint-definition>
                </v:constraint-mappings>
                """.formatted(include, choice(accept).getName());
        return Validation.byDefaultProvider().configure().addMapping(
                new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8))).buildValidatorFactory();
    }

    static ValidatorFactory typed(boolean other, boolean include) {
        Class<?> annotation = other ? Second.class : Rule.class;
        Class<?> validator = other ? CheckSecond.class : Reject.class;
        String xml = """
                <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
                  <constraint-definition annotation="%s">
                    <validated-by include-existing-validators="%b"><value>%s</value></validated-by>
                  </constraint-definition>
                </constraint-mappings>
                """.formatted(annotation.getName(), include, validator.getName());
        return Validation.byDefaultProvider().configure().addMapping(
                new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8))).buildValidatorFactory();
    }

    static ValidatorFactory single(boolean pass) {
        Class<?> validator = pass ? Accept.class : Reject.class;
        String xml = "<constraint-mappings xmlns='https://jakarta.ee/xml/ns/validation/mapping' version='3.1'>"
                + "<constraint-definition annotation='example.ValidationMappingValidatorChoiceProbe$Rule'>"
                + "<validated-by include-existing-validators='false'><value>" + validator.getName()
                + "</value></validated-by></constraint-definition></constraint-mappings>";
        return Validation.byDefaultProvider().configure().addMapping(
                new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8))).buildValidatorFactory();
    }

    @Retention(RetentionPolicy.RUNTIME)
    @Constraint(validatedBy = {})
    public @interface Additional {
        String message() default "additional";
        Class<?>[] groups() default {};
        Class<? extends Payload>[] payload() default {};
    }
    public static class Yes extends Base<Additional> {
        public boolean isValid(String value, ConstraintValidatorContext context) { return true; }
    }
    public static class No extends Base<Additional> {
        public boolean isValid(String value, ConstraintValidatorContext context) { return false; }
    }
    static class Combined { @Rule @Additional String value = "value"; }

    static ValidatorFactory combined(boolean first, boolean second) {
        Class<?> other = second ? Yes.class : No.class;
        String xml = """
                <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
                  <constraint-definition annotation="example.ValidationMappingValidatorChoiceProbe$Rule">
                    <validated-by include-existing-validators="false"><value>%s</value></validated-by>
                  </constraint-definition>
                  <constraint-definition annotation="example.ValidationMappingValidatorChoiceProbe$Additional">
                    <validated-by><value>%s</value></validated-by>
                  </constraint-definition>
                </constraint-mappings>
                """.formatted(choice(first).getName(), other.getName());
        return Validation.byDefaultProvider().configure().addMapping(
                new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8))).buildValidatorFactory();
    }

    public static void main(String[] args) {
        try (var original = Validation.buildDefaultValidatorFactory();
             var accept = factory(true, false);
             var reject = factory(false, false);
             var both = factory(true, true);
             var bothReject = factory(false, true)) {
            for (var f : new ValidatorFactory[]{original, accept, reject, both, bothReject, accept, original}) {
                var v = f.getValidator();
                var d = v.getConstraintsForClass(Input.class).getConstraintsForProperty("value")
                        .getConstraintDescriptors().iterator().next();
                var validators = d.getConstraintValidatorClasses();
                System.out.println(v.validate(new Input()).size() + "/" + validators.size() + "/"
                        + validators.contains(Original.class) + "/" + validators.contains(Accept.class)
                        + "/" + validators.contains(Reject.class));
            }
        }
        try (var second = typed(true, false); var both = typed(false, true);
             var accept = single(true); var reject = single(false)) {
            System.out.println("second/" + second.getValidator().validate(new SecondInput()).size());
            System.out.println("typed/" + both.getValidator().validate(new Input()).size());
            System.out.println("single/" + accept.getValidator().validate(new Input()).size()
                    + "/" + reject.getValidator().validate(new Input()).size());
        }
        for (boolean first : new boolean[]{true, false}) {
            for (boolean second : new boolean[]{true, false}) {
                try (var f = combined(first, second)) {
                    var failures = f.getValidator().validate(new Combined());
                    System.out.println("combined/" + failures.size() + "/"
                            + (failures.size() == 1 ? failures.iterator().next().getMessage() : "-"));
                }
            }
        }
    }
}
