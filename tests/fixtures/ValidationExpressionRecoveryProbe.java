import jakarta.validation.*;
import jakarta.validation.constraints.Null;
import java.util.Locale;

public class ValidationExpressionRecoveryProbe {
    public static class Entry {
        int reads;
        public int getNumber() { return 7; }
        public String getNext() { return "next" + ++reads; }
        public String getBroken() { throw new IllegalArgumentException("broken"); }
    }

    @Null(message="${formatter.format('%02d', validatedValue.number) == '07' ? 'match' : 'miss'}"
            + "|${empty formatter.format('%s', '')}"
            + "|${formatter.format('%s', '') += formatter.format('%02d', validatedValue.number)}"
            + "|${'prefix' += formatter.format('%d', 'oops') += validatedValue.next}"
            + "|${validatedValue.number > 0 ? formatter.format('%d', 'bad') : 'unused'}"
            + "|${ true ? formatter.format('%d', 'bad') : 'unused' }"
            + "|${formatter.format('%d', 'bad') == '7' ? 'a' : 'b'}"
            + "|${'prefix' += validatedValue.broken += validatedValue.next}"
            + "|${validatedValue.number > 0 ? 'ok' : validatedValue.broken}"
            + "|${validatedValue.next}")
    Entry entry = new Entry();

    public static void main(String[] args) {
        Locale.setDefault(Locale.US);
        try (var factory = Validation.buildDefaultValidatorFactory()) {
            var bean = new ValidationExpressionRecoveryProbe();
            for (var failure : factory.getValidator().validate(bean))
                System.out.println(failure.getMessage());
            System.out.println("reads/" + bean.entry.reads);
        }
    }
}
