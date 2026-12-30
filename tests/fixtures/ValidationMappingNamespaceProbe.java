package example;

import jakarta.validation.Validation;
import jakarta.validation.ValidatorFactory;
import java.io.ByteArrayInputStream;
import java.nio.charset.StandardCharsets;

public class ValidationMappingNamespaceProbe {
    public static class Input {
        String text = "ab";
        String absent;
        Integer other;
    }

    static ValidatorFactory factory(String xml) {
        return factory(xml.getBytes(StandardCharsets.UTF_8));
    }

    static ValidatorFactory factory(byte[] xml) {
        return Validation.byDefaultProvider().configure()
            .addMapping(new ByteArrayInputStream(xml))
            .buildValidatorFactory();
    }

    static String required(String name) {
        return """
            <v:constraint-mappings xmlns:v="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <v:bean class="example.ValidationMappingNamespaceProbe$Input">
                <v:field name="%s"><v:constraint annotation="jakarta.validation.constraints.NotNull"/></v:field>
              </v:bean>
            </v:constraint-mappings>
            """.formatted(name);
    }

    static String size(int min) {
        return """
            <m:constraint-mappings xmlns:m="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <m:bean class="example.ValidationMappingNamespaceProbe$Input">
                <m:field name="text">
                  <m:constraint annotation="jakarta.validation.constraints.Size">
                    <m:message>size:{min}%%</m:message>%n
                    <m:element name="min"><m:value>%1$d</m:value></m:element>
                  </m:constraint>
                </m:field>
              </m:bean>
            </m:constraint-mappings>
            """.formatted(min);
    }

    static String japanese() {
        return """
            <?xml version="1.0" encoding="Shift_JIS"?>
            <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <bean class="example.ValidationMappingNamespaceProbe$Input">
                <field name="absent">
                  <constraint annotation="jakarta.validation.constraints.NotNull">
                    <message>入力が必要です</message>
                  </constraint>
                </field>
              </bean>
            </constraint-mappings>
            """;
    }

    public static void main(String[] args) {
        String name = args.length == 0 ? new String(new char[]{'a','b','s','e','n','t'}) : args[0];
        var wide = "<?xml version=\"1.0\" encoding=\"UTF-16\"?>" + required(name);
        try (var utf16 = factory(wide.getBytes(StandardCharsets.UTF_16))) {
            System.out.println("UTF-16 " + utf16.getValidator().validate(new Input()).size());
        }
        try (var sjis = factory(japanese().getBytes(java.nio.charset.Charset.forName("Shift_JIS")))) {
            System.out.println(sjis.getValidator().validate(new Input()).iterator().next().getMessageTemplate());
        }
        try (var invalid = factory(wide.getBytes(StandardCharsets.UTF_8))) {
            throw new AssertionError("encoding mismatch");
        } catch (jakarta.validation.ValidationException expected) {
            System.out.println("mismatch rejected");
        }
        try (var a = factory(required(name)); var b = factory(size(3)); var c = factory(size(2))) {
            for (var current : new ValidatorFactory[]{a, b, c, a}) {
                var validator = current.getValidator();
                var bean = validator.getConstraintsForClass(Input.class);
                System.out.println(bean.getConstrainedProperties().size() + "/"
                    + (bean.getConstraintsForProperty("other") == null) + "/"
                    + validator.validate(new Input()).stream()
                        .map(v -> v.getPropertyPath() + "=" + v.getMessageTemplate()).sorted().toList());
            }
        }
    }
}
