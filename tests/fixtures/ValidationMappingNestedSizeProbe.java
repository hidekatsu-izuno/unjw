package example;

import jakarta.validation.*;
import jakarta.validation.constraints.Size;
import java.io.ByteArrayInputStream;
import java.nio.charset.StandardCharsets;
import java.util.*;

public class ValidationMappingNestedSizeProbe {
    public static class Input {
        Map<String, List<String>> groups = Map.of("ab", List.of("abc"));
        String name = "xyz";
        public List<String> convert(List<String> values) { throw new AssertionError(); }
    }

    static ValidatorFactory build(String resource, int start) throws Exception {
        String xml;
        try (var stream = Input.class.getResourceAsStream(resource)) {
            xml = new String(stream.readAllBytes(), StandardCharsets.UTF_8);
        }
        StringBuilder text = new StringBuilder();
        int cursor = 0;
        while (true) {
            int pos = xml.indexOf(">1</element>", cursor);
            if (pos < 0) break;
            int max = xml.indexOf(">10</element>", pos);
            text.append(xml.substring(cursor, pos + 1)).append(start)
                .append(xml.substring(pos + 2, max + 1)).append(start + 2);
            start++;
            cursor = max + 3;
        }
        text.append(xml.substring(cursor));
        return Validation.byDefaultProvider().configure().ignoreXmlConfiguration()
            .addMapping(new ByteArrayInputStream(text.toString().getBytes(StandardCharsets.UTF_8)))
            .buildValidatorFactory();
    }

    static void report(Set<? extends ConstraintViolation<?>> violations) {
        var rows = new ArrayList<String>();
        for (var failure : violations) {
            var descriptor = failure.getConstraintDescriptor();
            var a = (Size) descriptor.getAnnotation();
            if (!descriptor.getAttributes().get("min").equals(a.min())
                || !descriptor.getAttributes().get("max").equals(a.max())) throw new AssertionError();
            rows.add(failure.getPropertyPath() + "/" + failure.getMessage() + "/" + a.min() + ".." + a.max());
        }
        Collections.sort(rows);
        System.out.println(rows);
    }

    static void check(Validator v) throws Exception {
        var input = new Input();
        report(v.validate(input));
        report(v.validateProperty(input, "groups"));
        report(v.validateValue(Input.class, "name", "abcdefg"));
        var method = Input.class.getMethod("convert", List.class);
        var exec = v.forExecutables();
        report(exec.validateParameters(input, method, new Object[]{List.of("ab")}));
        report(exec.validateReturnValue(input, method, List.of("abcd")));
    }

    public static void main(String[] args) throws Exception {
        try (var base = Validation.buildDefaultValidatorFactory();
             var a = build("/META-INF/nested.xml", 5);
             var b = build("/META-INF/nested.xml", 0);
             var c = build("/META-INF/short.xml", 40)) {
            check(base.getValidator());
            check(a.getValidator());
            check(b.usingContext().getValidator());
            check(c.getValidator());
            check(a.getValidator());
            check(base.getValidator());
        }
    }
}
