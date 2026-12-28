import jakarta.validation.*;
import jakarta.validation.constraints.*;
import java.util.Locale;

public class ValidationDynamicElProbe {
    public static class Child {
        int calls;
        public int getCode() { return 7; }
        public int forbidden() { return ++calls; }
    }
    public static class Form {
        @Null Child nested = new Child();
        @NotNull String missing;
        @Size(min=4, max=7) String text = "3";
        @Min(10) int count = 5;
        public void submit(@Size(min=5, max=9) String text) {}
    }
    static class Delegate implements MessageInterpolator {
        final MessageInterpolator base;
        Delegate(MessageInterpolator base) { this.base = base; }
        public String interpolate(String template, Context context) {
            Object value = context.getValidatedValue();
            String expr = value == null ? "${empty validatedValue ? 'none' : 'x'}"
                : value instanceof Child ? "${validatedValue.code + 1}|${validatedValue.forbidden()}"
                    + "|${formatter.format('%s',validatedValue.forbidden())}"
                    + "|${validatedValue['code']}|${1 + validatedValue.forbidden()}|${validatedValue.unknown}"
                : value instanceof String ? "${validatedValue + min}|${max - min}|${min * 2 + 1}|${min < max}"
                : "${validatedValue > 1 ? 'yes' : 'no'}|${validatedValue + value}";
            return base.interpolate(expr + "|${bad + }|${true or unknown}|${1 + 2}", context, Locale.US);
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
            var validator = factory.getValidator();
            for (String field : new String[]{"nested", "missing", "text", "count"}) {
                for (var violation : validator.validateProperty(form, field))
                    System.out.println(violation.getMessage());
            }
            if (form.nested.calls != 0) throw new AssertionError("method executed");
            var method = Form.class.getMethod("submit", String.class);
            for (var violation : validator.forExecutables().validateParameters(form, method, new Object[]{"2"}))
                System.out.println(violation.getMessage());
        }
    }
}
