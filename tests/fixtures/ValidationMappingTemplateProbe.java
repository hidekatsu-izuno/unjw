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
        String amount = "123.45";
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
                if (a instanceof Size s) detail = "/" + s.min() + "/" + s.max();
                if (a instanceof Digits d) detail = "/" + d.integer() + "/" + d.fraction();
                rows.add(p.getPropertyName() + "/" + a.annotationType().getSimpleName() + detail);
            }
        }
        Collections.sort(rows);
        System.out.println(rows + "/" + v.validate(new Input()).size());
    }

    public static void main(String[] args) {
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
