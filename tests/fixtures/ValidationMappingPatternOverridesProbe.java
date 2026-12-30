package example;

import jakarta.validation.*;
import jakarta.validation.constraints.Pattern;
import java.io.ByteArrayInputStream;
import java.lang.annotation.*;
import java.nio.charset.StandardCharsets;
import java.util.Arrays;
import java.util.TreeSet;

public class ValidationMappingPatternOverridesProbe {
    @Retention(RetentionPolicy.RUNTIME)
    @Target(ElementType.FIELD)
    @Constraint(validatedBy = {})
    @Pattern(regexp = "first", flags = Pattern.Flag.CASE_INSENSITIVE, message = "case/{regexp}/{flags}")
    @Pattern(regexp = "second", message = "plain/{regexp}/{flags}")
    @Pattern(regexp = "abc", message = "fixed/{regexp}/{flags}")
    public @interface Code {
        String message() default "code";
        Class<?>[] groups() default {};
        Class<? extends Payload>[] payload() default {};
        @OverridesAttribute(constraint = Pattern.class, name = "regexp", constraintIndex = 0)
        @OverridesAttribute(constraint = Pattern.class, name = "regexp", constraintIndex = 1)
        String expression();
        @OverridesAttribute(constraint = Pattern.class, name = "flags", constraintIndex = 1)
        @OverridesAttribute(constraint = Pattern.class, name = "flags", constraintIndex = 2)
        // Hibernate Validator treats an empty XML element as omitted.
        Pattern.Flag[] options() default {};
    }

    public static class Row { String text = "ABC"; }
    static ValidatorFactory factory(String expression, String flags) {
        String xml = """
            <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <default-package>example</default-package>
              <bean class="ValidationMappingPatternOverridesProbe$Row">
                <field name="text">
                  <constraint annotation="ValidationMappingPatternOverridesProbe$Code">
                    <element name="expression">%s</element>
                    <element name="options">%s</element>
                  </constraint>
                </field>
              </bean>
            </constraint-mappings>
            """.formatted(expression, flags);
        return Validation.byDefaultProvider().configure()
                .addMapping(new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8)))
                .buildValidatorFactory();
    }

    static void inspect(ValidatorFactory factory) {
        var v = factory.getValidator();
        var d = v.getConstraintsForClass(Row.class).getConstraintsForProperty("text")
                .getConstraintDescriptors().iterator().next();
        TreeSet<String> results = new TreeSet<>();
        Code code = (Code) d.getAnnotation();
        results.add("options/" + Arrays.toString(code.options()));
        for (var child : d.getComposingConstraints()) {
            Pattern p = (Pattern) child.getAnnotation();
            if (!Arrays.equals(p.flags(), (Pattern.Flag[]) child.getAttributes().get("flags")))
                throw new AssertionError();
            results.add(p.message().substring(0, 3) + "/" + p.regexp() + "/" + Arrays.toString(p.flags()));
        }
        for (var error : v.validate(new Row())) results.add(error.getMessage());
        System.out.println(results);
    }

    public static void main(String[] args) {
        try (var a = factory("a.c", "<value>MULTILINE</value>");
             var b = factory("a.c", "<value>DOTALL</value><value>CASE_INSENSITIVE</value><value>DOTALL</value>");
             var c = factory("z+", "")) {
            inspect(a);
            inspect(b);
            inspect(c);
            inspect(a);
        }
    }
}
