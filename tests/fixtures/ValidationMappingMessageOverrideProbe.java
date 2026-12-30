package example;

import jakarta.validation.*;
import jakarta.validation.constraints.Max;
import jakarta.validation.constraints.Min;
import java.io.ByteArrayInputStream;
import java.lang.annotation.*;
import java.nio.charset.StandardCharsets;

public class ValidationMappingMessageOverrideProbe {
    @Retention(RetentionPolicy.RUNTIME)
    @Target(ElementType.ANNOTATION_TYPE)
    @Constraint(validatedBy = Check.class)
    public @interface Custom {
        String message() default "original";
        Class<?>[] groups() default {};
        Class<? extends Payload>[] payload() default {};
    }

    public static class Check implements ConstraintValidator<Custom, Long> {
        String template;
        public void initialize(Custom rule) { template = rule.message(); }
        public boolean isValid(Long n, ConstraintValidatorContext context) {
            if (!template.equals(context.getDefaultConstraintMessageTemplate())) throw new AssertionError();
            return n != 5;
        }
    }

    @Retention(RetentionPolicy.RUNTIME)
    @Target(ElementType.FIELD)
    @Constraint(validatedBy = {})
    @Min(1)
    @Max(9)
    @Custom
    public @interface Range {
        String message() default "range";
        Class<?>[] groups() default {};
        Class<? extends Payload>[] payload() default {};
        @OverridesAttribute(constraint = Min.class, name = "value") long low();
        @OverridesAttribute(constraint = Min.class, name = "message") String lower();
        @OverridesAttribute(constraint = Max.class, name = "message") String upper();
        @OverridesAttribute(constraint = Custom.class, name = "message") String custom();
    }

    public static class Row { long number; }

    static ValidatorFactory factory(long low, String lower, String upper, String custom) {
        String xml = """
            <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <default-package>example</default-package>
              <bean class="ValidationMappingMessageOverrideProbe$Row">
                <field name="number">
                  <constraint annotation="ValidationMappingMessageOverrideProbe$Range">
                    <element name="low">%d</element>
                    <element name="lower">%s</element>
                    <element name="upper">%s</element>
                    <element name="custom">%s</element>
                  </constraint>
                </field>
              </bean>
            </constraint-mappings>
            """.formatted(low, lower, upper, custom);
        return Validation.byDefaultProvider().configure()
                .addMapping(new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8)))
                .buildValidatorFactory();
    }

    static void inspect(ValidatorFactory f) {
        Validator v = f.getValidator();
        Row row = new Row();
        for (long n : new long[]{1, 3, 5, 9, 10}) {
            row.number = n;
            var errors = v.validate(row);
            if (errors.isEmpty()) {
                System.out.println("valid");
                continue;
            }
            var error = errors.iterator().next();
            String raw = error.getMessageTemplate();
            var d = error.getConstraintDescriptor();
            if (!raw.equals(d.getMessageTemplate()) || !raw.equals(d.getAttributes().get("message")))
                throw new AssertionError();
            System.out.println(raw + "/" + error.getMessage());
        }
    }

    public static void main(String[] args) {
        try (var a = factory(2, "min={value}", "max={value}", "custom=${validatedValue}");
             var b = factory(4, "low {value} for ${validatedValue}", "high {value}", "five")) {
            inspect(a);
            inspect(b);
            inspect(a);
        }
    }
}
