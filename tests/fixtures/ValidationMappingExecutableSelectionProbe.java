package example;

import jakarta.validation.*;
import jakarta.validation.constraints.NotNull;
import java.io.ByteArrayInputStream;
import java.nio.charset.StandardCharsets;

public class ValidationMappingExecutableSelectionProbe {
    public static class Service {
        String name;
        int reads;
        public Service(int i) {}
        public String getName() { reads++; return ""; }
        public void use(int x) {}
        public void use(String x) {}
    }
    public interface Later {}
    public static class Invalid {
        public void submit(String x) {}
    }
    public static class Annotated {
        @NotNull public String getCode() { return ""; }
        @NotNull public String echo() { return ""; }
    }

    static void check(Validator validator) throws Exception {
        Service service = new Service(0);
        var v = validator.forExecutables();
        var type = Service.class;
        var info = validator.getConstraintsForClass(type);
        System.out.println(validator.validate(service).size() + "/" + service.reads);
        System.out.println(info.getConstraintsForProperty("name").getConstraintDescriptors().size());
        System.out.println(info.getConstraintsForMethod("getName") != null);
        System.out.println(info.getConstraintsForConstructor(int.class) != null);
        System.out.println(info.getConstraintsForMethod("use", int.class) != null);
        System.out.println(info.getConstraintsForMethod("use", String.class) != null);
        System.out.println(v.validateConstructorParameters(type.getConstructor(int.class), new Object[]{0}).size());
        System.out.println(v.validateParameters(service, type.getMethod("use", int.class), new Object[]{0}).size());
        System.out.println(v.validateParameters(service, type.getMethod("use", String.class), new Object[]{""}).size());
        System.out.println(v.validateReturnValue(service, type.getMethod("getName"), "").size());
        try {
            validator.getConstraintsForClass(Invalid.class);
            System.out.println("valid");
        } catch (jakarta.validation.ConstraintDeclarationException expected) {
            System.out.println("invalid conversion");
        }
        var annotated = new Annotated();
        System.out.println(validator.validate(annotated).size());
        System.out.println(v.validateReturnValue(annotated, Annotated.class.getMethod("echo"), "").size());
        System.out.println(v.validateReturnValue(annotated, Annotated.class.getMethod("getCode"), "").size());
    }
    public static void main(String[] args) throws Exception {
        String xml = """
<constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
  <bean class="example.ValidationMappingExecutableSelectionProbe$Service">
    <field name="name"><constraint annotation="jakarta.validation.constraints.NotNull"/></field>
    <method name="use"><parameter type="java.lang.String"><constraint annotation="jakarta.validation.constraints.NotBlank"/></parameter></method>
  </bean>
  <bean class="example.ValidationMappingExecutableSelectionProbe$Annotated" ignore-annotations="false">
  </bean>
  <bean class="example.ValidationMappingExecutableSelectionProbe$Invalid"/>
</constraint-mappings>
""";
        try (var base = Validation.buildDefaultValidatorFactory();
             var selected = Validation.byDefaultProvider().configure().ignoreXmlConfiguration()
                 .addMapping(new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8)))
                 .buildValidatorFactory()) {
            check(base.getValidator());
            check(selected.usingContext().getValidator());
            check(base.getValidator());
        }
    }
}
