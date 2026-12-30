package example;

import jakarta.validation.Payload;
import jakarta.validation.Validation;
import jakarta.validation.ValidatorFactory;
import jakarta.validation.valueextraction.Unwrapping;
import java.io.ByteArrayInputStream;
import java.nio.charset.StandardCharsets;

public class ValidationMappingGroupProbe {
    public interface Create {}
    public interface Update {}
    public interface Severity extends Payload {}
    public interface Warning extends Severity {}
    public static class Error implements Severity {}
    public static class Input {
        String name;
        Child child = new Child();
        java.util.Optional<String> optional = java.util.Optional.empty();
    }
    public static class Child {
        @jakarta.validation.constraints.NotNull(groups = Create.class) String first;
        @jakarta.validation.constraints.NotNull(groups = Update.class) String second;
    }

    private static ValidatorFactory factory(String rule) {
        return Validation.byDefaultProvider().configure().addMapping(
                new ByteArrayInputStream(rule.getBytes(StandardCharsets.UTF_8))).buildValidatorFactory();
    }

    private static ValidatorFactory group(boolean create) {
        Class<?> selected = create ? Create.class : Update.class;
        return factory("""
                <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
                  <bean class="example.ValidationMappingGroupProbe$Input">
                    <field name="name"><constraint annotation="jakarta.validation.constraints.NotNull">
                      <groups><value>%s</value></groups>
                    </constraint></field>
                  </bean>
                </constraint-mappings>
                """.formatted(selected.getName()));
    }

    private static class Roles {
        static final Class<?> EXTRACT = Unwrapping.Unwrap.class;
        static final Class<?> SKIP = Unwrapping.Skip.class;

        static Class<?> severity(boolean warning) {
            return warning ? Warning.class : Error.class;
        }

        static Class<?> group(boolean create) {
            return group(create, false);
        }

        static Class<?> group(boolean create, boolean invert) {
            if (invert) return group(!create);
            return create ? Create.class : Update.class;
        }
    }

    private static ValidatorFactory payload(boolean warning) {
        Class<?> selected = Roles.severity(warning);
        return factory("""
                <v:constraint-mappings xmlns:v="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
                  <v:bean class="example.ValidationMappingGroupProbe$Input">
                    <v:field name="name"><v:constraint annotation="jakarta.validation.constraints.NotNull">
                      <v:payload><v:value>%s</v:value></v:payload>
                    </v:constraint></v:field>
                  </v:bean>
                </v:constraint-mappings>
                """.formatted(selected.getName()));
    }

    private static ValidatorFactory unwrap(boolean enabled) {
        Class<?> policy = enabled ? Roles.EXTRACT : Roles.SKIP;
        return factory("""
                <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
                  <bean class="example.ValidationMappingGroupProbe$Input">
                    <field name="optional"><constraint annotation="jakarta.validation.constraints.NotNull">
                      <payload><value>%s</value></payload>
                    </constraint></field>
                  </bean>
                </constraint-mappings>
                """.formatted(policy.getName()));
    }

    private static ValidatorFactory conversion(boolean create) {
        Class<?> selected = Roles.group(create);
        return factory("<constraint-mappings xmlns='https://jakarta.ee/xml/ns/validation/mapping' version='3.1'>"
                + "<bean class='example.ValidationMappingGroupProbe$Input'><field name='child'>"
                + "<valid/><convert-group to='" + selected.getName() + "'/>"
                + "</field></bean></constraint-mappings>");
    }

    private static ValidatorFactory source(boolean create) {
        Class<?> selected = create ? Create.class : Update.class;
        return factory("""
                <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
                  <bean class="example.ValidationMappingGroupProbe$Input">
                    <field name="child"><valid/>
                      <convert-group from="%s" to="jakarta.validation.groups.Default"/>
                    </field>
                  </bean>
                </constraint-mappings>
                """.formatted(selected.getName()));
    }

    public static void main(String[] args) {
        var input = new Input();
        try (var create = group(true); var update = group(false);
             var warning = payload(true); var error = payload(false)) {
            for (var f : new ValidatorFactory[]{create, update, create}) {
                var v = f.getValidator();
                System.out.println(v.validate(input).size() + "/" + v.validate(input, Create.class).size()
                        + "/" + v.validate(input, Update.class).size());
            }
            for (var f : new ValidatorFactory[]{warning, error, warning}) {
                var violation = f.getValidator().validate(input).iterator().next();
                System.out.println(violation.getConstraintDescriptor().getPayload().iterator().next().getName());
            }
        }
        try (var extract = unwrap(true); var skip = unwrap(false)) {
            for (var f : new ValidatorFactory[]{extract, skip, extract}) {
                System.out.println("optional/" + f.getValidator().validate(input).size());
            }
        }
        try (var first = source(true); var second = source(false)) {
            for (var f : new ValidatorFactory[]{first, second, first}) {
                var v = f.getValidator();
                System.out.println(v.validate(input, Create.class).size() + "/"
                        + v.validate(input, Update.class).size());
            }
        }
        try (var first = conversion(true); var second = conversion(false)) {
            for (var f : new ValidatorFactory[]{first, second, first}) {
                var violations = f.getValidator().validate(input);
                System.out.println(violations.size() + "/" + violations.iterator().next().getPropertyPath());
            }
        }
    }
}
