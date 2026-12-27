import jakarta.validation.MessageInterpolator;
import jakarta.validation.Validation;
import jakarta.validation.constraints.Null;
import java.util.List;
import java.util.Locale;
import java.util.Map;

public class ValidationDynamicPathProbe {
    public static class Item {
        int calls;
        public String getCode() {
            ++calls;
            return "ready";
        }
        public String forbidden() {
            throw new AssertionError("unexpected method call");
        }
    }
    public static class Bean {
        Item item = new Item();
        @Null Map<String, Object> row = Map.of("values", List.of(item), "key", "values");
        @Null int[] amounts = {3, 5};
        @Null List<String> labels = List.of("a", "b");
    }
    static class Delegate implements MessageInterpolator {
        final MessageInterpolator base;
        Delegate(MessageInterpolator base) { this.base = base; }

        public String interpolate(String template, Context context) {
            Object value = context.getValidatedValue();
            String expression = value instanceof Map
                    ? "${validatedValue[validatedValue.key][0].code}|${validatedValue.values[0].forbidden()}"
                    : value instanceof int[]
                    ? "${validatedValue[1] + validatedValue[0]}|${validatedValue[1] > 4 ? 'ok' : 'bad'}"
                    : "${validatedValue[0] += validatedValue[1]}|${validatedValue[99]}";
            return base.interpolate(expression, context, Locale.US);
        }
        public String interpolate(String template, Context context, Locale locale) {
            throw new AssertionError();
        }
    }
    public static void main(String[] args) {
        var config = Validation.byDefaultProvider().configure();
        config.messageInterpolator(new Delegate(config.getDefaultMessageInterpolator()));
        try (var factory = config.buildValidatorFactory()) {
            var bean = new Bean();
            var validator = factory.getValidator();
            for (String field : new String[]{"row", "amounts", "labels"}) {
                var failures = validator.validateProperty(bean, field);
                if (failures.size() != 1) throw new AssertionError(field);
                System.out.println(field + "=" + failures.iterator().next().getMessage());
            }
            System.out.println("getter calls=" + bean.item.calls);
        }
    }
}
