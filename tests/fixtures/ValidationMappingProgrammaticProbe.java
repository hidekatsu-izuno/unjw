package example;

import jakarta.validation.*;
import java.io.ByteArrayInputStream;
import java.nio.charset.StandardCharsets;

// Two application-supplied documents, no deployment descriptor or default mapping.
public class ValidationMappingProgrammaticProbe {
    public static class Data {
        public String getTitle() { return ""; }
        public void accept(String s) {}
        public void accept(int n) {}
    }
    static ValidatorFactory factory(String document) {
        return Validation.byDefaultProvider().configure()
            .addMapping(new ByteArrayInputStream(document.getBytes(StandardCharsets.UTF_8)))
            .buildValidatorFactory();
    }
    static void check(Validator v) throws Exception {
        Data data = new Data();
        var descriptor = v.getConstraintsForClass(Data.class);
        var exec = v.forExecutables();
        System.out.println(v.validate(data).size() + "/" + (descriptor.getConstraintsForProperty("title") != null)
            + "/" + (descriptor.getConstraintsForMethod("accept", String.class) != null)
            + "/" + (descriptor.getConstraintsForMethod("accept", int.class) != null)
            + "/" + exec.validateParameters(data, Data.class.getMethod("accept", String.class), new Object[]{""}).size()
            + "/" + exec.validateParameters(data, Data.class.getMethod("accept", int.class), new Object[]{0}).size());
    }
    public static void main(String[] args) throws Exception {
        String text = """
<constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
  <bean class="example.ValidationMappingProgrammaticProbe$Data">
    <getter name="title"><constraint annotation="jakarta.validation.constraints.NotNull"/><constraint annotation="jakarta.validation.constraints.NotBlank"/></getter>
    <method name="accept"><parameter type="java.lang.String"><constraint annotation="jakarta.validation.constraints.NotBlank"/></parameter></method>
  </bean>
</constraint-mappings>
""";
        String number = """
<constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
  <bean class="example.ValidationMappingProgrammaticProbe$Data">
    <method name="accept"><parameter type="int"><constraint annotation="jakarta.validation.constraints.Positive"/></parameter></method>
  </bean>
</constraint-mappings>
""";
        try (var base = Validation.buildDefaultValidatorFactory();
             var first = factory(text);
             var subset = factory(text.replace("<constraint annotation=\"jakarta.validation.constraints.NotBlank\"/></getter>", "</getter>"));
             var second = factory(number)) {
            check(base.getValidator());
            check(first.getValidator());
            check(second.usingContext().getValidator());
            check(subset.getValidator());
            System.out.println(subset.getValidator().getConstraintsForClass(Data.class)
                .getConstraintsForProperty("title").getConstraintDescriptors().size());
            check(first.getValidator());
            check(base.getValidator());
        }
    }
}
