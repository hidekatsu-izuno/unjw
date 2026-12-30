package example;

import jakarta.validation.*;
import jakarta.validation.constraints.*;
import java.io.ByteArrayInputStream;
import java.nio.charset.StandardCharsets;
import java.util.Objects;

public class ValidationMappingAliasProbe {
    public static class First { String text = null; }
    public static class Second { String text = " "; }
    public static class Third { String text = ""; }

    static ValidatorFactory factory(Class<?> bean, Class<?> rule) {
        String xml = """
                <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
                  <bean class="%s"><field name="text"><constraint annotation="%s"/></field></bean>
                </constraint-mappings>
                """.formatted(bean.getName(), rule.getName());
        return Validation.byDefaultProvider().configure().addMapping(
                new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8))).buildValidatorFactory();
    }

    static ValidatorFactory forwarded(Class<?> owner, Class<?> constraint, boolean enabled) {
        Class<?> alias = owner;
        Class<?> check = constraint;
        if (!enabled) throw new AssertionError();
        return factory(alias, check);
    }

    static ValidatorFactory checked(Class<?> owner, Class<?> constraint) {
        return factory(Objects.requireNonNull(owner, "owner"), Objects.requireNonNull(constraint));
    }

    static void inspect(ValidatorFactory factory, Object bean) {
        try (factory) {
            var errors = factory.getValidator().validate(bean);
            if (errors.size() != 1) throw new AssertionError(errors.size());
            System.out.println(errors.iterator().next().getConstraintDescriptor()
                    .getAnnotation().annotationType().getSimpleName());
        }
    }

    public static void main(String[] args) {
        inspect(forwarded(First.class, NotNull.class, true), new First());
        inspect(checked(Second.class, NotBlank.class), new Second());
        inspect(checked(Third.class, NotEmpty.class), new Third());
        try {
            checked(null, NotNull.class);
            throw new AssertionError();
        } catch (NullPointerException expected) {
            System.out.println(expected.getMessage());
        }
    }
}
