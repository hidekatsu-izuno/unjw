import jakarta.validation.*;
import jakarta.validation.constraints.*;
import java.util.*;

public class ValidationFormatSourceProbe {
    public static class Entry {
        String trace = "";
        public String getPattern() { trace += "P"; return "[%04d]"; }
        public String getAbsent() { trace += "N"; return null; }
        public int getCount() { trace += "C"; return 12; }
        public String getUnused() { throw new AssertionError("unexpected getter"); }
    }
    @Null(message="${formatter.format(validatedValue.pattern, validatedValue.count)}"
            + "| ${formatter.format(validatedValue.absent, validatedValue.count)}"
            + "| ${formatter.format(validatedValue.count, 123)}"
            + "| ${formatter.format(true ? validatedValue.pattern : validatedValue.unused, validatedValue.count)}")
    Entry entry = new Entry();
    @Null(message="${formatter.format(validatedValue, 9)}")
    String pattern = "n=%02d";
    public static void main(String[] args) {
        Locale.setDefault(Locale.US);
        try (var f = Validation.buildDefaultValidatorFactory()) {
            var bean = new ValidationFormatSourceProbe();
            var rows = new ArrayList<String>();
            for (var v : f.getValidator().validate(bean)) rows.add(v.getPropertyPath()+"/"+v.getMessage());
            Collections.sort(rows);
            for (String row : rows) System.out.println(row);
            System.out.println(bean.entry.trace);
        }
    }
}
