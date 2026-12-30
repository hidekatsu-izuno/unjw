package example;

import jakarta.validation.*;
import jakarta.validation.constraints.Max;
import jakarta.validation.constraints.Min;
import jakarta.validation.metadata.ConstraintDescriptor;
import java.io.ByteArrayInputStream;
import java.lang.annotation.*;
import java.nio.charset.StandardCharsets;
import java.util.TreeSet;

public class ValidationMappingOverridesProbe {
    @Retention(RetentionPolicy.RUNTIME)
    @Target(ElementType.ANNOTATION_TYPE)
    @Constraint(validatedBy = {})
    @Min(value = 1, message = "min={value}")
    @Max(value = 9, message = "max={value}")
    public @interface Range {
        String message() default "range";
        Class<?>[] groups() default {};
        Class<? extends Payload>[] payload() default {};
        @OverridesAttribute(constraint = Min.class, name = "value") long low() default 2;
        @OverridesAttribute(constraint = Max.class, name = "value") long high() default 8;
    }

    @Retention(RetentionPolicy.RUNTIME)
    @Target(ElementType.FIELD)
    @Constraint(validatedBy = {})
    @Range
    public @interface Exact {
        String message() default "exact";
        Class<?>[] groups() default {};
        Class<? extends Payload>[] payload() default {};
        @OverridesAttribute(constraint = Range.class, name = "low")
        @OverridesAttribute(constraint = Range.class, name = "high")
        long number();
    }

    public static class Row { long number = 4; }

    static ValidatorFactory factory(long n) {
        String xml = """
            <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <default-package>example</default-package>
              <bean class="ValidationMappingOverridesProbe$Row">
                <field name="number">
                  <constraint annotation="ValidationMappingOverridesProbe$Exact">
                    <element name="number">%d</element>
                  </constraint>
                </field>
              </bean>
            </constraint-mappings>
            """.formatted(n);
        return Validation.byDefaultProvider().configure()
                .addMapping(new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8)))
                .buildValidatorFactory();
    }

    static void inspect(ValidatorFactory factory) {
        Validator v = factory.getValidator();
        var d = v.getConstraintsForClass(Row.class).getConstraintsForProperty("number")
                .getConstraintDescriptors().iterator().next();
        var inner = d.getComposingConstraints().iterator().next();
        Range range = (Range) inner.getAnnotation();
        long n = ((Exact) d.getAnnotation()).number();
        if (range.low() != n || range.high() != n) throw new AssertionError();
        TreeSet<String> values = new TreeSet<>();
        for (ConstraintDescriptor<?> child : inner.getComposingConstraints()) {
            values.add(child.getAnnotation().annotationType().getSimpleName() + "="
                    + child.getAttributes().get("value"));
        }
        for (var error : v.validate(new Row())) values.add(error.getMessage());
        System.out.println(n + "/" + values);
    }

    public static void main(String[] args) {
        try (var a = factory(4); var b = factory(5000000000L); var c = factory(-5000000000L)) {
            inspect(a);
            inspect(b);
            inspect(c);
            inspect(a);
        }
    }
}
