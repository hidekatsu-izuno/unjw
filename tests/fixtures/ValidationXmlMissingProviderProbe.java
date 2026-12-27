import jakarta.validation.*;
import jakarta.validation.constraints.NotNull;

public class ValidationXmlMissingProviderProbe {
    @NotNull String value;

    public static void main(String[] args) {
        var config = Validation.byDefaultProvider().configure();
        System.out.println(config.getBootstrapConfiguration().getDefaultProviderClassName());
        try (var factory = config.buildValidatorFactory()) {
            throw new AssertionError("unexpected provider fallback");
        } catch (ValidationException expected) {
            System.out.println("missing");
        }
        try (var factory = config.ignoreXmlConfiguration().buildValidatorFactory()) {
            System.out.println(factory.getValidator().validate(new ValidationXmlMissingProviderProbe()).size());
        }
    }
}
