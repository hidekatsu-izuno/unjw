package example;

import jakarta.validation.*;
import jakarta.validation.constraints.Size;
import java.io.ByteArrayInputStream;
import java.lang.annotation.Retention;
import java.lang.annotation.RetentionPolicy;
import java.nio.charset.StandardCharsets;
import java.util.TreeSet;

public class ValidationMappingTextProbe {
    @Retention(RetentionPolicy.RUNTIME)
    @Constraint(validatedBy = Check.class)
    public @interface Rule {
        String message() default "{prefix}|{suffix}|{label}|{optional}|{low}|{high}|{limit}|{active}|{first}|{second}|{marker}";
        Class<?>[] groups() default {};
        Class<? extends Payload>[] payload() default {};
        String suffix();
        long high();
        byte first();
        short second();
        char marker();
        String prefix();
        long low();
        int limit();
        boolean active();
        String optional() default "default";
        String label();
        int extra() default 77;
    }
    public static class Check implements ConstraintValidator<Rule, String> {
        Rule rule;
        public void initialize(Rule rule) { this.rule = rule; }
        public boolean isValid(String value, ConstraintValidatorContext context) {
            return !rule.active() || (value.startsWith(rule.prefix()) && value.endsWith(rule.suffix())
                    && rule.low() <= value.length() && value.length() <= rule.high()
                    && rule.limit() >= value.length() && rule.extra() == 77);
        }
    }
    public static class Row { String text = "abc"; }
    static ValidatorFactory factory(String prefix, String suffix, String label,
                                    String low, String high, boolean active, int limit) {
        String xml = """
            <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <default-package>example</default-package>
              <bean class="ValidationMappingTextProbe$Row">
                <field name="text">
                  <constraint annotation="ValidationMappingTextProbe$Rule">
                    <element name="first">%d</element>
                    <element name="marker">%s</element>
                    <element name="second">%d</element>
                    <element name="high">%s</element>
                    <element name="suffix">%s</element>
                    <element name="limit">%d</element>
                    <element name="label"><value>%s</value></element>
                    <element name="low">%s</element>
                    <element name="prefix">%s</element>
                    <element name="active">%b</element>
                  </constraint>
                  <constraint annotation="jakarta.validation.constraints.Size">
                    <message>size={min}</message>
                    <element name="min">%d</element>
                  </constraint>
                </field>
              </bean>
            </constraint-mappings>
            """.formatted(active ? -128 : 127, active ? "字" : "z", limit == 3 ? -32768 : 32767, high, suffix, limit, label, low, prefix, active, limit);
        return Validation.byDefaultProvider().configure()
                .addMapping(new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8)))
                .buildValidatorFactory();
    }
    static void check(ValidatorFactory factory) {
        var v = factory.getValidator();
        var errors = new TreeSet<String>();
        for (var failure : v.validate(new Row())) errors.add(failure.getMessage());
        var descriptors = v.getConstraintsForClass(Row.class).getConstraintsForProperty("text").getConstraintDescriptors();
        for (var descriptor : descriptors) {
            if (descriptor.getAnnotation() instanceof Rule rule) {
                System.out.println(rule.prefix() + "/" + rule.suffix() + "/" + rule.label() + "/"
                        + rule.optional() + "/" + rule.extra() + "/" + rule.low() + "/" + rule.high() + "/"
                        + descriptor.getAttributes().get("label") + "/" + rule.active() + "/" + rule.limit()
                        + "/" + rule.first() + "/" + rule.second() + "/" + rule.marker());
            } else if (descriptor.getAnnotation() instanceof Size size && size.min() < 0) {
                throw new AssertionError();
            }
        }
        System.out.println(errors);
    }
    public static void main(String[] args) {
        String min = Long.toString(Long.MIN_VALUE);
        String max = Long.toString(Long.MAX_VALUE);
        try (var a = factory("a", "c", "valid", min, max, true, 3);
             var b = factory("α", "😀", "日本&amp;語", min, max, true, 4);
             var c = factory("abc", "bc", "a&amp;b", "4294967296", "4294967297", true, 3);
             var d = factory("x", "y", "unused", "0", "1", false, 0)) {
            check(a);
            check(b);
            check(c);
            check(d);
            check(a);
        }
        if (args.length == 0) return;
        try (var empty = factory("", "", "", min, max, true, 3)) {
            var validator = empty.getValidator();
            if (!validator.validate(new Row()).isEmpty()) throw new AssertionError();
            for (var descriptor : validator.getConstraintsForClass(Row.class).getConstraintsForProperty("text").getConstraintDescriptors()) {
                if (descriptor.getAnnotation() instanceof Rule rule && !(rule.prefix() + rule.suffix() + rule.label()).isEmpty()) throw new AssertionError();
            }
        }
        try (var invalid = factory("a", "c", "limit", min, "9223372036854775808", true, 3)) {
            throw new AssertionError("out-of-range long");
        } catch (ValidationException expected) {}
    }
}
