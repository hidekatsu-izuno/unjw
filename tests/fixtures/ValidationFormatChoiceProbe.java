import jakarta.validation.*;
import jakarta.validation.constraints.*;
import java.util.*;

public class ValidationFormatChoiceProbe {
    @Min(value=7, message="${formatter.format(validatedValue < 0 ? 'minus,%03d' : '%02d', validatedValue < 0 ? -validatedValue : validatedValue)}")
    int amount;
    @Size(min=4, message="${formatter.format('%s/%d/%b', empty validatedValue ? 'n,a' : 'ok', empty validatedValue ? min : min + 1, empty validatedValue)}")
    String title;
    public static class Entry {
        int reads, decisions;
        public boolean isSelected() { decisions++; return false; }
        public boolean isAvailable() { return true; }
        public long getCount() { reads++; return 35; }
        public long getUnused() { throw new AssertionError("inactive branch"); }
    }
    @Null(message="${formatter.format('%04d/%s', validatedValue.available ? validatedValue.count : validatedValue.unused, validatedValue.available ? true ? 'Y' : 'N' : 'X')}"
            + "|${formatter.format('%b/%b', not false or validatedValue.missing, false and validatedValue.missing)}"
            + "|${formatter.format('%s', validatedValue.selected and false ? 'X' : 'ok')}")
    Entry entry = new Entry();

    public static void main(String[] args) {
        Locale.setDefault(Locale.US);
        try (var factory = Validation.buildDefaultValidatorFactory()) {
            var bean = new ValidationFormatChoiceProbe();
            for (int n : new int[] {-3, 2}) {
                bean.amount = n;
                bean.title = n < 0 ? "" : "hi";
                var rows = new ArrayList<String>();
                for (var failure : factory.getValidator().validate(bean))
                    rows.add(failure.getPropertyPath() + "/" + failure.getMessage());
                Collections.sort(rows);
                for (var row : rows) System.out.println(row);
                System.out.println("reads/" + bean.entry.reads + "/" + bean.entry.decisions);
            }
        }
    }
}
