// SPDX-License-Identifier: Apache-2.0
package others;

import java.lang.annotation.*;
import java.util.*;
import java.util.stream.Collectors;
import jakarta.validation.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

public class ValidationContainerTest {
    @Target(ElementType.TYPE)
    @Retention(RetentionPolicy.RUNTIME)
    @Constraint(validatedBy = Check.class)
    public @interface Complete {
        String message() default "incomplete";
        Class<?>[] groups() default {};
        Class<? extends Payload>[] payload() default {};
    }

    @Complete public record Sheet(List<List<String>> rows, List<String> labels) {}

    public static class Check implements ConstraintValidator<Complete, Sheet> {
        public boolean isValid(Sheet sheet, ConstraintValidatorContext context) {
            if (sheet == null) return true;
            boolean valid = true;
            context.disableDefaultConstraintViolation();
            if (sheet.rows.isEmpty()) {
                context.buildConstraintViolationWithTemplate("no rows")
                        .addPropertyNode("rows").addContainerElementNode("<row>", List.class, 0)
                        .addConstraintViolation();
                valid = false;
            }
            for (int i = 0; i < sheet.rows.size(); i++) {
                var row = sheet.rows.get(i);
                if (row == null) {
                    context.buildConstraintViolationWithTemplate("null row")
                            .addPropertyNode("rows").addContainerElementNode("<row>", List.class, 0)
                            .inIterable().atIndex(i).addBeanNode().addConstraintViolation();
                    valid = false;
                    continue;
                }
                for (int j = 0; j < row.size(); j++) {
                    if (!row.get(j).isBlank()) continue;
                    context.buildConstraintViolationWithTemplate("blank cell")
                            .addPropertyNode("rows").addContainerElementNode("<row>", List.class, 0)
                            .inIterable().atIndex(i).addContainerElementNode("<cell>", List.class, 0)
                            .inIterable().atIndex(j).addConstraintViolation();
                    valid = false;
                }
                if (i >= sheet.labels.size()) {
                    context.buildConstraintViolationWithTemplate("missing label")
                            .addPropertyNode("rows").addContainerElementNode("<row>", List.class, 0)
                            .inIterable().atIndex(i).addPropertyNode("label").addConstraintViolation();
                    valid = false;
                }
            }
            if (sheet.labels.stream().anyMatch(String::isBlank)) {
                context.buildConstraintViolationWithTemplate("blank label")
                        .addPropertyNode("labels").addContainerElementNode("<label>", List.class, 0)
                        .inIterable().addConstraintViolation();
                valid = false;
            }
            return valid;
        }
    }

    private Map<String, String> failures(Sheet sheet) {
        try (var factory = Validation.buildDefaultValidatorFactory()) {
            return factory.getValidator().validate(sheet).stream().collect(Collectors.toMap(
                    ConstraintViolation::getMessage, v -> v.getPropertyPath().toString()));
        }
    }

    @Test void nestedCellAndMissingLabelHaveDifferentPaths() {
        var rows = List.of(List.of("a"), List.of("b", "c", ""));
        assertEquals(Map.of("blank cell", "rows[1].<row>[2].<cell>",
                "missing label", "rows[1].<row>.label"), failures(new Sheet(rows, List.of("one"))));
    }

    @Test void emptyCollectionAndUnindexedFailureAreDistinguishable() {
        assertEquals(Map.of("no rows", "rows.<row>", "blank label", "labels[].<label>"),
                failures(new Sheet(List.of(), List.of(" "))));
    }

    @Test void nullRowIsReportedAtItsOwnIndex() {
        assertEquals(Map.of("null row", "rows[0].<row>"),
                failures(new Sheet(Collections.singletonList(null), List.of("one"))));
    }

    @Test void populatedSheetHasNoViolations() {
        assertTrue(failures(new Sheet(List.of(List.of("a", "b")), List.of("row"))).isEmpty());
    }
}
