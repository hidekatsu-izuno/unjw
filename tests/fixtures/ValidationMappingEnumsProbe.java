package example;

import jakarta.validation.*;
import java.io.ByteArrayInputStream;
import java.lang.annotation.Retention;
import java.lang.annotation.RetentionPolicy;
import java.nio.charset.StandardCharsets;

public class ValidationMappingEnumsProbe {
    public enum Mode { STRICT, LENIENT, DISABLED }
    public enum Side { LEFT, RIGHT }
    @Retention(RetentionPolicy.RUNTIME)
    @Constraint(validatedBy = Check.class)
    public @interface Rule {
        String message() default "{side}/{mode}/{other}/{fallback}/{limit}";
        Class<?>[] groups() default {};
        Class<? extends Payload>[] payload() default {};
        Side side();
        Mode mode();
        Mode other();
        Side fallback() default Side.RIGHT;
        int limit();
    }
    public static class Check implements ConstraintValidator<Rule, String> {
        Rule rule;
        public void initialize(Rule rule) { this.rule = rule; }
        public boolean isValid(String value, ConstraintValidatorContext context) {
            return rule.side() == Side.LEFT && rule.mode() == rule.other() && rule.limit() > 0;
        }
    }
    public static class Row { String text = "a"; }

    static ValidatorFactory factory(String mode, String other, String side, int limit) {
        String xml = """
            <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <default-package>example</default-package>
              <bean class="ValidationMappingEnumsProbe$Row">
                <field name="text">
                  <constraint annotation="ValidationMappingEnumsProbe$Rule">
                    <element name="other">%s</element>
                    <element name="limit">%d</element>
                    <element name="side"><value>%s</value></element>
                    <element name="mode">%s</element>
                  </constraint>
                </field>
              </bean>
            </constraint-mappings>
            """.formatted(other, limit, side, mode);
        return Validation.byDefaultProvider().configure()
                .addMapping(new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8)))
                .buildValidatorFactory();
    }

    static void inspect(ValidatorFactory factory) {
        var validator = factory.getValidator();
        var descriptor = validator.getConstraintsForClass(Row.class)
                .getConstraintsForProperty("text").getConstraintDescriptors().iterator().next();
        var rule = (Rule) descriptor.getAnnotation();
        if (descriptor.getAttributes().get("mode") != rule.mode() ||
                descriptor.getAttributes().get("side") != rule.side()) throw new AssertionError();
        var errors = validator.validate(new Row());
        System.out.println(rule.mode() + "/" + rule.other() + "/" + rule.side() + "/" + rule.fallback()
                + "/" + rule.limit() + "=" + (errors.isEmpty() ? "ok" : errors.iterator().next().getMessage()));
    }

    public static void main(String[] args) {
        try (var fixed = factory("DISABLED", "LENIENT", "RIGHT", 5)) {
            for (var mode : Mode.values()) {
                for (var other : Mode.values()) {
                    for (var side : Side.values()) {
                        try (var current = factory(mode.name(), other.name(), side.name(), mode.ordinal() + 1)) {
                            inspect(current);
                        }
                    }
                }
                inspect(fixed);
            }
        }
        if (args.length == 0) return;
        for (String[] invalid : new String[][] {
                {"LEFT", "STRICT", "LEFT"}, {"STRICT", "lenient", "RIGHT"},
                {"DISABLED", "LENIENT", "STRICT"}}) {
            try (var ignored = factory(invalid[0], invalid[1], invalid[2], 3)) {
                throw new AssertionError("invalid enum accepted");
            } catch (ValidationException expected) {}
        }
    }
}
