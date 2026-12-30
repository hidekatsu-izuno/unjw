package example;

import jakarta.validation.*;
import java.io.ByteArrayInputStream;
import java.lang.annotation.*;
import java.nio.charset.StandardCharsets;

public class ValidationMappingNestedOverrideProbe {
    public @interface Part { String value(); }

    @Retention(RetentionPolicy.RUNTIME)
    @Target(ElementType.PARAMETER)
    @Constraint(validatedBy = Check.class)
    public @interface Rule {
        Class<?>[] groups() default {};
        Class<? extends Payload>[] payload() default {};
        String message() default "invalid";
        Part head();
        Part[] items();
    }

    public static class Check implements ConstraintValidator<Rule, String> {
        public boolean isValid(String value, ConstraintValidatorContext context) { return true; }
    }

    public static class Base { public void save(String value) {} }
    public static class Child extends Base { @Override public void save(String value) {} }

    static void check(String head, String item) {
        String xml = """
            <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <default-package>example</default-package>
              <bean class="ValidationMappingNestedOverrideProbe$Base">
                <method name="save">
                  <parameter type="java.lang.String">
                    <constraint annotation="ValidationMappingNestedOverrideProbe$Rule">
                      <element name="head"><annotation><element name="value">%s</element></annotation></element>
                      <element name="items"><annotation><element name="value">%s</element></annotation></element>
                    </constraint>
                  </parameter>
                </method>
              </bean>
              <bean class="ValidationMappingNestedOverrideProbe$Child">
                <method name="save">
                  <parameter type="java.lang.String">
                    <constraint annotation="ValidationMappingNestedOverrideProbe$Rule">
                      <element name="head"><annotation><element name="value">%s</element></annotation></element>
                      <element name="items"><annotation><element name="value">%s</element></annotation></element>
                    </constraint>
                  </parameter>
                </method>
              </bean>
            </constraint-mappings>
            """.formatted("a", "b", head, item);
        try (var f = Validation.byDefaultProvider().configure()
                .addMapping(new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8)))
                .buildValidatorFactory()) {
            f.getValidator().getConstraintsForClass(Child.class);
            System.out.println("equal");
        } catch (ConstraintDeclarationException expected) {
            System.out.println("different");
        }
    }

    public static void main(String[] args) {
        check("a", "b");
        check("x", "b");
        check("a", "x");
    }
}
