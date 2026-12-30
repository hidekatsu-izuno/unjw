package example;

import jakarta.validation.*;
import jakarta.validation.constraints.*;
import java.io.ByteArrayInputStream;
import java.lang.annotation.*;
import java.nio.charset.StandardCharsets;
import java.util.*;

// No mapping resources or complete constant mapping documents.
public class ValidationMappingTemplateProbe {
    @Target(ElementType.FIELD)
    @Retention(RetentionPolicy.RUNTIME)
    @Constraint(validatedBy = Check.class)
    public @interface Custom {
        String message() default "bad";
        Class<?>[] groups() default {};
        Class<? extends Payload>[] payload() default {};
    }
    public static class Check implements ConstraintValidator<Custom, String> {
        public boolean isValid(String value, ConstraintValidatorContext ctx) {
            return value == null || value.startsWith("ok");
        }
    }
    public static class Input {
        String name = "abc";
        String address;
        String optional;
        private String runtimeOnly;
        static String excluded;
        public String getAlias() { return runtimeOnly; }
        public void record(String value) {}
        public void record(int value) {}
        public void skip(int value) {}
        public void detail(long id, String text, int flags) {}
        public void detail(long id, Integer number, int flags) {}
        public void detail(long id, Integer number, long flags) {}
        public void update(String label, int mode, Integer value) {}
        public void update(Integer count, int mode, String value) {}
        public void other(String label, int mode, Integer value) {}
        String amount = "123.45";
        String dynamicLimit = "abc";
        int quantity = 5;
        boolean enabled = true;
    }

