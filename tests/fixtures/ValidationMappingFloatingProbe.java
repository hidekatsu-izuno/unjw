package example;

import jakarta.validation.*;
import java.io.ByteArrayInputStream;
import java.lang.annotation.Retention;
import java.lang.annotation.RetentionPolicy;
import java.nio.charset.StandardCharsets;

public class ValidationMappingFloatingProbe {
    @Retention(RetentionPolicy.RUNTIME)
    @Constraint(validatedBy = Check.class)
    public @interface Rule {
        String message() default "{factor}/{base}/{delta}/{step}:" +
                "${factor + base}/${delta + step}/${factor > base ? 'gt' : 'le'}";
        Class<?>[] groups() default {};
        Class<? extends Payload>[] payload() default {};
        double base();
        float factor();
        byte delta();
        short step();
    }
    public static class Check implements ConstraintValidator<Rule, String> {
        private Rule rule;
        public void initialize(Rule rule) { this.rule = rule; }
        public boolean isValid(String value, ConstraintValidatorContext context) {
            return rule.factor() == 42.5f && rule.base() == -3.25;
        }
    }
    public static class Row { String text; }
    static ValidatorFactory factory(String factor, String base, int delta, int step) {
        String xml = """
            <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <default-package>example</default-package>
              <bean class="ValidationMappingFloatingProbe$Row">
                <field name="text">
                  <constraint annotation="ValidationMappingFloatingProbe$Rule">
                    <element name="delta">%d</element>
                    <element name="factor">%s</element>
                    <element name="base"><value>%s</value></element>
                    <element name="step">%d</element>
                  </constraint>
                </field>
              </bean>
            </constraint-mappings>
            """.formatted(delta, factor, base, step);
        return Validation.byDefaultProvider().configure()
                .addMapping(new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8)))
                .buildValidatorFactory();
    }
    static void inspect(ValidatorFactory factory) {
        var v = factory.getValidator();
        var descriptor = v.getConstraintsForClass(Row.class).getConstraintsForProperty("text")
                .getConstraintDescriptors().iterator().next();
        var rule = (Rule) descriptor.getAnnotation();
        if (!(descriptor.getAttributes().get("factor") instanceof Float) ||
                !(descriptor.getAttributes().get("base") instanceof Double)) throw new AssertionError();
        var failures = v.validate(new Row());
        System.out.println(Float.floatToIntBits(rule.factor()) + "/" + Double.doubleToLongBits(rule.base())
                + "=" + (failures.isEmpty() ? "ok" : failures.iterator().next().getMessage()));
    }
    public static void main(String[] args) {
        try (var a = factory("0x1.8p1F", "-0.25d", -128, 32767);
             var b = factory("-0.0", "0.0", 127, -32768);
             var c = factory("42.5", "-3.25", 1, 2);
             var d = factory("Infinity", "-Infinity", 0, 0)) {
            inspect(a);
            inspect(b);
            inspect(c);
            inspect(d);
            inspect(a);
        }
        if (args.length == 0) return;
        for (String bad : new String[]{"inf", "nan", "1_0", "0x1.0"}) {
            try (var invalid = factory(bad, "1", 0, 1)) {
                throw new AssertionError("invalid float accepted");
            } catch (ValidationException expected) {}
        }
    }
}
