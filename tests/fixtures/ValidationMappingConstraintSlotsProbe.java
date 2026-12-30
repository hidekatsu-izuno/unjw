package example;

import jakarta.validation.*;
import java.io.ByteArrayInputStream;
import java.nio.charset.StandardCharsets;
import java.util.*;

public class ValidationMappingConstraintSlotsProbe {
    public static class Bean {
        String field = "";
        String first = null;
        String second = null;
        public String getLabel() { return " "; }
        public void send(String s, String t) {}
    }

    static ValidatorFactory factory(String field, String label, String argument, String property) {
        String xml = """
            <v:constraint-mappings xmlns:v="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <v:default-package>jakarta.validation.constraints</v:default-package>
              <v:bean class="example.ValidationMappingConstraintSlotsProbe$Bean">
                <v:field name="field"><v:constraint annotation="%1$s"/></v:field>
                <v:field name="%4$s"><v:constraint annotation="NotNull"/></v:field>
                <v:getter name="label"><v:constraint annotation="jakarta.validation.constraints.%2$s"/></v:getter>
                <v:method name="send"><v:parameter type="java.lang.String">
                    <v:constraint annotation="%3$s"/>
                </v:parameter>
                <v:parameter type="java.lang.String">
                    <v:constraint annotation="%2$s"/>
                </v:parameter></v:method>
              </v:bean>
            </v:constraint-mappings>
            """.formatted(field, label, argument, property);
        return Validation.byDefaultProvider().configure()
                .addMapping(new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8)))
                .buildValidatorFactory();
    }

    static void show(ValidatorFactory factory) throws Exception {
        var v = factory.getValidator();
        var bean = new Bean();
        var info = v.getConstraintsForClass(Bean.class);
        var rows = new ArrayList<String>();
        for (var property : info.getConstrainedProperties())
            for (var rule : property.getConstraintDescriptors())
                rows.add(property.getPropertyName() + "=" + rule.getAnnotation().annotationType().getSimpleName());
        for (var failure : v.validate(bean)) rows.add("fail/" + failure.getPropertyPath());
        var send = Bean.class.getMethod("send", String.class, String.class);
        for (var failure : v.forExecutables().validateParameters(bean, send, new Object[]{" ", " "}))
            rows.add("fail/" + failure.getPropertyPath());
        Collections.sort(rows);
        System.out.println(rows);
    }

    public static void main(String[] args) throws Exception {
        String[] names = {"NotNull", "NotBlank", "NotEmpty", "first", "second"};
        try (var a = factory(names[0], names[1], names[2], names[3]);
             var b = factory(names[2], names[0], names[1], names[4])) {
            show(a);
            show(b);
            show(a);
        }
    }
}