    static ValidatorFactory factory(String xml) {
        return Validation.byDefaultProvider().configure()
            .addMapping(new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8)))
            .buildValidatorFactory();
    }
    static String limits(Class<?> type, int min, int max) {
        return "<constraint-mappings xmlns=\"https://jakarta.ee/xml/ns/validation/mapping\" version=\"3.1\">"
            + "<bean class=\"" + type.getName() + "\"><field name=\"name\">"
            + "<constraint annotation=\"jakarta.validation.constraints.Size\">"
            + "<element name=\"min\">" + min + "</element>"
            + "<element name=\"max\">" + max + "</element>"
            + "</constraint></field></bean></constraint-mappings>";
    }
    static String selectedField(Class<?> bean, String property, Class<?> constraint) {
        return "<constraint-mappings xmlns='https://jakarta.ee/xml/ns/validation/mapping' version='3.1'>"
            + "<bean class='" + bean.getName() + "'><field name='" + property + "'>"
            + "<constraint annotation='" + constraint.getName() + "'/>"
            + "</field></bean></constraint-mappings>";
    }
    static String getter(String property) {
        return """
            <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <bean class="example.ValidationMappingTemplateProbe$Input">
                <getter name="%s"><constraint annotation="jakarta.validation.constraints.NotNull"/></getter>
              </bean>
            </constraint-mappings>
            """.formatted(property);
    }
    static String parameter(String type) {
        return """
            <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <bean class="example.ValidationMappingTemplateProbe$Input">
                <method name="detail">
                  <parameter type="long"/>
                  <parameter type="%s"><constraint annotation="jakarta.validation.constraints.NotNull"/></parameter>
                  <parameter type="int"/>
                </method>
              </bean>
            </constraint-mappings>
            """.formatted(type);
    }
    static String signature(String method, String first, String last) {
        return """
            <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <bean class="example.ValidationMappingTemplateProbe$Input">
                <method name="%s">
                  <parameter type="%s"/>
                  <parameter type="int"/>
                  <parameter type="%s"><constraint annotation="jakarta.validation.constraints.NotNull"/></parameter>
                </method>
              </bean>
            </constraint-mappings>
            """.formatted(method, first, last);
    }
    static String method(String name) {
        return """
            <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <bean class="example.ValidationMappingTemplateProbe$Input">
                <method name="%s"><parameter type="java.lang.String">
                  <constraint annotation="jakarta.validation.constraints.NotNull"/>
                </parameter></method>
              </bean>
            </constraint-mappings>
            """.formatted(name);
    }
    static String field(String property) {
        return "<constraint-mappings xmlns=\"https://jakarta.ee/xml/ns/validation/mapping\" version=\"3.1\">"
            + "<bean class=\"example.ValidationMappingTemplateProbe$Input\"><field name=\"" + property + "\">"
            + "<constraint annotation=\"jakarta.validation.constraints.NotNull\"/>"
            + "</field></bean></constraint-mappings>";
    }
    static String kind(String annotation) {
        return "<constraint-mappings xmlns=\"https://jakarta.ee/xml/ns/validation/mapping\" version=\"3.1\">"
            + "<bean class=\"example.ValidationMappingTemplateProbe$Input\"><field name=\"name\">"
            + "<constraint annotation=\"" + annotation + "\"/>"
            + "</field></bean></constraint-mappings>";
    }
    static String booleanRule(String simple) {
        return """
            <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <default-package>jakarta.validation.constraints</default-package>
              <bean class="example.ValidationMappingTemplateProbe$Input">
                <field name="enabled"><constraint annotation="%1$s"/></field>
              </bean>
            </constraint-mappings>
            """.formatted(simple);
    }
    static String standard(String simple) {
        return """
            <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <bean class="example.ValidationMappingTemplateProbe$Input">
                <field name="address">
                  <constraint annotation="jakarta.validation.constraints.%s"/>
                </field>
              </bean>
            </constraint-mappings>
            """.formatted(simple);
    }
    static String decimalThreshold(String annotation, String amount, boolean inclusive) {
        return "<constraint-mappings xmlns=\"https://jakarta.ee/xml/ns/validation/mapping\" version=\"3.1\">"
            + "<bean class=\"example.ValidationMappingTemplateProbe$Input\"><field name=\"amount\">"
            + "<constraint annotation=\"" + annotation + "\">"
            + "<element name=\"value\">" + amount + "</element>"
            + "<element name=\"inclusive\">" + inclusive + "</element>"
            + "</constraint></field></bean></constraint-mappings>";
    }
    static String threshold(String simple, long value) {
        return """
            <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <bean class="example.ValidationMappingTemplateProbe$Input">
                <field name="quantity">
                  <constraint annotation="jakarta.validation.constraints.%s">
                    <element name="value">%d</element>
                  </constraint>
                </field>
              </bean>
            </constraint-mappings>
            """.formatted(simple, value);
    }
    static String limit(String key, int number) {
        return """
            <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <bean class="example.ValidationMappingTemplateProbe$Input">
                <field name="dynamicLimit">
                  <constraint annotation="jakarta.validation.constraints.Size">
                    <element name="%s"><value>%d</value></element>
                  </constraint>
                </field>
              </bean>
            </constraint-mappings>
            """.formatted(key, number);
    }
    static String digits(int whole, int decimal) {
        return String.format(Locale.ROOT, """
            <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <bean class="example.ValidationMappingTemplateProbe$Input">
                <field name="amount">
                  <constraint annotation="jakarta.validation.constraints.Digits">
                    <element name="integer">%d</element>
                    <element name="fraction">%d</element>
                  </constraint>
                </field>
              </bean>
            </constraint-mappings>
            """, whole, decimal);
    }

    static void show(ValidatorFactory f) {
        var v = f.getValidator();
        var rows = new ArrayList<String>();
        for (var p : v.getConstraintsForClass(Input.class).getConstrainedProperties()) {
            for (var c : p.getConstraintDescriptors()) {
                var a = c.getAnnotation();
                String detail = "";
                if (a instanceof DecimalMin m) detail = "/" + m.value() + "/" + m.inclusive();
                if (a instanceof DecimalMax m) detail = "/" + m.value() + "/" + m.inclusive();
                if (a instanceof Min m) detail = "/" + m.value();
                if (a instanceof Max m) detail = "/" + m.value();
                if (a instanceof Size s) detail = "/" + s.min() + "/" + s.max();
                if (a instanceof Digits d) detail = "/" + d.integer() + "/" + d.fraction();
                rows.add(p.getPropertyName() + "/" + a.annotationType().getSimpleName() + detail);
            }
        }
        Collections.sort(rows);
        System.out.println(rows + "/" + v.validate(new Input()).size());
    }

    static class Documents {
        static String named() {
            return """
                <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
                  <bean class="example.ValidationMappingTemplateProbe$Input">
                    <field name="name"><constraint annotation="jakarta.validation.constraints.NotEmpty"/></field>
                  </bean>
                </constraint-mappings>
                """;
        }
        static String local() {
            return """
                <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
                  <bean class="example.ValidationMappingTemplateProbe$Input">
                    <field name="optional"><constraint annotation="jakarta.validation.constraints.NotEmpty"/></field>
                  </bean>
                </constraint-mappings>
                """;
        }
    }

    public static void main(String[] args) throws Exception {
        var charset = StandardCharsets.UTF_8;
        try (var named = Validation.byDefaultProvider().configure()
                    .addMapping(new ByteArrayInputStream(Documents.named().getBytes("UTF-8")))
                    .buildValidatorFactory();
             var local = Validation.byDefaultProvider().configure()
                    .addMapping(new ByteArrayInputStream(Documents.local().getBytes(charset)))
                    .buildValidatorFactory()) {
            show(named);
            show(local);
        }
        try (var floor = factory(decimalThreshold(DecimalMin.class.getName(), "123.45", false));
             var ceiling = factory(decimalThreshold(DecimalMax.class.getName(), "123.45", true));
             var below = factory(decimalThreshold(DecimalMax.class.getName(), "123.44", true))) {
            show(floor);
            show(ceiling);
            show(below);
            show(ceiling);
        }
        try (var minimum = factory(threshold(Min.class.getSimpleName(), 6));
             var maximum = factory(threshold(Max.class.getSimpleName(), 6));
             var strict = factory(threshold(Max.class.getSimpleName(), 4))) {
            show(minimum);
            show(maximum);
            show(strict);
            show(maximum);
        }
        String lower = new String(new char[]{'m','i','n'});
        String upper = new String(new char[]{'m','a','x'});
        try (var below = factory(limit(lower, 4)); var above = factory(limit(upper, 4))) {
            show(below);
            show(above);
            show(below);
        }
        try (var invalid = factory(limit("unknown", 4))) {
            throw new AssertionError("unknown Size attribute accepted");
        } catch (ValidationException expected) {
            System.out.println("rejected unknown Size attribute");
        }
        for (String name : new String[]{"AssertTrue", "AssertFalse"}) {
            try (var selected = factory(booleanRule(name))) {
                show(selected);
            }
        }
        Class<?>[] rules = {NotNull.class, NotEmpty.class};
        for (var rule : rules) {
            try (var selected = factory(standard(rule.getSimpleName()))) {
                show(selected);
            }
        }
        try (var invalid = factory(field("absent"))) {
            throw new AssertionError("missing field accepted");
        } catch (ValidationException expected) {
            System.out.println("rejected missing field");
        }
        // Neither the call site nor its string constants contain the field name.
        String dynamic = args.length == 0 ? new String(new char[]{'r','u','n','t','i','m','e','O','n','l','y'}) : args[0];
        try (var selected = factory(field(dynamic))) {
            show(selected);
        }
        try (var selected = factory(selectedField(Input.class, dynamic, NotBlank.class))) {
            show(selected);
        }
        try (var selected = factory(getter(new String(new char[]{'a','l','i','a','s'})))) {
            show(selected);
        }
        for (Class<?> type : new Class<?>[]{String.class, Integer.class}) {
            try (var selected = factory(parameter(type.getName()))) {
                var validator = selected.getValidator();
                var bean = validator.getConstraintsForClass(Input.class);
                var method = Input.class.getMethod("detail", long.class, type, int.class);
                var errors = validator.forExecutables().validateParameters(
                    new Input(), method, new Object[]{1L, null, 0});
                System.out.println("detail " + type.getName() + "/" + errors.size() + "/"
                    + (bean.getConstraintsForMethod("detail", long.class, String.class, int.class) != null)
                    + "/" + (bean.getConstraintsForMethod("detail", long.class, Integer.class, int.class) != null)
                    + "/" + (bean.getConstraintsForMethod("detail", long.class, Integer.class, long.class) != null));
            }
        }
        for (Class<?> first : new Class<?>[]{String.class, Integer.class}) {
            Class<?> last = first == String.class ? Integer.class : String.class;
            String name = new String(new char[]{'u','p','d','a','t','e'});
            try (var selected = factory(signature(name, first.getName(), last.getName()))) {
                var bean = selected.getValidator().getConstraintsForClass(Input.class);
                System.out.println("signature " + first.getName() + "/"
                    + bean.getConstraintsForMethod(name, first, int.class, last).hasConstrainedParameters()
                    + "/" + (bean.getConstraintsForMethod(name, last, int.class, first) == null)
                    + "/" + (bean.getConstraintsForMethod("other", String.class, int.class, Integer.class) == null));
            }
        }
        String operation = new String(new char[]{'r','e','c','o','r','d'});
        try (var selected = factory(method(operation))) {
            var bean = selected.getValidator().getConstraintsForClass(Input.class);
            System.out.println(bean.getConstraintsForMethod(operation, String.class).hasConstrainedParameters()
                    + "/" + (bean.getConstraintsForMethod(operation, int.class) == null));
        }
        try (var base = Validation.buildDefaultValidatorFactory();
             var a = factory(limits(Input.class, 4, 7));
             var b = factory(limits(Input.class, 1, 3));
             var c = factory(field("address"));
             var d = factory(field("optional"));
             var e = factory(kind(Null.class.getName()));
             var f = factory(kind("jakarta.validation.constraints.NotBlank"));
             var g = factory(digits(2, 3));
             var h = factory(digits(4, 2));
             var i = factory(kind(Custom.class.getName()))) {
            for (var current : new ValidatorFactory[]{base, a, b, c, d, e, f, g, h, i, a, base}) show(current);
        }
    }
}
