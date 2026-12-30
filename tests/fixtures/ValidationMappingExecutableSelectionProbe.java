package example;

import jakarta.validation.*;
import jakarta.validation.constraints.NotNull;
import jakarta.validation.constraints.NotBlank;
import jakarta.validation.constraints.Positive;
import java.util.List;
import java.io.ByteArrayInputStream;
import java.nio.charset.StandardCharsets;

public class ValidationMappingExecutableSelectionProbe {
    public static class Service {
        String name;
        int reads;
        public Service(int i) {}
        public Service(String name) { this.name = name; }
        public String getExtra() { return ""; }
        public String request() { throw new AssertionError(); }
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
        public List<@NotBlank String> batch(List<@NotBlank String> labels, List<@Positive Integer> ids) {
            throw new AssertionError();
        }
        @NotNull public String echo() { return ""; }
    }

    static void checkBatch(Validator validator) throws Exception {
        var bean = new Annotated();
        var v = validator.forExecutables();
        var batch = Annotated.class.getMethod("batch", List.class, List.class);
        int labels = v.validateParameters(bean, batch, new Object[]{List.of(""), List.of(1)}).size();
        int ids = v.validateParameters(bean, batch, new Object[]{List.of("ok"), List.of(0)}).size();
        int result = v.validateReturnValue(bean, batch, List.of("")).size();
        System.out.println("batch " + labels + "/" + ids + "/" + result);
    }

    static void check(Validator validator) throws Exception {
        Service service = new Service(0);
        var v = validator.forExecutables();
        var type = Service.class;
        var info = validator.getConstraintsForClass(type);
        System.out.println(validator.validate(service).size() + "/" + service.reads);
        System.out.println(info.getConstraintsForProperty("name").getConstraintDescriptors().size());
        System.out.println(info.getConstraintsForMethod("getName") != null);
        System.out.println(info.getConstraintsForMethod("getExtra") != null);
        System.out.println(info.getConstraintsForProperty("extra") != null);
        System.out.println(info.getConstraintsForConstructor(String.class) != null);
        System.out.println(info.getConstraintsForMethod("request") != null);
        System.out.println(v.validateConstructorParameters(type.getConstructor(String.class), new Object[]{""}).size());
        System.out.println(v.validateReturnValue(service, type.getMethod("request"), null).size());
        System.out.println(info.getConstraintsForConstructor(int.class) != null);
        System.out.println(info.getConstraintsForMethod("use", int.class) != null);
        System.out.println(info.getConstraintsForMethod("use", String.class) != null);
        System.out.println(v.validateConstructorParameters(type.getConstructor(int.class), new Object[]{0}).size());
        System.out.println(v.validateParameters(service, type.getMethod("use", int.class), new Object[]{0}).size());
        System.out.println(v.validateParameters(service, type.getMethod("use", String.class), new Object[]{""}).size());
        try {
            validator.getConstraintsForClass(Invalid.class);
            System.out.println("valid");
        } catch (jakarta.validation.ConstraintDeclarationException expected) {
            System.out.println("invalid conversion");
        }
        var annotated = new Annotated();
        System.out.println(validator.validate(annotated).size());
        System.out.println(v.validateReturnValue(annotated, Annotated.class.getMethod("echo"), "").size());
    }

    // HV 9.1.6 can incorrectly invoke XML getters on the supplied return
    // value. Exercise their return contracts separately from the comparison.
    static void checkGetters(Validator validator, boolean full) throws Exception {
        var service = new Service(0);
        var annotated = new Annotated();
        var v = validator.forExecutables();
        var name = Service.class.getMethod("getName");
        var code = Annotated.class.getMethod("getCode");
        int expected = full ? 1 : 0;
        if (v.validateReturnValue(service, name, "").size() != expected
                || v.validateReturnValue(annotated, code, "").size() != expected
                || v.validateReturnValue(annotated, code, null).size() != 1
                || !v.validateReturnValue(service, name, "valid").isEmpty()
                || service.reads != 0) throw new AssertionError("getter choice");
    }
    public static void main(String[] args) throws Exception {
        String xml = """
<constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
  <bean class="example.ValidationMappingExecutableSelectionProbe$Service">
    <field name="name"><constraint annotation="jakarta.validation.constraints.NotNull"/></field>
    <getter name="extra"><constraint annotation="jakarta.validation.constraints.NotBlank"/></getter>
    <constructor><parameter type="java.lang.String"><constraint annotation="jakarta.validation.constraints.NotBlank"/></parameter></constructor>
    <method name="request"><return-value><constraint annotation="jakarta.validation.constraints.NotNull"/></return-value></method>
    <method name="use"><parameter type="java.lang.String"><constraint annotation="jakarta.validation.constraints.NotBlank"/></parameter></method>
  </bean>
  <bean class="example.ValidationMappingExecutableSelectionProbe$Annotated" ignore-annotations="false">
    <method name="batch">
      <parameter type="java.util.List"/>
      <parameter type="java.util.List" ignore-annotations="true"/>
      <return-value ignore-annotations="true"/>
    </method>
  </bean>
  <bean class="example.ValidationMappingExecutableSelectionProbe$Invalid"/>
</constraint-mappings>
""";
        try (var base = Validation.buildDefaultValidatorFactory();
             var selected = Validation.byDefaultProvider().configure().ignoreXmlConfiguration()
                 .addMapping(new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8)))
                 .buildValidatorFactory()) {
            if (args.length != 0) {
                checkGetters(base.getValidator(), true);
                checkGetters(selected.usingContext().getValidator(), false);
                checkGetters(base.getValidator(), true);
                return;
            }
            checkBatch(base.getValidator());
            checkBatch(selected.getValidator());
            checkBatch(base.getValidator());
            check(base.getValidator());
            check(selected.usingContext().getValidator());
            for (String member : new String[]{"extra", "request"}) {
                String invalid = xml.replace(member, "missing");
                try (var unexpected = Validation.byDefaultProvider().configure().ignoreXmlConfiguration()
                        .addMapping(new ByteArrayInputStream(invalid.getBytes(StandardCharsets.UTF_8)))
                        .buildValidatorFactory()) {
                    throw new AssertionError("accepted missing member: " + member);
                } catch (ValidationException expected) {
                    System.out.println("rejected missing " + member);
                }
            }
            check(base.getValidator());
        }
    }
}
