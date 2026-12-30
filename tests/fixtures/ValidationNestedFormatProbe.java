import jakarta.validation.Validation;
import jakarta.validation.MessageInterpolator;
import jakarta.validation.constraints.Null;
import java.util.Locale;

public class ValidationNestedFormatProbe {
    public static class Entry {
        String trace = "";
        public String getPattern() { trace += "P"; return "[%04d]"; }
        public String getAbsent() { trace += "N"; return null; }
        public int getCount() { trace += "C"; return 12; }
    }

    @Null(message="${formatter.format('outer=%s', formatter.format(validatedValue.pattern, validatedValue.count))}"
            + "| ${formatter.format(formatter.format('%%0%dd', 3), validatedValue.count)}"
            + "| ${formatter.format('%s', 'item') += formatter.format('%02d', 7)}"
            + "| ${formatter.format('%s', formatter.format(validatedValue.absent, validatedValue.count))}"
            + "| ${formatter.format('a=%s', formatter.format('%d', 'bad'))}"
            + "| ${formatter [ 'format' ] ('%04d', 12)}"
            + "| ${formatter[\"format\"]('%s', 'ok')}"
            + "| ${formatter . format ('%02d', 7)}")
    Entry entry = new Entry();

    static final class Delegate implements MessageInterpolator {
        final MessageInterpolator base;
        Delegate(MessageInterpolator base) { this.base = base; }
        public String interpolate(String message, Context context) {
            return interpolate(message, context, Locale.US);
        }
        public String interpolate(String message, Context context, Locale locale) {
            return base.interpolate("dynamic/" + message, context, locale);
        }
    }

    public static void main(String[] args) {
        Locale.setDefault(Locale.US);
        try (var factory = Validation.buildDefaultValidatorFactory()) {
            var bean = new ValidationNestedFormatProbe();
            for (var failure : factory.getValidator().validate(bean))
                System.out.println(failure.getMessage());
            System.out.println(bean.entry.trace);
            bean.entry.trace = "";
            var dynamic = factory.usingContext()
                    .messageInterpolator(new Delegate(factory.getMessageInterpolator())).getValidator();
            for (var failure : dynamic.validate(bean))
                System.out.println(failure.getMessage());
            System.out.println(bean.entry.trace);
        }
    }
}
