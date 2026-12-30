package example;

import example.ValidationMappingArraysProbe.Rule;
import jakarta.validation.Validation;
import static example.ValidationMappingArraysProbe.Mode.*;

// Only compiled for the reference JVM. Hibernate Validator 9.1.6.Final
// casts primitive arrays to Object[] when binding XML elements.
public class ValidationMappingArraysReference {
    public static class First {
        @Rule(parts = {""}, numbers = {5, -4, 5}, labels = {"A", "B&字", "A"}, modes = {BLUE, RED},
                flags = {true, false}, chars = '字', bytes = -128, shorts = 32767,
                wide = Long.MIN_VALUE, weights = 1.5f, factor = 0.125, limit = 5)
        String text;
    }
    public static class Second {
        @Rule(parts = {}, numbers = Integer.MIN_VALUE, labels = {"A", "😀", "A"}, modes = {RED, RED},
                flags = {false, false}, chars = 'z', bytes = 127, shorts = -32768,
                wide = Long.MAX_VALUE, weights = -0.0f, factor = -3.5, limit = 2)
        String text;
    }
    public static class Third {
        @Rule(parts = {""}, numbers = {5, -4, 5}, labels = {"A", "C", "A"}, modes = {BLUE, RED},
                flags = {true, false}, chars = '字', bytes = -128, shorts = 32767,
                wide = Long.MIN_VALUE, weights = 1.5f, factor = 0.125, limit = 7)
        String text;
    }
    public static void main(String[] args) {
        try (var factory = Validation.buildDefaultValidatorFactory()) {
            for (Object row : new Object[]{new First(), new Second(), new Third(), new First()})
                ValidationMappingArraysProbe.inspect(factory, row);
        }
    }
}
