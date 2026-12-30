import jakarta.validation.*;
import java.lang.annotation.*;
import java.util.Locale;

public class ValidationPrimitiveAttributeProbe {
    static final String PARAMS = "{tiny}/{small}/{letter}/{ratio}/{limit}/{whole}/{negativeZero}"
        + "|{truths}/{letters}/{bytes}/{shorts}/{numbers}/{longs}/{floats}/{doubles}/{labels}"
        + "|${tiny + small}|${ratio + limit}|${ letter }";
    @Retention(RetentionPolicy.RUNTIME)
    @Constraint(validatedBy=Reject.class)
    public @interface Check {
        String pattern() default "%s:%.2f";
        byte tiny() default -2;
        short small() default 300;
        char letter() default '中';
        float ratio() default 1.25f;
        double limit() default 2.5;
        float whole() default 10000000f;
        double negativeZero() default -0.0;
        boolean[] truths() default {true, false};
        char[] letters() default {'a', '中'};
        byte[] bytes() default {-128, 127};
        short[] shorts() default {-32768, 32767};
        int[] numbers() default {-1, 0, 1};
        long[] longs() default {4294967296L, -4294967297L};
        float[] floats() default {1.25f, -0.0f};
        double[] doubles() default {-0.0, 1e-7};
        String[] labels() default {"a", "日本語", "a"};
        String message() default PARAMS + "|${formatter.format(pattern, validatedValue, ratio)}" + "|${formatter.format('%x/%x/%c/%.2f/%.1f', tiny,small,letter,ratio,limit)}";
        Class<?>[] groups() default {};
        Class<? extends Payload>[] payload() default {};
    }
    public static class Reject implements ConstraintValidator<Check, String> {
        public boolean isValid(String value, ConstraintValidatorContext context) { return false; }
    }
    static class Form {
        @Check String defaults = "default";
        @Check(pattern="%s=%.1f", tiny=7, small=-12, letter='a', ratio=0.5f, limit=-1.25, whole=3.0f, negativeZero=1e-7,
            truths={}, numbers={42, 42}, labels={"x", "y"})
        String changed = "override";
    }
    static class Delegate implements MessageInterpolator {
        final MessageInterpolator base;
        Delegate(MessageInterpolator base) { this.base = base; }
        public String interpolate(String template, Context context) {
            return base.interpolate(context.getValidatedValue() + ":" + PARAMS
                + "|${formatter.format('%x/%x/%c/%.2f/%.1f', tiny,small,letter,ratio,limit)}"
                + "|${formatter.format('%.2f',ratio + limit)}|${formatter.format('constant')}"
                + "|${formatter.format('%d', letter)}", context, Locale.GERMANY);
        }
        public String interpolate(String template, Context context, Locale locale) { throw new AssertionError(); }
    }
    public static void main(String[] args) {
        Locale.setDefault(Locale.US);
        var config = Validation.byDefaultProvider().configure();
        try (var factory = config.buildValidatorFactory()) {
            var form = new Form();
            var dynamic = new Delegate(config.getDefaultMessageInterpolator());
            for (Validator validator : new Validator[]{factory.getValidator(),
                    factory.usingContext().messageInterpolator(dynamic).getValidator()}) {
                for (String name : new String[]{"defaults","changed"}) {
                    var rows = validator.validateProperty(form,name);
                    if (rows.size()!=1) throw new AssertionError(name);
                    System.out.println(rows.iterator().next().getMessage());
                }
            }
        }
    }
}
