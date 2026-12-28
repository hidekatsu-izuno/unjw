package example;

import jakarta.validation.*;
import jakarta.validation.constraints.*;
import java.io.ByteArrayInputStream;
import java.nio.charset.StandardCharsets;

public class ValidationMappingInheritanceProbe {
    public static class Base {
        @NotNull public String read() { throw new AssertionError(); }
        @NotNull public String write() { throw new AssertionError(); }
    }
    public static class Derived extends Base {
        @Pattern(regexp="ok.*") public String read() { throw new AssertionError(); }
        @Pattern(regexp="ok.*") public String write() { throw new AssertionError(); }
    }
    public interface Contract { @NotNull String get(); }
    public static class Implementation implements Contract {
        @Pattern(regexp="ok.*") public String get() { throw new AssertionError(); }
    }

    static void inspect(Validator v, Object bean, Class<?> base, String name) throws Exception {
        Class<?> type = bean.getClass();
        var info = v.getConstraintsForClass(type).getConstraintsForMethod(name);
        System.out.print(info.getReturnValueDescriptor().getConstraintDescriptors().size());
        for (var owner : new Class<?>[]{base, type}) {
            var method = owner.getMethod(name);
            for (String result : new String[]{null, "", "ok", "okay"})
                System.out.print("/" + v.forExecutables().validateReturnValue(bean, method, result).size());
        }
        System.out.println();
    }
    static void check(Validator v) throws Exception {
        inspect(v, new Derived(), Base.class, "read");
        inspect(v, new Derived(), Base.class, "write");
        inspect(v, new Implementation(), Contract.class, "get");
    }
    public static void main(String[] args) throws Exception {
        String xml = """
<constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
  <bean class="example.ValidationMappingInheritanceProbe$Base"/>
  <bean class="example.ValidationMappingInheritanceProbe$Derived" ignore-annotations="false"/>
  <bean class="example.ValidationMappingInheritanceProbe$Contract" ignore-annotations="false">
    <method name="get" ignore-annotations="true">
      <return-value><constraint annotation="jakarta.validation.constraints.Size"><element name="min">3</element></constraint></return-value>
    </method>
  </bean>
</constraint-mappings>
""";
        String childOnly = """
<constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
  <bean class="example.ValidationMappingInheritanceProbe$Derived" ignore-annotations="false">
    <method name="write" ignore-annotations="true">
      <return-value><constraint annotation="jakarta.validation.constraints.Size"><element name="min">3</element></constraint></return-value>
    </method>
  </bean>
  <bean class="example.ValidationMappingInheritanceProbe$Implementation" ignore-annotations="false">
    <method name="get" ignore-annotations="true">
      <return-value><constraint annotation="jakarta.validation.constraints.NotBlank"/></return-value>
    </method>
  </bean>
</constraint-mappings>
""";
        try (var full = Validation.buildDefaultValidatorFactory();
             var plain = Validation.byDefaultProvider().configure().ignoreXmlConfiguration().buildValidatorFactory();
             var child = Validation.byDefaultProvider().configure().ignoreXmlConfiguration()
                 .addMapping(new ByteArrayInputStream(childOnly.getBytes(StandardCharsets.UTF_8)))
                 .buildValidatorFactory();
             var partial = Validation.byDefaultProvider().configure().ignoreXmlConfiguration()
                 .addMapping(new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8)))
                 .buildValidatorFactory()) {
            check(full.getValidator());
            check(plain.getValidator());
            check(partial.usingContext().getValidator());
            check(child.getValidator());
            check(full.getValidator());
        }
    }
}
