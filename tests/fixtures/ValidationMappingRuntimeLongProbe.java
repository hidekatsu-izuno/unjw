package example;

import jakarta.validation.*;
import jakarta.validation.constraints.*;
import java.io.ByteArrayInputStream;
import java.math.BigDecimal;
import java.nio.charset.StandardCharsets;
import java.util.*;

public class ValidationMappingRuntimeLongProbe {
    public static class Input {
        long low = -4294967297L;
        BigDecimal high = new BigDecimal("4294967297.01");
        double fraction = 2.5;
    }

    static ValidatorFactory factory(long min, long max) {
        String xml = "<constraint-mappings xmlns=\"https://jakarta.ee/xml/ns/validation/mapping\" version=\"3.1\">"
            + "<bean class=\"example.ValidationMappingRuntimeLongProbe$Input\">"
            + "<field name=\"low\"><constraint annotation=\"jakarta.validation.constraints.Min\">"
            + "<message>limit {value} / ${value}</message><element name=\"value\">" + min + "</element></constraint></field>"
            + "<field name=\"high\"><constraint annotation=\"jakarta.validation.constraints.Max\">"
            + "<element name=\"value\">" + max + "</element></constraint></field>"
            + "<field name=\"fraction\"><constraint annotation=\"jakarta.validation.constraints.Min\">"
            + "<element name=\"value\">" + min + "</element></constraint></field>"
            + "</bean></constraint-mappings>";
        return Validation.byDefaultProvider().configure().addMapping(
            new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8))).buildValidatorFactory();
    }

    static void check(Validator v) {
        var info = v.getConstraintsForClass(Input.class);
        var lines = new ArrayList<String>();
        for (String field : new String[]{"low", "high", "fraction"}) {
            var d = info.getConstraintsForProperty(field).getConstraintDescriptors().iterator().next();
            var a = d.getAnnotation();
            long n = a instanceof Min m ? m.value() : ((Max)a).value();
            if (!Long.valueOf(n).equals(d.getAttributes().get("value"))) throw new AssertionError(field);
            lines.add(field + "=" + n);
        }
        for (var violation : v.validate(new Input())) {
            lines.add(violation.getPropertyPath() + " " + violation.getMessage());
        }
        Collections.sort(lines);
        System.out.println(lines);
    }

    public static void main(String[] args) {
        try (var a = factory(-4294967296L, 4294967297L);
             var b = factory(Long.MIN_VALUE, Long.MAX_VALUE);
             var c = factory(Long.MAX_VALUE, Long.MIN_VALUE);
             var d = factory(-4294967297L, 4294967298L)) {
            check(a.getValidator());
            check(b.getValidator());
            check(c.getValidator());
            check(d.getValidator());
            check(a.getValidator());
        }
    }
}
