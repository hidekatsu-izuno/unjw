package example;

import jakarta.validation.*;
import jakarta.validation.constraints.Digits;
import jakarta.validation.constraints.Pattern;
import jakarta.validation.constraints.DecimalMin;
import jakarta.validation.constraints.Size;
import java.io.ByteArrayInputStream;
import java.lang.annotation.*;
import java.nio.charset.StandardCharsets;
import java.util.TreeSet;

public class ValidationMappingLimitsProbe {
    @Retention(RetentionPolicy.RUNTIME)
    @Target(ElementType.FIELD)
    @Constraint(validatedBy = {})
    @Size(min = 1, max = 8, message = "size={min}/{max}")
    @Digits(integer = 2, fraction = 0, message = "digits={integer}/{fraction}")
    @Pattern(regexp = ".*", message = "regexp={regexp}")
    @DecimalMin(value = "0", message = "floor={value}")
    public @interface Amount {
        String message() default "amount";
        Class<?>[] groups() default {};
        Class<? extends Payload>[] payload() default {};
        @OverridesAttribute(constraint = Size.class, name = "min")
        @OverridesAttribute(constraint = Size.class, name = "max")
        int length();
        @OverridesAttribute(constraint = Digits.class, name = "fraction")
        int decimals();
        @OverridesAttribute(constraint = Pattern.class, name = "regexp") String expression();
        @OverridesAttribute(constraint = DecimalMin.class, name = "value") String floor();
    }
    public static class Row { String value = "12.34"; }
    static ValidatorFactory factory(int length, int decimals) {
        String xml = """
            <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <default-package>example</default-package>
              <bean class="ValidationMappingLimitsProbe$Row">
                <field name="value">
                  <constraint annotation="ValidationMappingLimitsProbe$Amount">
                    <element name="length">%d</element>
                    <element name="decimals">%d</element>
                    <element name="expression">%s</element>
                    <element name="floor">%s</element>
                  </constraint>
                </field>
              </bean>
            </constraint-mappings>
            """.formatted(length, decimals, length == 4 ? "x+" : "[0-9.]+", length == 6 ? "13.00" : "12.34");
        return Validation.byDefaultProvider().configure()
                .addMapping(new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8)))
                .buildValidatorFactory();
    }

    static void inspect(ValidatorFactory factory) {
        Validator v = factory.getValidator();
        var d = v.getConstraintsForClass(Row.class).getConstraintsForProperty("value")
                .getConstraintDescriptors().iterator().next();
        TreeSet<String> results = new TreeSet<>();
        for (var child : d.getComposingConstraints()) {
            if (child.getAnnotation() instanceof Pattern p) results.add("Pattern:" + p.regexp());
            if (child.getAnnotation() instanceof DecimalMin min) results.add("DecimalMin:" + min.value());
            if (child.getAnnotation() instanceof Size size)
                results.add("Size:" + size.min() + "/" + size.max());
            if (child.getAnnotation() instanceof Digits digits)
                results.add("Digits:" + digits.integer() + "/" + digits.fraction());
        }
        for (var error : v.validate(new Row())) results.add(error.getMessage());
        System.out.println(results);
    }

    public static void main(String[] args) {
        try (var a = factory(5, 2); var b = factory(4, 1); var c = factory(6, 3)) {
            inspect(a);
            inspect(b);
            inspect(c);
            inspect(a);
        }
        try (var bad = factory(-1, 1)) {
            bad.getValidator().validate(new Row());
            throw new AssertionError();
        } catch (ValidationException expected) {
            System.out.println("rejected");
        }
    }
}
