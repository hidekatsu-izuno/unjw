package example;

import jakarta.validation.*;
import jakarta.validation.metadata.ElementDescriptor;
import java.io.ByteArrayInputStream;
import java.nio.charset.StandardCharsets;
import java.util.*;

public class ValidationMappingSubsetProbe {
    public static class Input {
        String text = "1234.12";
        String plain = null;
        List<String> values = List.of("");
        public String getTitle() { return ""; }
        public Input(String value) {}
        public String apply(String value) { throw new AssertionError(); }
    }
    static ValidatorFactory build(String xml, String... omitted) {
        for (String label : omitted) {
            int at = xml.indexOf("<message>" + label);
            int start = xml.lastIndexOf("<constraint ", at);
            int end = xml.indexOf("</constraint>", at);
            if (at < 0 || start < 0 || end < 0) throw new AssertionError(label);
            xml = xml.substring(0, start) + xml.substring(end + "</constraint>".length());
        }
        xml = xml.replace(">7</element>", ">9</element>").replace(">3</element>", ">2</element>");
        return Validation.byDefaultProvider().configure().ignoreXmlConfiguration()
            .addMapping(new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8))).buildValidatorFactory();
    }
    static void metadata(ElementDescriptor descriptor) {
        if (descriptor == null) {
            System.out.println("absent");
            return;
        }
        var labels = new ArrayList<String>();
        for (var rule : descriptor.getConstraintDescriptors()) labels.add(rule.getMessageTemplate());
        Collections.sort(labels);
        System.out.println(labels);
    }
    static void report(Set<? extends ConstraintViolation<?>> violations) {
        var messages = new ArrayList<String>();
        for (var item : violations) messages.add(item.getPropertyPath() + "/" + item.getMessage());
        Collections.sort(messages);
        System.out.println(messages);
    }
    static void check(Validator v) throws Exception {
        var type = Input.class;
        var input = new Input("");
        var bean = v.getConstraintsForClass(type);
        metadata(bean.getConstraintsForProperty("text"));
        metadata(bean.getConstraintsForProperty("plain"));
        metadata(bean.getConstraintsForProperty("title"));
        var list = bean.getConstraintsForProperty("values");
        metadata(list);
        metadata(list.getConstrainedContainerElementTypes().iterator().next());
        var method = bean.getConstraintsForMethod("apply", String.class);
        metadata(method.getParameterDescriptors().get(0));
        metadata(method.getReturnValueDescriptor());
        metadata(bean.getConstraintsForConstructor(String.class).getParameterDescriptors().get(0));
        report(v.validate(input));
        report(v.validateProperty(input, "values"));
        report(v.validateValue(type, "text", "12"));
        var exec = v.forExecutables();
        var apply = type.getMethod("apply", String.class);
        report(exec.validateConstructorParameters(type.getConstructor(String.class), new Object[]{""}));
        report(exec.validateParameters(input, apply, new Object[]{""}));
        report(exec.validateReturnValue(input, apply, ""));
    }
    public static void main(String[] args) throws Exception {
        String xml;
        try (var in = Input.class.getResourceAsStream("/META-INF/subset.xml")) {
            xml = new String(in.readAllBytes(), StandardCharsets.UTF_8);
        }
        try (var base = Validation.buildDefaultValidatorFactory();
             var a = build(xml, "first-size", "plain-null", "inner-size", "list-null", "getter-blank", "ctor-size", "param-blank", "result-size");
             var b = build(xml, "digits", "plain-empty", "inner-blank", "list-size", "getter-size", "ctor-blank", "param-size", "result-blank");
             var c = build(xml, "first-size", "digits");
             var empty = build(xml, "first-size", "digits", "last-size", "plain-null", "plain-empty",
                               "getter-size", "getter-blank", "ctor-size", "ctor-blank", "param-size",
                               "param-blank", "result-size", "result-blank")) {
            check(base.getValidator());
            check(a.getValidator());
            check(b.usingContext().getValidator());
            check(c.getValidator());
            var v = empty.getValidator();
            var bean = v.getConstraintsForClass(Input.class);
            metadata(bean.getConstraintsForProperty("text"));
            metadata(bean.getConstraintsForProperty("plain"));
            metadata(bean.getConstraintsForProperty("title"));
            metadata(bean.getConstraintsForConstructor(String.class));
            metadata(bean.getConstraintsForMethod("apply", String.class));
            report(v.validate(new Input("")));
            check(c.getValidator());
            check(a.getValidator());
            check(base.getValidator());
        }
    }
}
