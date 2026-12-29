package example;

import jakarta.validation.*;
import jakarta.validation.constraints.Size;
import jakarta.validation.metadata.ConstraintDescriptor;
import java.io.ByteArrayInputStream;
import java.nio.charset.StandardCharsets;
import java.util.*;

public class ValidationMappingRuntimeSizeProbe {
    public static class Input {
        String first = "abc";
        public String getFirst() { return first; }
        String second = "ab";
        List<String> tags = List.of("a", "b", "c");
    }
    static ValidatorFactory factory(String xml, int min, int max) {
        String text = xml.replace(">4</element>", ">" + max + "</element>")
                         .replace("min\">2</element>", "min\">" + min + "</element>");
        int pos = text.indexOf("<field name=\"second");
        int end = text.indexOf("</field>", pos);
        text = text.substring(0, pos) + text.substring(pos, end).replace(">" + min + "</element>", ">0</element>")
             + text.substring(end);
        return Validation.byDefaultProvider().configure().ignoreXmlConfiguration()
            .addMapping(new ByteArrayInputStream(text.getBytes(StandardCharsets.UTF_8))).buildValidatorFactory();
    }
    static String bounds(ConstraintDescriptor<?> descriptor) {
        Size a = (Size)descriptor.getAnnotation();
        if (!descriptor.getAttributes().get("min").equals(a.min())
            || !descriptor.getAttributes().get("max").equals(a.max())) throw new AssertionError("attributes");
        return a.min() + ".." + a.max();
    }
    static class Delegate implements MessageInterpolator {
        final MessageInterpolator original;
        Delegate(MessageInterpolator original) { this.original = original; }
        public String interpolate(String template, Context ctx) {
            return original.interpolate(template, ctx) + " / "
                + original.interpolate("new {min} ${max} ${ min } ${min + max}", ctx);
        }
        public String interpolate(String template, Context ctx, Locale locale) { throw new AssertionError(); }
    }
    static void check(Validator v) {
        var info = v.getConstraintsForClass(Input.class);
        for (String field : new String[]{"first", "second", "tags"}) {
            var descriptor = info.getConstraintsForProperty(field).getConstraintDescriptors().iterator().next();
            System.out.println(field + "=" + bounds(descriptor));
        }
        var input = new Input();
        var messages = new ArrayList<String>();
        for (var failure : v.validate(input))
            messages.add(failure.getPropertyPath() + "/" + bounds(failure.getConstraintDescriptor()) + "/" + failure.getMessage());
        Collections.sort(messages);
        System.out.println(messages);
        for (String value : new String[]{null, "", "ab", "abc", "abcd", "abcde", "abcdef", "abcdefg"})
            System.out.print(v.validateValue(Input.class, "first", value).size());
        System.out.println("/" + v.validateProperty(input, "second").size());
    }
    static void alternate() throws Exception {
        String xml;
        try (var in = Input.class.getResourceAsStream("/META-INF/alternate.xml")) {
            xml = new String(in.readAllBytes(), StandardCharsets.UTF_8)
                .replace(">2</element>", ">9</element>").replace(">4</element>", ">1</element>");
        }
        try (var f = Validation.byDefaultProvider().configure().ignoreXmlConfiguration()
                .addMapping(new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8))).buildValidatorFactory()) {
            var messages = new ArrayList<String>();
            for (var v : f.getValidator().validate(new Input()))
                messages.add(v.getMessage() + "/" + bounds(v.getConstraintDescriptor()));
            Collections.sort(messages);
            System.out.println(messages);
        }
    }
    public static void main(String[] args) throws Exception {
        String xml;
        try (var in = Input.class.getResourceAsStream("/META-INF/limits.xml")) {
            xml = new String(in.readAllBytes(), StandardCharsets.UTF_8);
        }
        try (var base = Validation.buildDefaultValidatorFactory();
             var a = factory(xml, 4, 6);
             var b = factory(xml, 1, 2);
             var c = factory(xml, 70000, 123456789)) {
            check(base.getValidator());
            check(a.getValidator());
            check(b.getValidator());
            alternate();
            check(c.usingContext().getValidator());
            check(c.usingContext().messageInterpolator(new Delegate(c.getMessageInterpolator())).getValidator());
            check(a.getValidator());
            check(base.getValidator());
        }
    }
}
