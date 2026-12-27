import jakarta.validation.*;
import jakarta.validation.constraints.*;
import java.util.Locale;

public class ValidationDynamicTemplateProbe {
    public static class Value {
        boolean trace;
        int calls;
        public String toString() { return (trace ? "v" + ++calls : "v") + "/{min}/${validatedValue}"; }
    }
    static class Form {
        @Null Value object = new Value();
        @NotNull String missing;
        @Size(min=4) String text = "X";
        public void submit(@Size(min=5, max=7) String text) {}
    }
    static class Delegate implements MessageInterpolator {
        final MessageInterpolator base;
        Delegate(MessageInterpolator base) { this.base = base; }
        public String interpolate(String template, Context context) {
            Object value = context.getValidatedValue();
            String prefix = value instanceof String ? "{min}/${min}/${ min }/{max}" : "other";
            String dynamic = prefix + "=${validatedValue}|${ validatedValue }|\\${validatedValue}|{unknown}";
            dynamic += "|\\{field\\}|\\\\{field}|${field}|{nested}";
            String invalid = "\\{field} | {field} | ${validatedValue}";
            String raw = base.interpolate(invalid, context, Locale.US);
            if (!invalid.equals(raw)) throw new AssertionError(raw);
            return base.interpolate(dynamic, context, Locale.US);
        }
        public String interpolate(String template, Context context, Locale locale) {
            throw new AssertionError();
        }
    }
    public static void main(String[] args) throws Exception {
        var config = Validation.byDefaultProvider().configure();
        config.messageInterpolator(new Delegate(config.getDefaultMessageInterpolator()));
        try (var factory = config.buildValidatorFactory()) {
            var form = new Form();
            // With an argument, also expose EL-provider-specific toString calls.
            form.object.trace = args.length > 0;
            var validator = factory.getValidator();
            for (String field : new String[]{"object", "missing", "text"}) {
                for (var violation : validator.validateProperty(form, field))
                    System.out.println(violation.getMessage());
            }
            var method = Form.class.getMethod("submit", String.class);
            for (var violation : validator.forExecutables().validateParameters(form, method, new Object[]{"🌏"}))
                System.out.println(violation.getMessage());
            if (form.object.trace) System.out.println(form.object.calls);
        }
    }
}
