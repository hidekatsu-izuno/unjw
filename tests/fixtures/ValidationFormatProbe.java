import jakarta.validation.*;
import jakarta.validation.constraints.*;
import java.util.*;

public class ValidationFormatProbe {
    @DecimalMin(value="2000", message="price ${formatter.format('%,.2f', validatedValue)}")
    double price = 1234.567;
    @Min(value=42, message="received ${formatter.format(\"%04d\", validatedValue)}, expected {value}")
    int number = 3;
    @Size(min=5,message="${formatter.format('(%s) %d..%d', validatedValue, min, max)}")
    String text = "x";
    @NotNull(message="${formatter.format('(%s)', validatedValue)}")
    String absent;
    @NotNull(message="${formatter.format('%s/%b/%s', null, null, 'ok')}")
    String literals;
    @Pattern(regexp="input=%s", message="${formatter.format(regexp, validatedValue)}")
    String pattern = "hello";
    static class Invalid {
        @Min(value=8,message="bad ${formatter.format('%s %s', validatedValue)} end")
        int invalid = 1;
    }
    static void show(Validator validator) {
        List<String> rows = new ArrayList<>();
        for (var failure : validator.validate(new ValidationFormatProbe()))
            rows.add(failure.getPropertyPath()+"/"+failure.getMessage());
        Collections.sort(rows);
        for (String row : rows) System.out.println(row);
    }
    public static void main(String[] args) {
        Locale original = Locale.getDefault();
        try {
            for (Locale locale : new Locale[]{Locale.US, Locale.GERMANY}) {
                Locale.setDefault(locale);
                try (ValidatorFactory factory = Validation.buildDefaultValidatorFactory()) {
                    Locale.setDefault(Locale.JAPAN);
                    if (locale == Locale.US) {
                        for (var violation : factory.getValidator().validate(new Invalid()))
                            System.out.println(violation.getMessage());
                    }
                    show(factory.getValidator());
                    show(factory.usingContext().getValidator());
                }
            }
        } finally { Locale.setDefault(original); }
    }
}
