package example;

import jakarta.validation.Validation;
import java.io.ByteArrayInputStream;
import java.nio.charset.StandardCharsets;
import java.util.TreeSet;

public class ValidationMappingLegacyProbe {
    public static class Row { String text; }
    public static class Extra { String name = "ab"; }

    public static void main(String[] args) {
        String xml = """
                <constraint-mappings xmlns="http://jboss.org/xml/ns/javax/validation/mapping" version="1.1">
                    <bean class="example.ValidationMappingLegacyProbe$Extra">
                        <field name="name">
                            <constraint annotation="jakarta.validation.constraints.Size">
                                <message>min={min}</message>
                                <element name="min">3</element>
                            </constraint>
                        </field>
                    </bean>
                </constraint-mappings>
                """;
        try (var factory = Validation.byDefaultProvider().configure()
                .addMapping(new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8)))
                .buildValidatorFactory()) {
            var validator = factory.getValidator();
            var messages = new TreeSet<String>();
            for (var error : validator.validate(new Row())) messages.add(error.getMessage());
            for (var error : validator.validate(new Extra())) messages.add(error.getMessage());
            System.out.println(messages);
            if (!messages.toString().equals("[min=3, missing]")) throw new AssertionError();
        }
    }
}
