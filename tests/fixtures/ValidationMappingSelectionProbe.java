package example;
import jakarta.validation.*;
import jakarta.validation.constraints.NotNull;
import java.util.Collections;
import java.util.List;
import java.io.*;
import java.nio.charset.StandardCharsets;

public class ValidationMappingSelectionProbe {
    public static class First { String value; }
    public static class Second { String value, other; }
    public static class Extra { String value; }
    public static class Mixed {
        String value, added;
        String text = "";
        @NotNull String original;
        List<@NotNull String> items = Collections.singletonList(null);
    }
    public static class Inline { String value; }

    static ByteArrayInputStream stream(String xml) {
        return new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8));
    }
    static class Documents {
        static InputStream inline() {
            return stream("""
<constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
  <bean class="example.ValidationMappingSelectionProbe$Inline"><field name="value"><constraint annotation="jakarta.validation.constraints.NotNull"/></field></bean>
</constraint-mappings>
""");
        }
    }
    static void show(Validator v) {
        for (Object bean : new Object[]{new First(), new Second(), new Extra(), new Inline(), new Mixed()}) {
            var descriptor = v.getConstraintsForClass(bean.getClass());
            int count = v.validate(bean).size();
            if (count != descriptor.getConstrainedProperties().size()) throw new AssertionError("metadata mismatch");
            if (bean instanceof Second) {
                boolean selected = descriptor.getConstraintsForProperty("other") != null;
                if (selected != (count == 2) || (selected && v.validateProperty(bean, "other").size() != 1))
                    throw new AssertionError("field selection mismatch");
            }
            if (bean instanceof Mixed) {
                System.out.print(v.validateValue(Mixed.class, "value", null).size());
                System.out.print(v.validateValue(Mixed.class, "text", "abc").size());
                var text = descriptor.getConstraintsForProperty("text");
                System.out.print(text.getConstraintDescriptors().iterator().next().getAttributes().get("min"));
                System.out.print(descriptor.getConstraintsForProperty("original") != null);
                System.out.print(descriptor.getConstraintsForProperty("items") != null);
            }
            System.out.print(count);
        }
        System.out.println();
    }
    public static void main(String[] args) throws Exception {
        var subset = stream("""
<constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
  <bean class="example.ValidationMappingSelectionProbe$Second"><field name="value"><constraint annotation="jakarta.validation.constraints.NotNull"/></field></bean>
  <bean class="example.ValidationMappingSelectionProbe$Mixed" ignore-annotations="false">
    <field name="value"><constraint annotation="jakarta.validation.constraints.NotNull"/></field>
    <field name="text"><constraint annotation="jakarta.validation.constraints.Size"><element name="min">5</element></constraint></field>
    <field name="added"><constraint annotation="jakarta.validation.constraints.NotNull"/></field>
  </bean>
</constraint-mappings>
""");
        var addition = Documents.inline();
        try (var xml = ValidationMappingSelectionProbe.class.getResourceAsStream("/META-INF/optional.xml");
             var defaults = Validation.byDefaultProvider().configure().buildValidatorFactory();
             var partial = Validation.byDefaultProvider().configure().ignoreXmlConfiguration()
                 .addMapping(subset).addMapping(addition).buildValidatorFactory();
             var extended = Validation.byDefaultProvider().configure().addMapping(xml).buildValidatorFactory()) {
            show(defaults.getValidator());
            show(partial.getValidator());
            show(extended.usingContext().getValidator());
            show(defaults.getValidator());
        }
    }
}
