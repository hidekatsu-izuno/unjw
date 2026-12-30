package example;

import jakarta.validation.Validation;
import jakarta.validation.ValidatorFactory;
import jakarta.validation.constraints.NotBlank;
import jakarta.validation.constraints.NotNull;
import java.io.ByteArrayInputStream;
import java.nio.charset.StandardCharsets;

public class ValidationMappingConstantProbe {
    public static class Input {
        String text = "";
    }

    public static class OtherInput {
        String text = " ";
    }

    public static class AliasInput {
        String text = "";
    }

    private static class Types {
        static Class<?> alias() { return AliasInput.class; }
        static final Class<?> NONEMPTY = jakarta.validation.constraints.NotEmpty.class;
        static Class<?> input() { return OtherInput.class; }
        static Class<?> constraint() { return CONTENT; }
        static Class<?> constraint(int unused) { throw new AssertionError(); }
        static Class<?> forward() { return constraint(); }
        static final Class<?> BEAN = Input.class;
        static final Class<?> REQUIRED = NotNull.class;
        static final Class<?> CONTENT = NotBlank.class;
    }

    private static class Aliases {
        static final Class<?> input = Types.alias();
        static final Class<?> input() { return input; }
        static final Class<?> CONTENT = Types.NONEMPTY;
        static final Class<?> FORWARDED = Types.forward();
    }

    private static ValidatorFactory factory(Class<?> bean, Class<?> constraint) {
        String xml = """
                <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
                  <bean class="%s">
                    <field name="text"><constraint annotation="%s"/></field>
                  </bean>
                </constraint-mappings>
                """.formatted(bean.getName(), constraint.getName());
        return Validation.byDefaultProvider().configure().addMapping(
                new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8))).buildValidatorFactory();
    }

    public static class ModuleInput { String text = null; }
    public static class ModuleDirectInput { String text = " "; }
    public static class UnnamedInput { String text = null; }

    public static class ContextInput { String text = null; }

    public static class CheckedInput { String text = " "; }

    public static class DirectInput { String text = null; }

    public static class LoadedInput { String text = null; }

    public static class NamedInput {
        String text = "";
    }

    private static ValidatorFactory byName(String beanName, String ruleName) throws ClassNotFoundException {
        Class<?> rule = Class.forName(ruleName);
        return factory(Class.forName(beanName), rule);
    }

    public static void main(String[] args) throws ClassNotFoundException {
        var input = new Input();
        var bean = Types.BEAN;
        try (var first = factory(bean, Types.REQUIRED);
             var second = factory(Types.BEAN, Types.CONTENT)) {
            for (var f : new ValidatorFactory[]{first, second, first}) {
                var v = f.getValidator();
                var property = v.getConstraintsForClass(Input.class).getConstraintsForProperty("text");
                var descriptor = property.getConstraintDescriptors().iterator().next();
                System.out.println(descriptor.getAnnotation().annotationType().getName()
                        + "/" + v.validate(input).size());
            }
        }
        var type = Types.input();
        try (var selected = factory(type, Types.forward())) {
            System.out.println("getter/" + selected.getValidator().validate(new OtherInput()).size());
        }
        try (var alias = factory(Aliases.input(), Aliases.CONTENT);
             var forwarded = factory(Aliases.input, Aliases.FORWARDED)) {
            System.out.println("aliases/" + alias.getValidator().validate(new AliasInput()).size()
                    + "/" + forwarded.getValidator().validate(new AliasInput()).size());
        }
        try (var named = byName("example.ValidationMappingConstantProbe$NamedInput",
                "jakarta.validation.constraints.NotBlank")) {
            System.out.println("byName/" + named.getValidator().validate(new NamedInput()).size());
        }
        try (var loaded = factory(Class.forName("example.ValidationMappingConstantProbe$LoadedInput",
                false, ValidationMappingConstantProbe.class.getClassLoader()), Types.REQUIRED)) {
            System.out.println("loader/" + loaded.getValidator().validate(new LoadedInput()).size());
        }
        var loader = ValidationMappingConstantProbe.class.getClassLoader();
        try (var direct = factory(loader.loadClass("example.ValidationMappingConstantProbe$DirectInput"),
                loader.loadClass("jakarta.validation.constraints.NotNull"))) {
            System.out.println("direct/" + direct.getValidator().validate(new DirectInput()).size());
        }
        try (var ctx = factory(Thread.currentThread().getContextClassLoader().loadClass(
                "example.ValidationMappingConstantProbe$ContextInput"),
                Class.forName("jakarta.validation.constraints.NotNull", false,
                        Thread.currentThread().getContextClassLoader()))) {
            System.out.println("context/" + ctx.getValidator().validate(new ContextInput()).size());
        }
        String binary = "example.ValidationMappingConstantProbe$ModuleInput";
        if (Class.forName(String.class.getModule(), binary) != null)
            throw new AssertionError("wrong module accepted");
        var module = ValidationMappingConstantProbe.class.getModule();
        try (var loaded = factory(Class.forName(module, binary), Types.REQUIRED)) {
            System.out.println("module/" + loaded.getValidator().validate(new ModuleInput()).size());
        }
        try (var direct = factory(Class.forName(ValidationMappingConstantProbe.class.getModule(),
                    "example.ValidationMappingConstantProbe$ModuleDirectInput"), Types.CONTENT)) {
            System.out.println("module-direct/" + direct.getValidator().validate(new ModuleDirectInput()).size());
        }
        try (var unnamed = factory(Class.forName(loader.getUnnamedModule(),
                    "example.ValidationMappingConstantProbe$UnnamedInput"), Types.REQUIRED)) {
            System.out.println("unnamed/" + unnamed.getValidator().validate(new UnnamedInput()).size());
        }
        try (var checked = factory(CheckedInput.class, Class.forName("jakarta.validation.constraints.NotBlank")
                .asSubclass(java.lang.annotation.Annotation.class))) {
            System.out.println("checked/" + checked.getValidator().validate(new CheckedInput()).size());
        }
        try {
            Class.forName("java.lang.String").asSubclass(java.lang.annotation.Annotation.class);
            throw new AssertionError("missing runtime type check");
        } catch (ClassCastException expected) {
            System.out.println("invalid/rejected");
        }
    }
}
