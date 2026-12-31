// SPDX-License-Identifier: Apache-2.0
package others;

import java.lang.annotation.*;
import java.util.*;
import java.util.stream.Collectors;
import jakarta.validation.*;
import jakarta.validation.constraints.NotBlank;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

public class ValidationPathTest {
    @Target(ElementType.TYPE)
    @Retention(RetentionPolicy.RUNTIME)
    @Constraint(validatedBy = Paths.class)
    public @interface Check {
        String message() default "invalid";
        Class<?>[] groups() default {};
        Class<? extends Payload>[] payload() default {};
    }

    @Check public record Order(List<String> lines, Map<String, String> contacts) {}

    public static class Paths implements ConstraintValidator<Check, Order> {
        @Override @SuppressWarnings("deprecation")
        public boolean isValid(Order order, ConstraintValidatorContext context) {
            if (order == null) return true;
            assertThrows(ValidationException.class, () -> context.unwrap(String.class));
            context.disableDefaultConstraintViolation();
            boolean valid = true;
            for (int i = 0; i < order.lines.size(); i++) {
                if (!order.lines.get(i).isBlank()) continue;
                valid = false;
                context.buildConstraintViolationWithTemplate("blank")
                        .addPropertyNode("lines").addContainerElementNode("<item>", List.class, 0)
                        .inIterable().atIndex(i).addConstraintViolation();
                context.buildConstraintViolationWithTemplate("row")
                        .addPropertyNode("lines").addBeanNode().inContainer(List.class, 0)
                        .inIterable().atIndex(i).addConstraintViolation();
            }
            for (var pair : order.contacts.entrySet()) {
                if (!pair.getValue().isBlank()) continue;
                valid = false;
                context.buildConstraintViolationWithTemplate("contact").addPropertyNode("contacts")
                        .addPropertyNode("address").inIterable().atKey(pair.getKey())
                        .addPropertyNode("street").addConstraintViolation();
            }
            if (order.lines.isEmpty()) {
                valid = false;
                context.buildConstraintViolationWithTemplate("empty")
                        .addNode("lines").addNode("size").addConstraintViolation();
            }
            return valid;
        }
    }

    @Test void indexedAndKeyedViolationsIdentifyTheOffendingEntry() {
        try (var factory = Validation.buildDefaultValidatorFactory()) {
            var validator = factory.getValidator();
            var order = new Order(List.of("ok", ""), Map.of("home", " "));
            var failures = validator.validate(order);
            var paths = failures.stream().collect(Collectors.toMap(ConstraintViolation::getMessage,
                    v -> v.getPropertyPath().toString()));
            assertEquals(Map.of("blank", "lines[1].<item>", "row", "lines[1]",
                    "contact", "contacts[home].address.street"), paths);
            var blank = failures.stream().filter(v -> v.getMessage().equals("blank")).findFirst().orElseThrow();
            var nodes = blank.getPropertyPath().iterator();
            assertEquals("lines", nodes.next().getName());
            Path.Node element = nodes.next();
            assertEquals(1, element.getIndex());
            assertTrue(element.toString().contains("<item>"));
            assertEquals(List.class, element.as(Path.ContainerElementNode.class).getContainerClass());
            assertSame(order, blank.getInvalidValue());
            assertThrows(ValidationException.class, () -> blank.unwrap(String.class));
            assertThrows(ValidationException.class, () -> blank.getConstraintDescriptor().unwrap(String.class));
            assertTrue(validator.validate(new Order(List.of("ok"), Map.of())).isEmpty());
            assertEquals("lines.size", validator.validate(new Order(List.of(), Map.of())).iterator()
                    .next().getPropertyPath().toString());
        }
    }

    public static class Name { @NotBlank String value = ""; }
    public static class Parent { @Valid Name child = new Name(); }

    @Test void traversalCanSuppressCascadeWithoutHidingProperty() {
        try (var factory = Validation.buildDefaultValidatorFactory()) {
            var delegate = factory.getTraversableResolver();
            var visited = new ArrayList<String>();
            var gate = new TraversableResolver() {
                public boolean isReachable(Object bean, Path.Node node, Class<?> root, Path path, ElementType location) {
                    visited.add("read:" + node.getName());
                    return delegate.isReachable(bean, node, root, path, location);
                }
                public boolean isCascadable(Object bean, Path.Node node, Class<?> root, Path path, ElementType location) {
                    visited.add("cascade:" + node.getName());
                    return delegate.isCascadable(bean, node, root, path, location) && !"child".equals(node.getName());
                }
            };
            var parent = new Parent();
            var validator = factory.usingContext().traversableResolver(gate).getValidator();
            assertTrue(validator.validate(parent).isEmpty());
            assertEquals(List.of("read:child", "cascade:child"), visited);
            var violations = factory.getValidator().validate(parent);
            assertEquals("child.value", violations.iterator().next().getPropertyPath().toString());
        }
    }
}
