package example;

import jakarta.validation.*;
import jakarta.validation.constraints.Size;
import java.io.ByteArrayInputStream;
import java.lang.annotation.Retention;
import java.lang.annotation.RetentionPolicy;
import java.nio.charset.StandardCharsets;
import java.util.TreeSet;

public class ValidationMappingSiblingProbe {
    public enum Mode { STRICT, LENIENT, DISABLED }

    @Retention(RetentionPolicy.RUNTIME)
    @Constraint(validatedBy = Check.class)
    public @interface Rule {
        String message() default "rule";
        Class<?>[] groups() default {};
        Class<? extends Payload>[] payload() default {};
        Mode mode() default Mode.DISABLED;
        boolean required() default false;
    }

    public static class Check implements ConstraintValidator<Rule, String> {
        Rule rule;
        public void initialize(Rule constraint) { rule = constraint; }
        public boolean isValid(String value, ConstraintValidatorContext context) {
            return value != null && (!value.isEmpty() || (!rule.required() && rule.mode() != Mode.STRICT));
        }
    }

    public static class Row { String key = ""; }

    static ValidatorFactory factory(Mode mode, boolean required, int min) {
        String xml = """
            <v:constraint-mappings xmlns:v="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <v:default-package>example</v:default-package>
              <v:bean class="ValidationMappingSiblingProbe$Row">
                <v:field name="key">
                  <v:constraint annotation="ValidationMappingSiblingProbe$Rule">
                    <v:message>mode</v:message>
                    <v:element name="mode"><v:value>%s</v:value></v:element>
                  </v:constraint>
                  <v:constraint annotation="jakarta.validation.constraints.Size">
                    <v:message>size</v:message>
                    <v:element name="min">%d</v:element>
                    <v:element name="max">%d</v:element>
                  </v:constraint>
                  <v:constraint annotation="ValidationMappingSiblingProbe$Rule">
                    <v:message>required</v:message>
                    <v:element name="required">%b</v:element>
                  </v:constraint>
                </v:field>
              </v:bean>
            </v:constraint-mappings>
            """.formatted(mode.name(), min, min+1, required);
        return Validation.byDefaultProvider().configure()
                .addMapping(new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8)))
                .buildValidatorFactory();
    }

    static ValidatorFactory paired(String mode, boolean required) {
        String xml = """
            <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <default-package>example</default-package>
              <bean class="ValidationMappingSiblingProbe$Row">
                <field name="key">
                  <constraint annotation="ValidationMappingSiblingProbe$Rule">
                    <message>paired</message>
                    <element name="mode">%s</element>
                    <element name="required">%b</element>
                  </constraint>
                </field>
              </bean>
            </constraint-mappings>
            """.formatted(mode, required);
        return Validation.byDefaultProvider().configure()
                .addMapping(new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8)))
                .buildValidatorFactory();
    }

    static ValidatorFactory forward(boolean flag, String name) {
        return paired(name, flag);
    }

    static void inspect(ValidatorFactory factory) {
        var validator = factory.getValidator();
        var attributes = new TreeSet<String>();
        for (var d : validator.getConstraintsForClass(Row.class).getConstraintsForProperty("key").getConstraintDescriptors()) {
            if (d.getAnnotation() instanceof Rule rule) {
                attributes.add(rule.message() + "/" + rule.mode() + "/" + rule.required());
            } else if (d.getAnnotation() instanceof Size size) {
                attributes.add("size/" + size.min() + "/" + size.max());
            }
        }
        var failures = new TreeSet<String>();
        for (var failure : validator.validate(new Row())) failures.add(failure.getMessage());
        System.out.println(attributes + " " + failures);
    }

    public static void main(String[] args) {
        for (boolean flag : new boolean[]{false, true}) {
            try (var strict = forward(flag, "STRICT"); var lenient = paired("LENIENT", flag)) {
                inspect(strict);
                inspect(lenient);
            }
        }
        for (var mode : Mode.values()) {
            for (int min = 0; min <= 1; min++) {
                try (var a = factory(mode, false, min); var b = factory(mode, true, min)) {
                    inspect(a);
                    inspect(b);
                    inspect(a);
                }
            }
        }
    }
}
