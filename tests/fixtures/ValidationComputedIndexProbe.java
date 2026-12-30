import jakarta.validation.*;
import java.lang.annotation.*;
import java.util.*;

public class ValidationComputedIndexProbe {
    @Retention(RetentionPolicy.RUNTIME)
    @Constraint(validatedBy = Reject.class)
    public @interface Display {
        String message() default
            "${validatedValue.names[validatedValue.key]}|"
            + "${validatedValue.names[validatedValue.slot]}|"
            + "${validatedValue.labels[validatedValue.slot]}|"
            + "${validatedValue.values[validatedValue.slot]}|"
            + "${validatedValue.erased[validatedValue.slot]}|"
            + "${validatedValue.names[validatedValue.labels[0]]}|"
            + "${validatedValue.values[validatedValue.slot] == 23 ? 'hit' : 'miss'}|"
            + "${validatedValue.names[validatedValue.slot + 0]}|"
            + "${validatedValue.labels[1 - validatedValue.slot]}|"
            + "${validatedValue.values[(validatedValue.slot + offset) mod 2]}|"
            + "${validatedValue.values[validatedValue.slot div 2]}|"
            + "${validatedValue.names[validatedValue.labels[(validatedValue.slot + 1) % 2]]}|"
            + "${validatedValue.values[validatedValue.offsets['a]b'] + 1]}|"
            + "${validatedValue . values [ 1 - 1 ]}|"
            + "${validatedValue [ 'names' ] [ 'left' ]}|"
            + "${validatedValue.values[1 - 1]}|"
            + "${validatedValue.names['slot]' += validatedValue.slot]}|"
            + "${validatedValue.names[validatedValue.slot == 1 ? 'left' : 'right']}|"
            + "${validatedValue.names[validatedValue.slot == 1]}|"
            + "${validatedValue.names[validatedValue.slot == 1 ? offset : 1]}|"
            + "${validatedValue.labels[validatedValue.slot == 0 ? 1 : 0]}|"
            + "${validatedValue.values[validatedValue.slot == 1 ? 1 : 0]}|"
            + "${validatedValue.absent[validatedValue.slot == 0 ? 1 : 0]}|"
            + "${validatedValue.absent[validatedValue.slot + 1]}";
        int offset() default 1;
        Class<?>[] groups() default {};
        Class<? extends Payload>[] payload() default {};
    }
    public static class Reject implements ConstraintValidator<Display, Row> {
        public boolean isValid(Row value, ConstraintValidatorContext ctx) { return false; }
    }
    @Display(offset = 1)
    public static class Row {
        String trace = "";
        int slot;
        public String getKey() { trace += "k"; return "left"; }
        public int getSlot() { trace += "i"; return slot; }
        public Map<String,Integer> getOffsets() { trace += "o"; return Map.of("a]b", 0); }
        public Map<Object,String> getNames() {
            trace += "m";
            return Map.of("left","L", 1,"int", 1L,"long", "right","R",
                    "slot]0", "zero", "slot]1", "one", true, "yes", false, "no");
        }
        public List<String> getLabels() { trace += "l"; return List.of("right", "left"); }
        public int[] getValues() { trace += "v"; return new int[]{17,23}; }
        public Object getErased() { trace += "e"; return new String[]{"a","b"}; }
        public List<String> getAbsent() { trace += "n"; return null; }
    }
    public static void main(String[] args) {
        try (var factory = Validation.buildDefaultValidatorFactory()) {
            var validator = factory.getValidator();
            for (int slot : new int[]{1, 0, -1, 2}) {
                Row row = new Row();
                row.slot = slot;
                for (var violation : validator.validate(row))
                    System.out.println(violation.getMessage() + "/" + row.trace);
            }
        }
    }
}
