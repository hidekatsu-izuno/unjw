package example;

import jakarta.validation.*;
import jakarta.validation.constraints.*;
import jakarta.validation.metadata.ElementDescriptor;
import java.io.ByteArrayInputStream;
import java.nio.charset.StandardCharsets;

public class ValidationMappingVariantsProbe {
    public static class Base {
        @Size(min=1) public String inherited() { throw new AssertionError(); }
    }
    public static class Service extends Base {
        public Service(String s) {}
        public String getTitle() { return "abc"; }
        public String convert(String s) { throw new AssertionError(); }
        @NotNull public String inherited() { throw new AssertionError(); }
    }
    static int min(ElementDescriptor descriptor) {
        for (var rule : descriptor.getConstraintDescriptors())
            if (rule.getAnnotation() instanceof Size size) {
                if (size.min() != (int)rule.getAttributes().get("min")
                    || size.max() != (int)rule.getAttributes().get("max"))
                    throw new AssertionError("annotation bounds");
                return size.min();
            }
        throw new AssertionError("missing Size");
    }
    static void check(Validator validator) throws Exception {
        var type = Service.class;
        var bean = new Service("abc");
        var info = validator.getConstraintsForClass(type);
        var convert = info.getConstraintsForMethod("convert", String.class);
        System.out.println(min(info.getConstraintsForProperty("title")) + "/"
            + min(info.getConstraintsForMethod("getTitle").getReturnValueDescriptor()) + "/"
            + min(info.getConstraintsForConstructor(String.class).getParameterDescriptors().get(0)) + "/"
            + min(convert.getParameterDescriptors().get(0)) + "/" + min(convert.getReturnValueDescriptor()) + "/"
            + min(info.getConstraintsForMethod("inherited").getReturnValueDescriptor()));
        System.out.println(validator.validate(bean).size() + "/" + validator.validateProperty(bean,"title").size()
            + "/" + validator.validateValue(type,"title","ab").size());
        var exec = validator.forExecutables();
        var method = type.getMethod("convert", String.class);
        for (String s : new String[]{"a","ab","abc","abcd"}) {
            System.out.println(exec.validateConstructorParameters(type.getConstructor(String.class), new Object[]{s}).size()
                + "/" + exec.validateParameters(bean, method, new Object[]{s}).size()
                + "/" + exec.validateReturnValue(bean, method, s).size()
                + "/" + exec.validateReturnValue(bean, Base.class.getMethod("inherited"), s).size()
                + "/" + exec.validateReturnValue(bean, type.getMethod("inherited"), s).size());
        }
    }
    // Check the supplied getter return value directly. Hibernate Validator
    // may attempt to call the XML getter on the supplied String.
    static void checkGetter(ValidatorFactory factory, int min, int max) throws Exception {
        var exec = factory.getValidator().forExecutables();
        var method = Service.class.getMethod("getTitle");
        var service = new Service("");
        for (String value : new String[]{"a", "ab", "abc", "abcd"}) {
            int count = exec.validateReturnValue(service, method, value).size();
            if (count != (value.length() < min || value.length() > max ? 1 : 0)) throw new AssertionError("getter min=" + min);
        }
    }
    static ValidatorFactory build(String xml) {
        return Validation.byDefaultProvider().configure().ignoreXmlConfiguration()
            .addMapping(new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8))).buildValidatorFactory();
    }
    static String read(String name) throws Exception {
        try (var input = ValidationMappingVariantsProbe.class.getResourceAsStream(name)) {
            return new String(input.readAllBytes(), StandardCharsets.UTF_8);
        }
    }
    public static void main(String[] args) throws Exception {
        String three = read("/META-INF/three.xml");
        String four = read("/META-INF/four.xml");
        String mixed = three.substring(0, three.indexOf("<constructor>")) + four.substring(four.indexOf("<constructor>"));
        // Change each target independently in an alternative with a different message.
        String dynamic = four;
        for (int n : new int[]{5, 1, 6, 0, 7}) {
            int at = dynamic.indexOf(">4</element>");
            dynamic = dynamic.substring(0, at) + ">" + n + "</element><element name=\"max\">" + (n + 2)
                + dynamic.substring(at + 2);
        }
        try (var base = Validation.buildDefaultValidatorFactory();
             var a = build(three); var b = build(four); var c = build(mixed); var d = build(dynamic)) {
            if (args.length != 0) {
                checkGetter(base, 2, Integer.MAX_VALUE);
                checkGetter(a, 3, Integer.MAX_VALUE);
                checkGetter(b, 4, Integer.MAX_VALUE);
                checkGetter(c, 3, Integer.MAX_VALUE);
                checkGetter(d, 1, 3);
                checkGetter(base, 2, Integer.MAX_VALUE);
                return;
            }
            check(base.getValidator());
            check(a.getValidator());
            check(b.getValidator());
            check(c.usingContext().getValidator());
            check(d.usingContext().getValidator());
            var exec = d.getValidator().forExecutables();
            var service = new Service("");
            var method = Service.class.getMethod("convert", String.class);
            System.out.println(exec.validateReturnValue(service, method, "abc").iterator().next().getMessage());
            check(b.getValidator());
            check(base.getValidator());
        }
    }
}
