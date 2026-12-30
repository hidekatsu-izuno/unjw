package example;

import jakarta.validation.*;
import java.io.ByteArrayInputStream;
import java.lang.annotation.Retention;
import java.lang.annotation.RetentionPolicy;
import java.nio.charset.StandardCharsets;
import java.util.TreeSet;

public class ValidationMappingScalarsProbe {
    public enum Mode { STRICT, RELAXED }
    @Retention(RetentionPolicy.RUNTIME)
    @Constraint(validatedBy = Check.class)
    public @interface Rule {
        String message() default "min={limit} active={active} mode={mode} ${active ? 'yes' : 'no'} ${active == true ? 'on' : 'off'} ${limit + 1}";
        Class<?>[] groups() default {};
        Class<? extends Payload>[] payload() default {};
        int limit();
        Mode mode();
        boolean active();
    }
    public static class Check implements ConstraintValidator<Rule, String> {
        Rule rule;
        public void initialize(Rule rule) { this.rule = rule; }
        public boolean isValid(String value, ConstraintValidatorContext c) {
            return !rule.active() || (rule.mode() == Mode.RELAXED && value.length() >= rule.limit());
        }
    }
    public static class Row { String key = "abc"; }
    static ValidatorFactory factory(Mode mode, String active, String limit) {
        String xml = """
            <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <default-package>example</default-package>
              <bean class="ValidationMappingScalarsProbe$Row">
                <field name="key">
                  <constraint annotation="ValidationMappingScalarsProbe$Rule">
                    <element name="limit">%s</element>
                    <element name="mode">%s</element>
                    <element name="active"><value>%s</value></element>
                  </constraint>
                </field>
              </bean>
            </constraint-mappings>
            """.formatted(limit, mode.name(), active);
        return Validation.byDefaultProvider().configure()
                .addMapping(new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8)))
                .buildValidatorFactory();
    }
    static void inspect(ValidatorFactory f) {
        var v = f.getValidator();
        var messages = new TreeSet<String>();
        for (var error : v.validate(new Row())) messages.add(error.getMessage());
        var property = v.getConstraintsForClass(Row.class).getConstraintsForProperty("key");
        var descriptors = property.getConstraintDescriptors();
        var d = descriptors.iterator().next();
        var rule = (Rule)d.getAnnotation();
        System.out.println(descriptors.size() + "/" + rule.mode() + "/" + rule.active() + "/" + rule.limit()
                + "/" + d.getAttributes().get("limit") + "/" + d.getAttributes().get("active") + "/" + messages);
    }
    @Retention(RetentionPolicy.RUNTIME)
    @Constraint(validatedBy = RangeCheck.class)
    public @interface Range {
        String message() default "range={min}..{max}";
        Class<?>[] groups() default {};
        Class<? extends Payload>[] payload() default {};
        int min();
        int max();
    }
    public static class RangeCheck implements ConstraintValidator<Range, String> {
        Range range;
        public void initialize(Range value) { range = value; }
        public boolean isValid(String s, ConstraintValidatorContext c) {
            return s.length() >= range.min() && s.length() <= range.max();
        }
    }
    @Retention(RetentionPolicy.RUNTIME)
    @Constraint(validatedBy = OptionsCheck.class)
    public @interface Options {
        String message() default "options={left}/{right}";
        Class<?>[] groups() default {};
        Class<? extends Payload>[] payload() default {};
        boolean right();
        boolean left();
    }
    public static class OptionsCheck implements ConstraintValidator<Options, String> {
        Options options;
        public void initialize(Options value) { options = value; }
        public boolean isValid(String s, ConstraintValidatorContext c) {
            return options.left() == options.right();
        }
    }
    static class Pair { String value = "xyz"; }
    static ValidatorFactory pairs(int min, int max, boolean left, boolean right) {
        String xml = """
            <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <default-package>example</default-package>
              <bean class="ValidationMappingScalarsProbe$Pair">
                <field name="value">
                  <constraint annotation="ValidationMappingScalarsProbe$Range">
                    <element name="min">%d</element>
                    <element name="max">%d</element>
                  </constraint>
                  <constraint annotation="ValidationMappingScalarsProbe$Options">
                    <element name="right">%b</element>
                    <element name="left">%b</element>
                  </constraint>
                </field>
              </bean>
            </constraint-mappings>
            """.formatted(min, max, right, left);
        return Validation.byDefaultProvider().configure()
                .addMapping(new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8)))
                .buildValidatorFactory();
    }
    static void pairMessages(ValidatorFactory factory) {
        var messages = new TreeSet<String>();
        for (var error : factory.getValidator().validate(new Pair())) messages.add(error.getMessage());
        System.out.println(messages);
    }

    public static void main(String[] args) {
        for (Mode mode : Mode.values()) {
            try (var a = factory(mode, "TrUe", "4");
                 var b = factory(mode, "false", "-2147483648");
                 var c = factory(mode, "true", "3");
                 var d = factory(mode, "true", "2147483647")) {
                inspect(a);
                inspect(b);
                inspect(c);
                inspect(d);
                inspect(a);
            }
        }
        try (var a = pairs(-4, 2, true, false);
             var b = pairs(3, 4, false, false);
             var c = pairs(4, 9, false, true)) {
            pairMessages(a);
            pairMessages(b);
            pairMessages(c);
            pairMessages(a);
        }
        if (args.length > 0) {
            for (String invalid : new String[]{"2147483648", "xx", "-2147483649"}) {
                try (var f = factory(Mode.STRICT, "true", invalid)) {
                    throw new AssertionError("out-of-range limit accepted");
                } catch (ValidationException expected) {}
            }
        }
    }
}
