package example;

import jakarta.validation.*;
import jakarta.validation.constraints.Digits;
import java.io.ByteArrayInputStream;
import java.math.BigDecimal;
import java.nio.charset.StandardCharsets;
import java.util.*;

public class ValidationMappingDigitsProbe {
    public static class Input {
        BigDecimal amount = new BigDecimal("123.456");
        String text = "12.34";
        List<String> items = List.of("1.200", "123456");
    }

    static ValidatorFactory factory(String xml, int integer, int fraction, int length) {
        String changed = xml.replace(">4</element>", ">" + integer + "</element>")
            .replace("fraction\">2</element>", "fraction\">" + fraction + "</element>")
            .replace(">10</element>", ">" + length + "</element>");
        return Validation.byDefaultProvider().configure().ignoreXmlConfiguration()
            .addMapping(new ByteArrayInputStream(changed.getBytes(StandardCharsets.UTF_8)))
            .buildValidatorFactory();
    }

    static void check(Validator v) {
        var rules = v.getConstraintsForClass(Input.class).getConstraintsForProperty("amount").getConstraintDescriptors();
        var rule = rules.iterator().next();
        var a = (Digits) rule.getAnnotation();
        if (!rule.getAttributes().get("integer").equals(a.integer())
            || !rule.getAttributes().get("fraction").equals(a.fraction())) throw new AssertionError();
        System.out.println(a.integer() + "/" + a.fraction());
        var rows = new ArrayList<String>();
        for (var violation : v.validate(new Input()))
            rows.add(violation.getPropertyPath() + "/" + violation.getMessage());
        Collections.sort(rows);
        System.out.println(rows);
        for (String n : new String[]{null, "1", "123", "1.23", "-12.3", "0.001", "12345.67890"})
            System.out.print(v.validateValue(Input.class, "text", n).size());
        System.out.println();
    }

    public static void main(String[] args) throws Exception {
        String xml;
        try (var input = Input.class.getResourceAsStream("/META-INF/digits.xml")) {
            xml = new String(input.readAllBytes(), StandardCharsets.UTF_8);
        }
        // Providers may reject a negative length when building the factory
        // or when the validator is first initialized.
        for (int invalid : new int[]{0, 1}) {
            try (var bad = factory(xml, invalid == 0 ? -1 : 2, invalid == 1 ? -1 : 2, 6)) {
                bad.getValidator().validate(new Input());
                throw new AssertionError("negative digits accepted");
            } catch (ValidationException expected) {
                System.out.println("rejected " + invalid);
            }
        }
        try (var base = Validation.buildDefaultValidatorFactory();
             var a = factory(xml, 1, 4, 3);
             var b = factory(xml, 6, 0, 8);
             var c = factory(xml, 300, 400, 100)) {
            check(base.getValidator());
            check(a.getValidator());
            check(b.usingContext().getValidator());
            check(c.getValidator());
            check(a.getValidator());
            check(base.getValidator());
        }
    }
}
