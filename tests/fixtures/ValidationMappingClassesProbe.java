package example;

import jakarta.validation.*;
import java.io.ByteArrayInputStream;
import java.lang.annotation.*;
import java.nio.charset.StandardCharsets;
import java.util.Arrays;

public class ValidationMappingClassesProbe {
    static boolean initialized;
    public static class Lazy { static { initialized = true; } }
    public static class Row { String text = "x"; }

    @Retention(RetentionPolicy.RUNTIME)
    @Target(ElementType.FIELD)
    @Constraint(validatedBy = Check.class)
    public @interface Rule {
        String message() default "{type}/{types}";
        Class<?>[] groups() default {};
        Class<? extends Payload>[] payload() default {};
        Class<?> type();
        Class<?>[] types();
    }

    public static class Check implements ConstraintValidator<Rule, String> {
        private Rule rule;
        public void initialize(Rule rule) { this.rule = rule; }
        public boolean isValid(String value, ConstraintValidatorContext context) {
            Class<?>[] types = rule.types();
            return rule.type() == Lazy.class && types.length == 3
                    && types[0] == String.class && types[1] == Lazy.class && types[2] == String.class;
        }
    }

    static ValidatorFactory factory(String type, String second) {
        String xml = """
            <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <default-package>example</default-package>
              <bean class="ValidationMappingClassesProbe$Row">
                <field name="text">
                  <constraint annotation="ValidationMappingClassesProbe$Rule">
                    <element name="type">%s</element>
                    <element name="types"><value>java.lang.String</value><value>%s</value><value>java.lang.String</value></element>
                  </constraint>
                </field>
              </bean>
            </constraint-mappings>
            """.formatted(type, second);
        return Validation.byDefaultProvider().configure()
                .addMapping(new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8)))
                .buildValidatorFactory();
    }

    static void inspect(ValidatorFactory factory) {
        Validator v = factory.getValidator();
        var d = v.getConstraintsForClass(Row.class).getConstraintsForProperty("text")
                .getConstraintDescriptors().iterator().next();
        Rule rule = (Rule) d.getAnnotation();
        if (rule.type() != d.getAttributes().get("type")
                || !Arrays.equals(rule.types(), (Class<?>[]) d.getAttributes().get("types")))
            throw new AssertionError();
        System.out.println(rule.type().getName() + "/" + Arrays.toString(rule.types()));
        var errors = v.validate(new Row());
        System.out.println(errors.isEmpty() ? "valid" : errors.iterator().next().getMessage());
    }

    static void reject(String type, String second) {
        try (var ignored = factory(type, second)) {
            throw new AssertionError();
        } catch (ValidationException expected) {
            System.out.println("rejected");
        }
    }

    public static void main(String[] args) {
        String lazy = "ValidationMappingClassesProbe$Lazy";
        try (var a = factory(lazy, lazy); var b = factory("java.lang.Integer", "java.lang.Long")) {
            inspect(a);
            inspect(b);
            inspect(a);
        }
        System.out.println("initialized/" + initialized);
        reject("Missing", lazy);
        reject(lazy, "Missing");
    }
}
