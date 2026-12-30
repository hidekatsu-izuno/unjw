import jakarta.validation.*;
import jakarta.validation.constraints.*;
import java.util.Locale;

public class ValidationFormatConcatProbe {
    public static class Entry {
        int reads;
        public String getName() { return "x" + ++reads; }
        public String getMissing() { return null; }
        public int getCount() { return 3; }
        public String getUnused() { throw new AssertionError("inactive branch"); }
    }

    @Null(message="${formatter.format('%' += 's:' += '%02d', 'a+=' += validatedValue.name += '/' += validatedValue.name, validatedValue.count)}"
            + "|${formatter.format('%s', validatedValue.count > 0 ? 'value=' += (validatedValue.count + 2) : validatedValue.unused)}"
            + "|${formatter.format('%b', 'n=' += validatedValue.count == 'n=3')}"
            + "|${'n=' += validatedValue.count eq 'n=3' ? 'eq' : 'ne'}"
            + "|${formatter.format('%s', 'a' += null += validatedValue.missing += 'z')}"
            + "|${formatter.format('%s', 'a' += (validatedValue.count == 3 ? 'true' : 'false'))}")
    Entry entry = new Entry();

    @Size(min=5, message="${formatter.format('%s/%d', 'min=' += min += ':' += validatedValue, min)}")
    String name = "a";

    public static void main(String[] args) {
        Locale.setDefault(Locale.US);
        try (var factory = Validation.buildDefaultValidatorFactory()) {
            var bean = new ValidationFormatConcatProbe();
            for (String property : new String[]{"entry", "name"}) {
                for (var failure : factory.getValidator().validateProperty(bean, property))
                    System.out.println(property + "/" + failure.getMessage());
            }
            System.out.println("reads/" + bean.entry.reads);
        }
    }
}
