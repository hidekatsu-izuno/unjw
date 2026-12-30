package example;

import jakarta.validation.*;
import java.io.ByteArrayInputStream;
import java.lang.annotation.Retention;
import java.lang.annotation.RetentionPolicy;
import java.nio.charset.StandardCharsets;

public class ValidationMappingFiniteProbe {
    public enum Mode { STRICT, LENIENT, DISABLED }
    @Retention(RetentionPolicy.RUNTIME)
    @Constraint(validatedBy = Check.class)
    public @interface Rule {
        String message() default "{mode}/{required}";
        Class<?>[] groups() default {};
        Class<? extends Payload>[] payload() default {};
        Mode mode() default Mode.STRICT;
        boolean required() default false;
    }
    public static class Check implements ConstraintValidator<Rule, String> {
        private Rule rule;
        public void initialize(Rule rule) { this.rule = rule; }
        public boolean isValid(String value, ConstraintValidatorContext context) {
            if (value == null) return !rule.required();
            return rule.mode() != Mode.STRICT || !value.isEmpty();
        }
    }
    public static class Row {
        String key = "";
        String name;
        String text = "a";
        String amount = "5";
    }

    static ValidatorFactory factory(String mode, boolean required) {
        String xml = """
            <v:constraint-mappings xmlns:v="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <v:default-package>example</v:default-package>
              <v:bean class="ValidationMappingFiniteProbe$Row">
                <v:field name="key">
                  <v:constraint annotation="ValidationMappingFiniteProbe$Rule">
                    <v:element name="mode"><v:value>%s</v:value></v:element>
                  </v:constraint>
                </v:field>
                <v:field name="name">
                  <v:constraint annotation="example.ValidationMappingFiniteProbe$Rule">
                    <v:element name="required">%b</v:element>
                  </v:constraint>
                </v:field>
                <v:field name="text">
                  <v:constraint annotation="jakarta.validation.constraints.Size">
                    <v:element name="min">%d</v:element>
                  </v:constraint>
                </v:field>
                <v:field name="amount">
                  <v:constraint annotation="jakarta.validation.constraints.DecimalMin">
                    <v:element name="value">5</v:element>
                    <v:element name="inclusive">%s</v:element>
                  </v:constraint>
                </v:field>
              </v:bean>
            </v:constraint-mappings>
            """.formatted(mode, required, required ? 2 : 1, required ? "TrUe" : "other");
        return Validation.byDefaultProvider().configure()
            .addMapping(new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8)))
            .buildValidatorFactory();
    }

    static void inspect(ValidatorFactory factory) {
        var validator = factory.getValidator();
        var type = validator.getConstraintsForClass(Row.class);
        System.out.println("amount/" + validator.validateProperty(new Row(), "amount").size());
        System.out.println("text/" + validator.validateProperty(new Row(), "text").size());
        for (String field : new String[]{"key", "name"}) {
            var descriptor = type.getConstraintsForProperty(field).getConstraintDescriptors().iterator().next();
            Rule rule = (Rule) descriptor.getAnnotation();
            System.out.println(field + "/" + rule.mode() + "/" + rule.required() + "/"
                + validator.validateProperty(new Row(), field).size());
        }
    }

    public static void main(String[] args) {
        for (Mode mode : Mode.values()) {
            try (var a = factory(mode.name(), false); var b = factory(mode.name(), true)) {
                inspect(a);
                inspect(b);
                inspect(a);
            }
        }
        if (args.length == 0) return;
        // Jakarta Validation 3.1 §9.1.3. Hibernate Validator 9.1.6.Final
        // propagates Enum.valueOf's IllegalArgumentException instead.
        try (var invalid = factory("UNKNOWN", true)) {
            throw new AssertionError("invalid enum accepted");
        } catch (ValidationException expected) {
            // Expected at factory creation.
        }
    }
}
