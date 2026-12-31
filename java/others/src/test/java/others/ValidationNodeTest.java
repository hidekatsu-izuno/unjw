// SPDX-License-Identifier: Apache-2.0
package others;

import java.lang.annotation.*;
import java.util.*;
import java.util.stream.Collectors;
import jakarta.validation.*;
import jakarta.validation.constraints.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;
import static others.InvocationEvidence.observed;

public class ValidationNodeTest {
    @Constraint(validatedBy = Check.class)
    @Retention(RetentionPolicy.RUNTIME) @Target(ElementType.TYPE)
    public @interface HasCells {
        String message() default "invalid";
        Class<?>[] groups() default {};
        Class<? extends Payload>[] payload() default {};
    }

    @HasCells public record Table(List<List<String>> rows) {}

    public static class Check implements ConstraintValidator<HasCells, Table> {
        @SuppressWarnings("deprecation")
        public boolean isValid(Table table, ConstraintValidatorContext c) {
            if (table == null || !table.rows.isEmpty()) return true;
            c.disableDefaultConstraintViolation();
            c.buildConstraintViolationWithTemplate("root").addContainerElementNode("row", List.class, 0)
                    .addPropertyNode("id").addConstraintViolation();
            c.buildConstraintViolationWithTemplate("nested").addPropertyNode("rows")
                    .addContainerElementNode("row", List.class, 0)
                    .addContainerElementNode("cell", List.class, 0).addConstraintViolation();
            c.buildConstraintViolationWithTemplate("bean").addPropertyNode("rows")
                    .addContainerElementNode("row", List.class, 0).addBeanNode().addConstraintViolation();
            c.buildConstraintViolationWithTemplate("iterable property").addPropertyNode("rows")
                    .addContainerElementNode("row", List.class, 0).inIterable().addPropertyNode("id")
                    .addConstraintViolation();
            c.buildConstraintViolationWithTemplate("iterable bean").addPropertyNode("rows")
                    .addContainerElementNode("row", List.class, 0).inIterable().addBeanNode().addConstraintViolation();
            c.buildConstraintViolationWithTemplate("iterable element").addPropertyNode("rows")
                    .addContainerElementNode("row", List.class, 0).inIterable()
                    .addContainerElementNode("cell", List.class, 0).addConstraintViolation();
            c.buildConstraintViolationWithTemplate("leaf").addPropertyNode("rows").addBeanNode()
                    .inIterable().addConstraintViolation();
            c.buildConstraintViolationWithTemplate("legacy").addPropertyNode("rows").addNode("size")
                    .addConstraintViolation();
            c.buildConstraintViolationWithTemplate("defined bean").addPropertyNode("rows").addPropertyNode("part").inIterable()
                    .atIndex(3).addBeanNode().addConstraintViolation();
            c.buildConstraintViolationWithTemplate("defined item").addPropertyNode("rows").addPropertyNode("part").inIterable()
                    .atIndex(3).addContainerElementNode("cell", List.class, 0).addConstraintViolation();
            c.buildConstraintViolationWithTemplate("list bean").addPropertyNode("rows").addPropertyNode("part")
                    .inIterable().addBeanNode().addConstraintViolation();
            c.buildConstraintViolationWithTemplate("list item").addPropertyNode("rows").addPropertyNode("part")
                    .inIterable().addContainerElementNode("cell", List.class, 0).addConstraintViolation();
            c.buildConstraintViolationWithTemplate("list property").addPropertyNode("rows").addPropertyNode("part")
                    .inIterable().addPropertyNode("next").addConstraintViolation();
            c.buildConstraintViolationWithTemplate("list legacy").addPropertyNode("rows").addPropertyNode("part")
                    .inIterable().addNode("next").addConstraintViolation();
            c.buildConstraintViolationWithTemplate("list").addPropertyNode("rows").addPropertyNode("part").inIterable().addConstraintViolation();
            return false;
        }
    }

    @Test void missingRowViolationsPreserveTheContainerAndIterableBoundaries() {
        try (var factory = Validation.buildDefaultValidatorFactory()) {
            var validator = factory.getValidator();
            assertTrue(validator.validate(new Table(List.of(List.of("x")))).isEmpty());
            var errors = validator.validate(new Table(List.of()));
            var paths = errors.stream().collect(Collectors.toMap(ConstraintViolation::getMessage,
                    error -> error.getPropertyPath().toString()));
            assertEquals(Map.ofEntries(
                    Map.entry("root", "row.id"), Map.entry("nested", "rows.row.cell"),
                    Map.entry("bean", "rows.row"), Map.entry("iterable property", "rows[].row.id"),
                    Map.entry("iterable bean", "rows[].row"), Map.entry("iterable element", "rows[].row.cell"),
                    Map.entry("leaf", "rows[]"), Map.entry("legacy", "rows.size"),
                    Map.entry("defined bean", "rows[3].part"), Map.entry("defined item", "rows[3].part.cell"),
                    Map.entry("list bean", "rows[].part"), Map.entry("list item", "rows[].part.cell"),
                    Map.entry("list property", "rows[].part.next"), Map.entry("list legacy", "rows[].part.next"),
                    Map.entry("list", "rows[].part")), paths);
        }
    }

    @Retention(RetentionPolicy.RUNTIME) @Target(ElementType.FIELD)
    @Constraint(validatedBy = {}) @ReportAsSingleViolation
    @NotBlank @Size(min = 2, max = 8)
    public @interface Identifier {
        String message() default "invalid identifier";
        Class<?>[] groups() default {};
        Class<? extends Payload>[] payload() default {};
        @OverridesAttribute.List({
                @OverridesAttribute(constraint = Size.class, name = "min"),
                @OverridesAttribute(constraint = Size.class, name = "max")})
        int length();
    }
    private static class Row { @Identifier(length = 4) String code; }

    @Test void bothSizeLimitsUseTheOverriddenLengthAndReportOneFailure() throws Exception {
        var overrides = Identifier.class.getMethod("length").getAnnotation(OverridesAttribute.List.class).value();
        assertEquals(List.of("min", "max"), Arrays.stream(overrides).map(OverridesAttribute::name).toList());
        try (var factory = Validation.buildDefaultValidatorFactory()) {
            var validator = factory.getValidator();
            var row = new Row();
            for (var code : List.of("", "abcd", "abc", "abcde")) {
                row.code = code;
                var errors = validator.validate(row);
                if (code.length() == 4) {
                    assertTrue(errors.isEmpty());
                    continue;
                }
                assertEquals(1, errors.size());
                var error = errors.iterator().next();
                var meta = error.getConstraintDescriptor();
                assertEquals("invalid identifier", error.getMessage());
                assertTrue(meta.isReportAsSingleViolation());
                observed(ReportAsSingleViolation.class, meta.getAnnotation().annotationType()
                        .getAnnotation(ReportAsSingleViolation.class));
                var size = meta.getComposingConstraints().stream()
                        .filter(d -> d.getAnnotation() instanceof Size).findFirst().orElseThrow();
                for (var attribute : overrides) assertEquals(4, size.getAttributes().get(attribute.name()));
            }
        }
    }
}
