package example;
import jakarta.validation.*;
import java.io.ByteArrayInputStream;
import java.nio.charset.StandardCharsets;
import java.lang.annotation.*;

public class ValidationMappingCustomProbe {
    public interface Important extends Payload {}
    public enum Mode {STRICT, RELAXED}
    @Retention(RetentionPolicy.RUNTIME)
    public @interface Detail { String prefix(); }
    @Target(ElementType.TYPE) @Retention(RetentionPolicy.RUNTIME)
    @Constraint(validatedBy = Check.class)
    public @interface Rule {
        String message() default "unexpected";
        Class<?>[] groups() default {};
        Class<? extends Payload>[] payload() default {};
        int limit();
        Mode mode();
        Detail[] details();
    }
    public static class Row {
        String value = "CD";
    }
    public static class Check implements ConstraintValidator<Rule,Row> {
        private Rule rule;
        public void initialize(Rule rule) { this.rule = rule; }
        public boolean isValid(Row row, ConstraintValidatorContext ctx) {
            if (rule.mode() == Mode.RELAXED) return true;
            for (Detail detail : rule.details()) {
                if (row.value.startsWith(detail.prefix()) && row.value.length() >= rule.limit()) return true;
            }
            return false;
        }
    }
    static void check(Validator validator) {
        var row = new Row();
        var info = validator.getConstraintsForClass(Row.class);
        System.out.println(info.isBeanConstrained()+" "+info.getConstraintDescriptors().size());
        for (var failure : validator.validate(row)) {
            System.out.println(failure.getMessage()+" "+failure.getConstraintDescriptor().getPayload().contains(Important.class));
        }
        row.value = "CD12";
        System.out.println(validator.validate(row).size());
    }
    public static void main(String[] args) throws Exception {
        // Select the same compiled declaration with a qualified class name.
        String xml;
        try (var source = ValidationMappingCustomProbe.class.getResourceAsStream("/META-INF/constraints.xml")) {
            xml = new String(source.readAllBytes(), StandardCharsets.UTF_8)
                .replace("ValidationMappingCustomProbe$Important", Important.class.getName());
        }
        try (var f=Validation.buildDefaultValidatorFactory();
             var g=Validation.byDefaultProvider().configure().ignoreXmlConfiguration().buildValidatorFactory()) {
            check(f.getValidator());
            check(g.getValidator());
        }
        int first = xml.indexOf("<constraint ");
        int second = xml.indexOf("<constraint ", first + 1);
        String strict = xml.substring(0, second) + xml.substring(xml.indexOf("</class>"));
        String relaxed = xml.substring(0, first) + xml.substring(second);
        String additional = """
            <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <default-package>example</default-package>
              <bean class="ValidationMappingCustomProbe$Row">
                <class>
                  <constraint annotation="ValidationMappingCustomProbe$Rule">
                    <message>added {limit}</message>
                    <element name="limit">8</element>
                    <element name="mode">STRICT</element>
                    <element name="details">
                      <annotation><element name="prefix">CD</element></annotation>
                    </element>
                  </constraint>
                </class>
              </bean>
            </constraint-mappings>
            """;
        String repeated = xml.substring(0, second) + xml.substring(first, second) + xml.substring(xml.indexOf("</class>"));
        String withoutClass = xml.substring(0, xml.indexOf("<class>")) + xml.substring(xml.indexOf("</bean>"));
        String emptyClass = xml.substring(0, first) + xml.substring(xml.indexOf("</class>"));
        for (var selected : new String[]{strict, relaxed, additional, repeated, withoutClass, emptyClass, xml}) {
            try (var configured = Validation.byDefaultProvider().configure().ignoreXmlConfiguration()
                    .addMapping(new ByteArrayInputStream(selected.getBytes(StandardCharsets.UTF_8)))
                    .buildValidatorFactory()) {
                check(configured.getValidator());
            }
        }
    }
}
