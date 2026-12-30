import jakarta.validation.*;
import jakarta.validation.constraints.*;
import java.util.*;
public class ValidationQuotedNumberProbe {
    @Min(value=3, message="${validatedValue == '02'}|${'10' gt validatedValue}|${value eq '003'}|${'4' le value}|${validatedValue + 1 == '03'}")
    int count = 2;
    @Max(value=1, message="${validatedValue == '2.50'}|${validatedValue lt '2.51'}|${'2.49' < validatedValue}")
    double rate = 2.5;
    @Null(message="${validatedValue == '02'}|${validatedValue lt '10'}|${'2' == validatedValue}")
    String label = "2";
    @NotNull(message="${validatedValue == '0'}|${validatedValue ne '0'}|${'3' ge validatedValue}")
    Integer missing;
    public static class Item {
        int calls;
        public String getText() { calls++; return "2"; }
        public int getNumber() { calls++; return 2; }
        public Integer getAbsent() { calls++; return null; }
    }
    @Null(message="${validatedValue.text == '02'}|${validatedValue.number == '02'}|${validatedValue.absent == '0'}")
    Item item = new Item();
    public static void main(String[] args) {
        try (var factory = Validation.buildDefaultValidatorFactory()) {
            var rows = new ArrayList<String>();
            var bean = new ValidationQuotedNumberProbe();
            for (var v : factory.getValidator().validate(bean))
                rows.add(v.getPropertyPath()+"/"+v.getMessage());
            Collections.sort(rows);
            for (var row : rows) System.out.println(row);
            System.out.println("calls/" + bean.item.calls);
        }
    }
}
