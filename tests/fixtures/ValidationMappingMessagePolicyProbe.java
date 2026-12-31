package example;

import jakarta.validation.*;
import jakarta.validation.constraints.Max;
import jakarta.validation.constraints.Min;
import java.io.ByteArrayInputStream;
import java.lang.annotation.*;
import java.nio.charset.StandardCharsets;

public class ValidationMappingMessagePolicyProbe {
    @Retention(RetentionPolicy.RUNTIME)
    @Target(ElementType.FIELD)
    @Constraint(validatedBy = {})
    @Min(3)
    @Max(9)
    public @interface Range {
        String message() default "range";
        Class<?>[] groups() default {};
        Class<? extends Payload>[] payload() default {};
        @OverridesAttribute(constraint = Min.class, name = "message") String lower();
        @OverridesAttribute(constraint = Max.class, name = "message") String upper();
    }

    public static class Row { long number; }

    static ValidatorFactory factory(String lower) {
        String xml = """
            <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <default-package>example</default-package>
              <bean class="ValidationMappingMessagePolicyProbe$Row">
                <field name="number">
                  <constraint annotation="ValidationMappingMessagePolicyProbe$Range">
                    <element name="lower">%s</element>
                    <element name="upper">known=${validatedValue + 1}, max={value}</element>
                  </constraint>
                </field>
              </bean>
            </constraint-mappings>
            """.formatted(lower);
        return Validation.byDefaultProvider().configure()
                .addMapping(new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8)))
                .buildValidatorFactory();
    }

    static String message(Validator v, long n) {
        Row row = new Row();
        row.number = n;
        return v.validate(row).iterator().next().getMessage();
    }

    public static void main(String[] args) {
        if (args.length != 0) {
            // The operator and operand are supplied after conversion.
            String unknown = "${validatedValue " + args[0] + "}";
            try (var f = factory(unknown + "/{value}/${ validatedValue }")) {
                String actual = message(f.getValidator(), 1);
                if (!(unknown + "/3/1").equals(actual)) throw new AssertionError(actual);
            }
            return;
        }
        try (var f = factory("min={value}, actual=${validatedValue}")) {
            Validator v = f.getValidator();
            System.out.println(message(v, 1));
            System.out.println(message(v, 10));
        }
    }
}
