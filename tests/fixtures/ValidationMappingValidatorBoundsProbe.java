package example;

import jakarta.validation.*;
import jakarta.validation.constraints.*;
import java.io.ByteArrayInputStream;
import java.nio.charset.StandardCharsets;
import java.util.*;

public class ValidationMappingValidatorBoundsProbe {
    public static class Input {
        public String text = "abc";
        public String echo(String input) { return input; }
    }

    public static class Exact implements ConstraintValidator<Size, String> {
        private int wanted;
        public void initialize(Size a) {
            wanted = a.min();
            if (a.max() != wanted + 2) throw new AssertionError("wrong max");
        }
        public boolean isValid(String value, ConstraintValidatorContext ctx) {
            return value.length() == wanted;
        }
    }

    static ValidatorFactory factory(int n, boolean override) {
        String xml = """
            <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <bean class="example.ValidationMappingValidatorBoundsProbe$Input">
                <field name="text">
                  <constraint annotation="jakarta.validation.constraints.Size">
                    <message>field {min}..{max}</message>
                    <element name="min">%d</element><element name="max">%d</element>
                  </constraint>
                </field>
                <method name="echo">
                  <parameter type="java.lang.String"/>
                  <return-value>
                    <constraint annotation="jakarta.validation.constraints.Size">
                      <message>return {min}..{max}</message>
                      <element name="min">%d</element><element name="max">%d</element>
                    </constraint>
                  </return-value>
                </method>
              </bean>
            </constraint-mappings>
            """.formatted(n, n+2, n+1, n+3);
        var config = Validation.byDefaultProvider().configure().addMapping(
                new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8)));
        if (override) {
            String definition = """
                <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
                  <constraint-definition annotation="jakarta.validation.constraints.Size">
                    <validated-by include-existing-validators="false">
                      <value>example.ValidationMappingValidatorBoundsProbe$Exact</value>
                    </validated-by>
                  </constraint-definition>
                </constraint-mappings>
                """;
            config.addMapping(new ByteArrayInputStream(definition.getBytes(StandardCharsets.UTF_8)));
        }
        return config.buildValidatorFactory();
    }

    static void show(Set<? extends ConstraintViolation<?>> errors) {
        if (errors.isEmpty()) { System.out.println("ok"); return; }
        if (errors.size() != 1) throw new AssertionError(errors.size());
        var failure = errors.iterator().next();
        var descriptor = failure.getConstraintDescriptor();
        var rule = (Size) descriptor.getAnnotation();
        System.out.println(failure.getMessage()+"/"+rule.min()+"/"+descriptor.getAttributes().get("max"));
    }

    public static void main(String[] args) throws Exception {
        var bean = new Input();
        var method = Input.class.getMethod("echo", String.class);
        int n = args.length + 2;
        try (var first = factory(n, true);
             var second = factory(n+1, true);
             var normal = factory(n, false)) {
            for (var f : new ValidatorFactory[]{first, second, normal, first}) {
                var v = f.getValidator();
                show(v.validate(bean));
                show(v.forExecutables().validateReturnValue(bean, method, "abc"));
            }
        }
    }
}
