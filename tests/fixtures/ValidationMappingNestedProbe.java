package example;

import jakarta.validation.*;
import java.io.ByteArrayInputStream;
import java.lang.annotation.*;
import java.nio.charset.StandardCharsets;
import java.util.Arrays;

public class ValidationMappingNestedProbe {
    public @interface Leaf { String value(); }
    public @interface Part {
        Leaf leaf() default @Leaf("fallback");
        int n();
        String word() default "default";
        String[] ids() default {"9"};
        long[] numbers() default {3};
    }
    public static class Row { String text = "x"; }

    @Retention(RetentionPolicy.RUNTIME)
    @Target(ElementType.FIELD)
    @Constraint(validatedBy = Check.class)
    public @interface Rule {
        String message() default "{head}/{items}";
        Class<?>[] groups() default {};
        Class<? extends Payload>[] payload() default {};
        Part head();
        Part[] items() default {};
    }

    public static class Check implements ConstraintValidator<Rule, String> {
        private Rule rule;
        public void initialize(Rule rule) { this.rule = rule; }
        public boolean isValid(String value, ConstraintValidatorContext context) {
            return rule.head().n() == rule.items().length;
        }
    }

    static ValidatorFactory factory(int n, String items) {
        String xml = """
            <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <default-package>example</default-package>
              <bean class="ValidationMappingNestedProbe$Row">
                <field name="text">
                  <constraint annotation="ValidationMappingNestedProbe$Rule">
                    <element name="head"><annotation><element name="n">%d</element></annotation></element>
                    <element name="items">%s</element>
                  </constraint>
                </field>
              </bean>
            </constraint-mappings>
            """.formatted(n, items);
        return Validation.byDefaultProvider().configure()
                .addMapping(new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8)))
                .buildValidatorFactory();
    }

    static void inspect(ValidatorFactory factory) {
        Validator v = factory.getValidator();
        var d = v.getConstraintsForClass(Row.class).getConstraintsForProperty("text")
                .getConstraintDescriptors().iterator().next();
        Rule rule = (Rule) d.getAnnotation();
        Part[] items = (Part[]) d.getAttributes().get("items");
        if (items.length != rule.items().length || ((Part)d.getAttributes().get("head")).n() != rule.head().n())
            throw new AssertionError();
        print(rule.head());
        for (Part item : items) print(item);
        var errors = v.validate(new Row());
        for (var error : errors) {
            String expected = rule.head().toString() + "/" + Arrays.toString(items);
            if (!expected.equals(error.getMessage())) throw new AssertionError(error.getMessage());
        }
        System.out.println(errors.size());
    }

    static void print(Part part) {
        System.out.println(part.leaf().value() + "/" + part.n() + "/" + part.word() + "/" + Arrays.toString(part.ids()));
    }

    public static void main(String[] args) {
        if (args.length != 0) {
            String part = "<annotation><element name='n'>0</element><element name='numbers'>"
                + "<value>0</value><value>4294967297</value></element></annotation>";
            try (var f = factory(1, part)) {
                var d = f.getValidator().getConstraintsForClass(Row.class)
                    .getConstraintsForProperty("text").getConstraintDescriptors().iterator().next();
                Rule rule = (Rule) d.getAnnotation();
                Part[] copy = rule.items();
                copy[0] = null;
                if (rule.items()[0] == null) throw new AssertionError();
                if (rule.head().numbers()[0] != 3 || rule.items()[0].numbers()[1] != 4294967297L)
                    throw new AssertionError();
            }
            try (var bad = factory(1, "<annotation><element name='word'>oops</element></annotation>")) {
                throw new AssertionError();
            } catch (ValidationException expected) {
                System.out.println("rejected");
            }
            return;
        }
        String a = "<annotation><element name='n'>7</element></annotation>";
        String b = "<annotation><element name='n'>0</element><element name='word'>ok</element>"
            + "<element name='leaf'><annotation><element name='value'>nested</element></annotation></element>"
            + "<element name='ids'><value>0</value><value>4294967297</value></element></annotation>";
        try (var first = factory(2, a + b); var second = factory(4, b)) {
            inspect(first);
            inspect(second);
            inspect(first);
        }
    }
}
