package example;

import jakarta.validation.*;
import java.io.ByteArrayInputStream;
import java.lang.annotation.Retention;
import java.lang.annotation.RetentionPolicy;
import java.nio.charset.StandardCharsets;
import java.util.Arrays;

public class ValidationMappingArraysProbe {
    public enum Mode { RED, BLUE }
    @Retention(RetentionPolicy.RUNTIME)
    @Constraint(validatedBy = Check.class)
    public @interface Rule {
        String message() default "{numbers}/{labels}/{modes}/{flags}/{chars}/{bytes}/{shorts}/{wide}/{weights}/{factor}/{limit}";
        Class<?>[] groups() default {};
        Class<? extends Payload>[] payload() default {};
        int[] numbers();
        String[] labels();
        String[] parts();
        Mode[] modes();
        boolean[] flags();
        char[] chars();
        byte[] bytes();
        short[] shorts();
        long[] wide();
        float[] weights();
        double[] factor();
        int limit();
        int[] fixed() default {7, 9};
    }
    public static class Check implements ConstraintValidator<Rule, String> {
        Rule rule;
        public void initialize(Rule rule) { this.rule = rule; }
        public boolean isValid(String value, ConstraintValidatorContext context) {
            return rule.numbers().length == 3 && rule.numbers()[2] == rule.limit()
                    && rule.labels()[1].equals("B&字") && rule.modes()[0] == Mode.BLUE
                    && rule.wide()[0] == Long.MIN_VALUE && rule.flags()[0]
                    && rule.chars()[0] == '字' && rule.bytes()[0] == -128
                    && rule.shorts()[0] == 32767 && rule.factor()[0] == 0.125
                    && rule.weights()[0] == 1.5f && rule.fixed()[1] == 9;
        }
    }
    public static class Row { String text; }

    static ValidatorFactory factory(String numbers, String label, String mode, int limit, boolean first) {
        String xml = """
            <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <default-package>example</default-package>
              <bean class="ValidationMappingArraysProbe$Row">
                <field name="text">
                  <constraint annotation="ValidationMappingArraysProbe$Rule">
                    <element name="numbers">%s</element>
                    <element name="parts">%s</element>
                    <element name="labels"><value>A</value><value>%s</value><value>A</value></element>
                    <element name="modes"><value>%s</value><value>RED</value></element>
                    <element name="limit">%d</element>
                    <element name="flags"><value>%b</value><value>false</value></element>
                    <element name="chars"><value>%s</value></element>
                    <element name="bytes"><value>%d</value></element>
                    <element name="shorts"><value>%d</value></element>
                    <element name="wide"><value>%s</value></element>
                    <element name="weights"><value>%s</value></element>
                    <element name="factor"><value>%s</value></element>
                  </constraint>
                </field>
              </bean>
            </constraint-mappings>
            """.formatted(numbers, first ? "<value/>" : "", label, mode, limit, first, first ? "字" : "z",
                    first ? -128 : 127, first ? 32767 : -32768, first ? Long.MIN_VALUE : Long.MAX_VALUE,
                    first ? "1.5" : "-0.0", first ? "0.125" : "-3.5");
        return Validation.byDefaultProvider().configure()
                .addMapping(new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8)))
                .buildValidatorFactory();
    }

    static void inspect(ValidatorFactory factory, Object row) {
        var validator = factory.getValidator();
        var d = validator.getConstraintsForClass(row.getClass())
                .getConstraintsForProperty("text").getConstraintDescriptors().iterator().next();
        Rule r = (Rule) d.getAnnotation();
        int[] captured = (int[]) d.getAttributes().get("numbers");
        if (!Arrays.equals(captured, r.numbers())) throw new AssertionError();
        System.out.println("parts/" + r.parts().length + "/" + Arrays.toString(r.parts()));
        var errors = validator.validate(row);
        System.out.println(Arrays.toString(r.numbers()) + "/" + Arrays.toString(r.labels())
                + "/" + Arrays.toString(r.modes()) + "/" + Arrays.toString(r.fixed()) + "="
                + (errors.isEmpty() ? "ok" : errors.iterator().next().getMessage()));
    }

    public static void main(String[] args) {
        String list = "<value>5</value><value>-4</value><value>5</value>";
        try (var a = factory(list, "B&amp;字", "BLUE", 5, true);
             var b = factory("<value>-2147483648</value>", "😀", "RED", 2, false);
             var c = factory(list, "C", "BLUE", 7, true)) {
            inspect(a, new Row());
            inspect(b, new Row());
            inspect(c, new Row());
            inspect(a, new Row());
        }
        if (args.length == 0) return;
        try (var empty = factory("", "A", "BLUE", 1, false)) {
            var d = empty.getValidator().getConstraintsForClass(Row.class)
                    .getConstraintsForProperty("text").getConstraintDescriptors().iterator().next();
            Rule rule = (Rule) d.getAnnotation();
            if (rule.numbers().length != 0 || rule.parts().length != 0) throw new AssertionError("empty array");
            String text = rule.toString();
            if (!text.contains("numbers={}") || !text.contains("parts={}") || !text.contains("bytes={(byte)0x7f}")
                    || !text.contains("modes={BLUE, RED}")) throw new AssertionError(text);
        }
        for (String numbers : new String[] {"<value>2</value><value>2147483648</value>", "<value>bad</value>"}) {
            try (var invalid = factory(numbers, "A", "BLUE", 1, false)) {
                throw new AssertionError("invalid integer accepted");
            } catch (ValidationException expected) {}
        }
        try (var invalid = factory(list, "A", "UNKNOWN", 2, true)) {
            throw new AssertionError("invalid enum accepted");
        } catch (ValidationException expected) {}
    }
}
