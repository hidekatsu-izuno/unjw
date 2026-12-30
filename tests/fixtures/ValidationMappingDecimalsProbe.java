package example;

import jakarta.validation.*;
import jakarta.validation.constraints.DecimalMax;
import jakarta.validation.constraints.DecimalMin;
import java.io.ByteArrayInputStream;
import java.lang.annotation.*;
import java.nio.charset.StandardCharsets;
import java.util.TreeSet;

public class ValidationMappingDecimalsProbe {
    @Retention(RetentionPolicy.RUNTIME)
    @Target(ElementType.FIELD)
    @Constraint(validatedBy = {})
    @DecimalMin(value = "1", inclusive = false, message = "first/{value}/{inclusive}")
    @DecimalMin(value = "2", message = "second/{value}/{inclusive}")
    @DecimalMax(value = "10.00", message = "last/{value}/{inclusive}")
    public @interface Range {
        String message() default "range";
        Class<?>[] groups() default {};
        Class<? extends Payload>[] payload() default {};
        @OverridesAttribute(constraint = DecimalMin.class, name = "value", constraintIndex = 0)
        String floor();
        @OverridesAttribute(constraint = DecimalMin.class, name = "value", constraintIndex = 1)
        String other();
        @OverridesAttribute(constraint = DecimalMin.class, name = "inclusive", constraintIndex = 1)
        @OverridesAttribute(constraint = DecimalMax.class, name = "inclusive")
        boolean closed();
    }

    public static class Row { String amount = "10.0"; }

    static ValidatorFactory factory(String first, String second, boolean closed) {
        String xml = """
            <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <default-package>example</default-package>
              <bean class="ValidationMappingDecimalsProbe$Row">
                <field name="amount">
                  <constraint annotation="ValidationMappingDecimalsProbe$Range">
                    <element name="floor">%s</element>
                    <element name="other">%s</element>
                    <element name="closed">%b</element>
                  </constraint>
                </field>
              </bean>
            </constraint-mappings>
            """.formatted(first, second, closed);
        return Validation.byDefaultProvider().configure()
                .addMapping(new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8)))
                .buildValidatorFactory();
    }

    static void inspect(ValidatorFactory factory) {
        Validator v = factory.getValidator();
        var d = v.getConstraintsForClass(Row.class).getConstraintsForProperty("amount")
                .getConstraintDescriptors().iterator().next();
        TreeSet<String> results = new TreeSet<>();
        for (var child : d.getComposingConstraints()) {
            var attrs = child.getAttributes();
            String value = (String) attrs.get("value");
            boolean inclusive = (Boolean) attrs.get("inclusive");
            if (child.getAnnotation() instanceof DecimalMin min) {
                if (!value.equals(min.value()) || inclusive != min.inclusive()) throw new AssertionError();
                results.add("min:" + value + "/" + inclusive);
            } else if (child.getAnnotation() instanceof DecimalMax max) {
                if (!value.equals(max.value()) || inclusive != max.inclusive()) throw new AssertionError();
                results.add("max:" + value + "/" + inclusive);
            }
        }
        for (var error : v.validate(new Row())) results.add(error.getMessage());
        System.out.println(results);
    }

    public static void main(String[] args) {
        try (var a = factory("10", "10.000", false);
             var b = factory("9.99", "1E+1", true);
             var c = factory("10.01", "10.1", true)) {
            inspect(a);
            inspect(b);
            inspect(c);
            inspect(a);
        }
    }
}
