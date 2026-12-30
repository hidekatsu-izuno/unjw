import jakarta.validation.*;
import jakarta.validation.constraints.*;
import java.util.Locale;

public class ValidationArithmeticProbe {
    public static class Fields {
        @Max(value=0, message="${validatedValue / 2}|${validatedValue div 0}|${0 / 0}|${(validatedValue + 1) / 2 * 3}|${10 mod validatedValue}|${validatedValue % value}|${validatedValue + 2.5}|${2e-3 * validatedValue}")
        long positive = 3;

        @Max(value=0, message="${'2' + validatedValue}|${validatedValue * '2.5'}|${'1e2' div '4'}|${'' + 1}|${-'3'}|${'bad' + 2}|${'1' + '2'}|${'10' mod validatedValue}|${'8'div'2'}|${9mod'4'}|${(10)div'2'}|${formatter.format('%d', '2' + validatedValue)}")
        long quoted = 3;

        @Max(value=0, message="${null + validatedValue}|${validatedValue - null}|${null / null}|${null * 2}|${null + '2.5'}")
        long absent = 3;

        @NotNull(message="${validatedValue / 2}|${1 / validatedValue}|${validatedValue % 3}|${3 % validatedValue}|${validatedValue + 1}")
        Long missing;

        @NotNull(message="${validatedValue / null}|${null % validatedValue}|${validatedValue / validatedValue}|${validatedValue % validatedValue}|${validatedValue * validatedValue}")
        Double bothNull;

        @Positive(message="${validatedValue / 2}|${validatedValue + 2}|${validatedValue % 2}|${10 mod validatedValue}|${-validatedValue}|${validatedValue % 0}|${validatedValue * 0.5}|${validatedValue - 2.5}")
        double negative = -5.5;

        @Positive(message="${validatedValue / 0}|${1 / validatedValue}|${-validatedValue}|${validatedValue % 2}|${1.0 / -0.0}")
        float zero = -0.0f;
    }
    public static void main(String[] args) {
        Locale.setDefault(Locale.US);
        try (ValidatorFactory factory = Validation.buildDefaultValidatorFactory()) {
            Validator validator = factory.getValidator();
            for (String property : new String[] {"positive","missing","bothNull","negative","zero","quoted","absent"}) {
                for (var violation : validator.validateProperty(new Fields(), property))
                    System.out.println(property+"="+violation.getMessage());
            }
        }
    }
}
