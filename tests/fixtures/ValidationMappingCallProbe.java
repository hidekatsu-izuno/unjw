package example;

import jakarta.validation.*;
import jakarta.validation.constraints.*;
import java.io.*;
import java.nio.charset.StandardCharsets;
import java.util.*;

public class ValidationMappingCallProbe {
    public static class StaticFlags {
        @Pattern(regexp="y", flags={Pattern.Flag.DOTALL, Pattern.Flag.UNIX_LINES}, message="static={flags}")
        String word = "x";
        @Email(message="none={flags}") String mail = "invalid";
    }

    public static class First {
        String shared;
        String first = "";
        String formatted = "xy";
        String indexed = "abcd";
        String simple = "";
        String viaClass = "";
        String viaLocal = "";
        String shortPattern = "abc";
        String nestedScalar = "abc";
        String address = "member@example.org";
        String resource = "";
        String indirectResource = "";
        String urlResource = "";
        String formattedResource = "";
        String localeResource = "";
        String chained = "";
        String direct = "";
        String forwardedFirst = "";
        String local = "";
        String built = "xy";
        String staged = "";
        String edited = "xy";
        String fixedEdit = "";
        String pairA = "";
        String pairB = "";
        String getFirst() { return first; }
    }
    public static class Second {
        String shared = "abc";
        String second = "ab";
        String formatted = null;
        String forwardedSecond;
        long count = 4294967296L;
        public void accept(String value) {}
        public void accept(int value) {}
        public void accept(String[] value) {}
        public void accept(int[][] value) {}
    }

    static class Builder {
        static InputStream staged(String field, Class<?> rule) {
            StringBuilder xml = new StringBuilder();
            xml.append("<constraint-mappings xmlns=\"https://jakarta.ee/xml/ns/validation/mapping\" version=\"3.1\">");
            xml.append("<bean class=\"example.ValidationMappingCallProbe$First\">");
            xml.append("<field name=\"").append(field).append("\">");
            xml.append("<constraint annotation=\"").append(rule.getName()).append("\"/>");
            xml.append("</field></bean></constraint-mappings>");
            return new ByteArrayInputStream(xml.toString().getBytes(StandardCharsets.UTF_8));
        }

        static InputStream document(Class<?> owner, String member, int minimum) {
            String xml = new StringBuilder("<constraint-mappings xmlns=\"https://jakarta.ee/xml/ns/validation/mapping\" version=\"3.1\">")
                .append("<bean class=\"").append(owner.getName()).append('"').append('>')
                .append("<field name=\"").append(member).append("\">")
                .append("<constraint annotation=\"jakarta.validation.constraints.Size\">")
                .append("<element name=\"min\">").append(minimum).append("</element>")
                .append("</constraint></field></bean></constraint-mappings>").toString();
            return new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8));
        }
    }

    static class Forwarder {
        static InputStream create(Class<?> owner, String field, Class<?> annotation) {
            Class<?> alias = annotation;
            String name = field;
            return new Documents().forField(15L, alias, name, owner);
        }
    }

    static class Factory {
        static InputStream create(String selector) {
            return Reader.stream(selector);
        }
    }

    static class Reader {
        static InputStream stream(String selector) {
            if (selector == null) return Factory.create("default");
            byte[] payload = Payload.bytes();
            return new ByteArrayInputStream(payload);
        }
    }

    static class Payload {
        static byte[] bytes() {
            String document = Xml.mapping();
            return document.getBytes(StandardCharsets.UTF_8);
        }
    }

    static class Xml {
        static String mapping() {
            return """
                <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
                  <bean class="example.ValidationMappingCallProbe$First"><field name="chained">
                    <constraint annotation="jakarta.validation.constraints.NotBlank"/>
                  </field></bean>
                </constraint-mappings>
                """;
        }

        static String mapping(int unused) {
            return """
                <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
                  <bean class="example.ValidationMappingCallProbe$First"><field name="chained">
                    <constraint annotation="jakarta.validation.constraints.NotNull"/>
                  </field></bean>
                </constraint-mappings>
                """;
        }
    }

    static class Paired {
        static String source() {
            return """
                <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
                  <bean class="example.ValidationMappingCallProbe$First">
                    <field name="pairA"><constraint annotation="jakarta.validation.constraints.NotNull"/></field>
                    <field name="pairB"><constraint annotation="jakarta.validation.constraints.NotNull"/></field>
                  </bean>
                </constraint-mappings>
                """;
        }
    }

    static class Direct {
        static String xml() {
            return """
                <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
                  <bean class="example.ValidationMappingCallProbe$First"><field name="direct">
                    <constraint annotation="jakarta.validation.constraints.NotEmpty"/>
                  </field></bean>
                </constraint-mappings>
                """;
        }
    }

    static class Documents {
        // A category-2 parameter shifts the local indices after the receiver.
        InputStream forField(long id, Class<?> constraint, String property, Class<?> owner) {
            String xml = "<constraint-mappings xmlns=\"https://jakarta.ee/xml/ns/validation/mapping\" version=\"3.1\">"
                + "<bean class=\"" + owner.getName() + "\"><field name=\"" + property + "\">"
                + "<constraint annotation=\"" + constraint.getName() + "\"/>"
                + "</field></bean></constraint-mappings>";
            return new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8));
        }
    }

    static String sized(Class<?> owner, String property, int min) {
        return String.format(Locale.ROOT, """
            <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <bean class="%s"><field name="%s">
                <constraint annotation="jakarta.validation.constraints.Size">
                  <message>100%%: {min}</message><element name="min">%d</element>
                </constraint>
              </field></bean>
            </constraint-mappings>
            """, owner.getName(), property, min);
    }

    static String standardClass(Class<?> rule, String field) {
        return """
            <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <bean class="%s"><field name="%s">
                <constraint annotation="jakarta.validation.constraints.%s"/>
              </field></bean>
            </constraint-mappings>
            """.formatted(First.class.getName(), field, rule.getSimpleName());
    }

    static String standardLocal(String field, Class<?> rule) {
        String shortName = rule.getSimpleName();
        return standard(shortName, field);
    }

    static String standard(String name, String field) {
        return """
            <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <bean class="%s"><field name="%s">
                <constraint annotation="jakarta.validation.constraints.%s"/>
              </field></bean>
            </constraint-mappings>
            """.formatted(First.class.getName(), field, name);
    }

    static String exact(Class<?> constraint, int length) {
        return String.format(Locale.ROOT, """
            <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <bean class="%3$s"><field name="%s">
                <constraint annotation="%4$s">
                  <element name="min">%d</element><element name="max">%<d</element>
                </constraint>
              </field></bean>
            </constraint-mappings>
            """, "indexed", length, First.class.getName(), constraint.getName());
    }

    static String annotated(Class<?> owner, String property, Class<?> constraint) {
        return """
            <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <bean class="%s"><field name="%s">
                <constraint annotation="%s"/>
              </field></bean>
            </constraint-mappings>
            """.formatted(owner.getName(), property, constraint.getName());
    }

    static String limits(Class<?> owner, String field, int minimum) {
        return "<constraint-mappings xmlns=\"https://jakarta.ee/xml/ns/validation/mapping\" version=\"3.1\">"
            + "<bean class=\"" + owner.getName() + "\"><field name=\"" + field + "\">"
            + "<constraint annotation=\"jakarta.validation.constraints.Size\">"
            + "<element name=\"min\">" + minimum + "</element></constraint>"
            + "</field></bean></constraint-mappings>";
    }

    static String parameter(Class<?> type, Class<?> annotation) {
        return "<constraint-mappings xmlns=\"https://jakarta.ee/xml/ns/validation/mapping\" version=\"3.1\">"
            + "<bean class=\"example.ValidationMappingCallProbe$Second\"><method name=\"accept\">"
            + "<parameter type=\"" + type.getName() + "\"><constraint annotation=\"" + annotation.getName()
            + "\"/></parameter></method></bean></constraint-mappings>";
    }

    static String typeParameter(Class<?> type, Class<?> annotation) {
        String name = type.getTypeName();
        return """
            <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <bean class="example.ValidationMappingCallProbe$Second"><method name="accept">
                <parameter type="%s"><constraint annotation="%s"/></parameter>
              </method></bean>
            </constraint-mappings>
            """.formatted(name, annotation.getTypeName());
    }

    static void checkMethod(String xml) throws Exception {
        System.out.println(methodCounts(xml));
    }

    static String methodCounts(String xml) throws Exception {
        try (var factory = Validation.byDefaultProvider().configure()
                .addMapping(new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8))).buildValidatorFactory()) {
            var exec = factory.getValidator().forExecutables();
            var target = new Second();
            return exec.validateParameters(target, Second.class.getMethod("accept", String.class),
                new Object[]{""}).size() + "/" + exec.validateParameters(target, Second.class.getMethod("accept", int.class),
                new Object[]{0}).size() + "/" + exec.validateParameters(target, Second.class.getMethod("accept", String[].class),
                new Object[]{new String[0]}).size() + "/" + exec.validateParameters(target, Second.class.getMethod("accept", int[][].class),
                new Object[]{null}).size();
        }
    }

    static ValidatorFactory expression(Class<?> type, String regexp) {
        String xml = """
            <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <bean class="%s"><field name="address">
                <constraint annotation="%s">
                  <message>rule={regexp}/{flags}/${empty flags}/${regexp == '.*@example[.]net' ? 'net' : 'other'}/${formatter.format(regexp, validatedValue)}</message>
                  <element name="regexp">%s</element>
                </constraint>
              </field></bean>
            </constraint-mappings>
            """.formatted(First.class.getName(), type.getName(), regexp);
        return Validation.byDefaultProvider().configure()
                .addMapping(new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8)))
                .buildValidatorFactory();
    }

    static ValidatorFactory withFlags(Class<?> type, String first, String second) {
        String xml = """
            <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <bean class="%s"><field name="address">
                <constraint annotation="%s">
                  <message>rule={regexp}/{flags}/${empty flags}/${regexp == '.*@example[.]net' ? 'net' : 'other'}</message>
                  <element name="regexp">MEMBER@example[.]org</element>
                  <element name="flags"><value>%s</value><value>%s</value></element>
                </constraint>
              </field></bean>
            </constraint-mappings>
            """.formatted(First.class.getName(), type.getName(), first, second);
        return Validation.byDefaultProvider().configure()
                .addMapping(new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8)))
                .buildValidatorFactory();
    }

    static void checkExpression(ValidatorFactory factory, String input) {
        First bean = new First();
        bean.address = input;
        var validator = factory.getValidator();
        var d = validator.getConstraintsForClass(First.class).getConstraintsForProperty("address")
                .getConstraintDescriptors().iterator().next();
        var a = d.getAnnotation();
        String pattern = a instanceof Pattern p ? p.regexp() : ((Email) a).regexp();
        if (!pattern.equals(d.getAttributes().get("regexp"))) throw new AssertionError("regexp");
        Pattern.Flag[] flags = a instanceof Pattern p ? p.flags() : ((Email) a).flags();
        if (!Arrays.equals(flags, (Pattern.Flag[]) d.getAttributes().get("flags")))
            throw new AssertionError("flags");
        System.out.println(Arrays.toString(flags));
        var violations = validator.validate(bean);
        System.out.println(a.annotationType().getSimpleName() + "/" + pattern + "/"
                + (violations.isEmpty() ? "valid" : violations.iterator().next().getMessage()));
    }

    static ValidatorFactory decimal(Class<?> type, String bound, boolean inclusive) {
        String xml = """
            <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <bean class="%s"><field name="count">
                <constraint annotation="%s">
                  <message>limit={value}/{inclusive}/${value == '+4.29496729600E+9' ? 'exact' : 'other'}/${inclusive ? 'closed' : 'open'}/${false == inclusive ? 'exclusive' : 'inclusive'}</message>
                  <element name="value">%s</element>
                  <element name="inclusive">%s</element>
                </constraint>
              </field></bean>
            </constraint-mappings>
            """.formatted(Second.class.getName(), type.getName(), bound, inclusive);
        return Validation.byDefaultProvider().configure()
                .addMapping(new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8)))
                .buildValidatorFactory();
    }

    static ValidatorFactory defaultLimit(Class<?> constraint, String limit, boolean inclusive) {
        String xml = """
            <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <bean class="%s"><field name="count">
                <constraint annotation="%s">
                  <element name="value">%s</element>
                  <element name="inclusive">%s</element>
                </constraint>
              </field></bean>
            </constraint-mappings>
            """.formatted(Second.class.getName(), constraint.getName(), limit, inclusive);
        return Validation.byDefaultProvider().configure()
                .addMapping(new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8)))
                .buildValidatorFactory();
    }

    static void checkDecimal(ValidatorFactory factory) {
        var validator = factory.getValidator();
        var d = validator.getConstraintsForClass(Second.class).getConstraintsForProperty("count")
                .getConstraintDescriptors().iterator().next();
        var a = d.getAnnotation();
        String value = a instanceof DecimalMin min ? min.value() : ((DecimalMax) a).value();
        boolean inclusive = a instanceof DecimalMin m ? m.inclusive() : ((DecimalMax) a).inclusive();
        if (!Boolean.valueOf(inclusive).equals(d.getAttributes().get("inclusive"))) throw new AssertionError("inclusive");
        if (!value.equals(d.getAttributes().get("value"))) throw new AssertionError("value");
        var violations = validator.validate(new Second());
        System.out.println(a.annotationType().getSimpleName() + "/" + value + "/" + inclusive + "/"
                + (violations.isEmpty() ? "valid" : violations.iterator().next().getMessage()));
    }

    static String threshold(Class<?> annotation, String message, long bound) {
        return "<constraint-mappings xmlns=\"https://jakarta.ee/xml/ns/validation/mapping\" version=\"3.1\">"
            + "<bean class=\"example.ValidationMappingCallProbe$Second\"><field name=\"count\">"
            + "<constraint annotation=\"" + annotation.getName() + "\"><message>" + message + "</message>"
            + "<element name=\"value\">" + bound + "</element></constraint>"
            + "</field></bean></constraint-mappings>";
    }

    static String fragment(String constraints) {
        return "<constraint-mappings xmlns=\"https://jakarta.ee/xml/ns/validation/mapping\" version=\"3.1\">"
            + "<bean class=\"example.ValidationMappingCallProbe$Second\"><field name=\"shared\">"
            + constraints + "</field></bean></constraint-mappings>";
    }

    static String scalarValues(Class<?> annotation, String key, String value) {
        return """
            <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <bean class="example.ValidationMappingCallProbe$First">
                <field name="nestedScalar">
                  <constraint annotation="%s">
                    <element name="%s"><value>%s</value></element>
                  </constraint>
                </field>
              </bean>
            </constraint-mappings>
            """.formatted(annotation.getName(), key, value);
    }

    static String shortPattern(String expression) {
        return """
            <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <default-package>jakarta.validation.constraints</default-package>
              <bean class="example.ValidationMappingCallProbe$First">
                <field name="shortPattern">
                  <constraint
                    annotation="Pattern">
                    <element name="regexp">%s</element>
                  </constraint>
                </field>
              </bean>
            </constraint-mappings>
            """.formatted(expression);
    }

    static void show(InputStream in) {
        try (var factory = Validation.byDefaultProvider().configure().addMapping(in).buildValidatorFactory()) {
            var v = factory.getValidator();
            for (Object input : new Object[]{new First(), new Second()}) {
                var rows = new ArrayList<String>();
                for (var prop : v.getConstraintsForClass(input.getClass()).getConstrainedProperties()) {
                    for (var c : prop.getConstraintDescriptors()) {
                        var a = c.getAnnotation();
                        rows.add(prop.getPropertyName() + "/" + a.annotationType().getSimpleName()
                            + (a instanceof Size s ? "/" + s.min() : "")
                            + (a instanceof Min m ? "/" + m.value() + "/" + m.message() : "")
                            + (a instanceof Max m ? "/" + m.value() + "/" + m.message() : ""));
                    }
                }
                Collections.sort(rows);
                var failures = v.validate(input);
                System.out.println(rows + "/" + failures.size());
                for (var failure : failures)
                    if (failure.getMessageTemplate().startsWith("quoted/"))
                        System.out.println(failure.getMessage());
            }
        }
    }

    static void show(String xml) {
        show(new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8)));
    }

    public static void main(String[] args) throws Exception {
        Locale.setDefault(Locale.ENGLISH);
        if (args.length == 1 && args[0].equals("spec")) {
            // Hibernate Validator 9.1.6 rejects [[I and source-style names. Exercise
            // unjw's additional source spelling with distinct constraints.
            var strings = methodCounts(typeParameter(String[].class, Null.class));
            var matrix = methodCounts(typeParameter(int[][].class, NotEmpty.class));
            var binary = methodCounts(parameter(int[][].class, NotNull.class));
            if (!strings.equals("0/0/1/0") || !matrix.equals("0/0/0/1") || !binary.equals("0/0/0/1"))
                throw new AssertionError(strings + " " + matrix + " " + binary);
            return;
        }
        try (var chain = Factory.create(null)) {
            show(chain);
        }
        show(Builder.staged("staged", NotBlank.class));
        show(Builder.staged("staged", Null.class));
        show(Builder.document(First.class, "built", 1));
        show(Builder.document(First.class, "built", 4));
        String buffered = new StringBuffer(256)
            .append("<constraint-mappings xmlns=\"https://jakarta.ee/xml/ns/validation/mapping\" version=\"3.1\">")
            .append("<bean class=\"example.ValidationMappingCallProbe$First\"><field name=\"built\">")
            .append("<constraint annotation=\"jakarta.validation.constraints.Null\"/>")
            .append("</field></bean></constraint-mappings>").toString();
        show(buffered);
        show(buffered.replace(".Null", ".NotBlank"));
        show(buffered);
        Class<?> selected = First.class;
        String member = "local";
        Class<?> rule = NotBlank.class;
        show(Forwarder.create(selected, member, rule));
        rule = Null.class;
        show(Forwarder.create(selected, member, rule));
        String localRule = "<constraint annotation=\"jakarta.validation.constraints.NotEmpty\"/>";
        show(fragment(localRule));
        localRule = "<constraint annotation=\"jakarta.validation.constraints.NotBlank\"/>";
        show(fragment(localRule));
        show(Forwarder.create(First.class, "forwardedFirst", NotBlank.class));
        show(Forwarder.create(Second.class, "forwardedSecond", NotNull.class));
        show(new ByteArrayInputStream(Direct.xml().getBytes(StandardCharsets.UTF_8)));
        String variant = args.length == 0 ? "word" : "length";
        try (var local = First.class.getResourceAsStream("rules-" + variant + ".xml");
             var absolute = First.class.getResourceAsStream("/example/policies-" + variant + ".xml");
             var loader = First.class.getClassLoader().getResourceAsStream("example/loader-" + variant + ".xml");
             var fixed = First.class.getResourceAsStream("fixed.xml")) {
            show(local);
            show(absolute);
            show(loader);
            show(fixed);
        }
        Class<?> anchor = First.class;
        String fileName = "indirect-" + variant + ".xml";
        String localAlias = fileName;
        try (var stream = anchor.getResourceAsStream(localAlias)) {
            show(stream);
        }
        try (var stream = First.class.getResourceAsStream("formatted-%1$s.xml".formatted(variant))) {
            show(stream);
        }
        String localized = String.format(Locale.ROOT, "locale-%s.xml", variant);
        try (var stream = First.class.getResourceAsStream(localized)) {
            show(stream);
        }
        try (var stream = First.class.getResource("url-" + variant + ".xml").openStream()) {
            show(stream);
        }
        try (var plain = Validation.buildDefaultValidatorFactory()) {
            var validator = plain.getValidator();
            var bean = new StaticFlags();
            for (String key : new String[]{"word", "mail"})
                System.out.println(validator.validateProperty(bean, key).iterator().next().getMessage());
        }
        String address = "member@example.org";
        String suffix = args.length == 0 ? "org" : "net";
        String runtime = ".*@example[.]" + suffix;
        try (var org = expression(Pattern.class, runtime);
             var net = expression(Pattern.class, ".*@example[.]net");
             var mail = expression(Email.class, runtime);
             var format = expression(Pattern.class, "show=%s");
             var any = expression(Email.class, ".*");
             var quoted = expression(Pattern.class, "あ\\d+\"")) {
            checkExpression(org, address);
            checkExpression(net, address);
            checkExpression(mail, address);
            checkExpression(any, "invalid");
            checkExpression(format, address);
            checkExpression(mail, "member@example.net");
            checkExpression(quoted, "あ1\"");
            checkExpression(org, address);
            checkExpression(net, "member@example.net");
        }
        String flag = args.length == 0 ? "CASE_INSENSITIVE" : "MULTILINE";
        try (var insensitive = withFlags(Pattern.class, "UNICODE_CASE", flag);
             var repeated = withFlags(Pattern.class, "DOTALL", "DOTALL");
             var mail = withFlags(Email.class, flag, "UNICODE_CASE");
             var plain = expression(Pattern.class, "MEMBER@example[.]org")) {
            checkExpression(insensitive, address);
            checkExpression(repeated, address);
            checkExpression(mail, address);
            checkExpression(plain, address);
            checkExpression(insensitive, address);
        }
        try (var invalid = expression(Pattern.class, "[")) {
            invalid.getValidator().validate(new First());
            throw new AssertionError("invalid regexp accepted");
        } catch (ValidationException expected) {
            System.out.println("invalid regexp rejected");
        }
        String fraction = "4294967296.0000000000000000000" + (args.length + 1);
        boolean closed = args.length == 0;
        try (var lower = decimal(DecimalMin.class, fraction, closed);
             var upper = decimal(DecimalMax.class, fraction, false);
             var equal = decimal(DecimalMax.class, "+4.29496729600E+9", false);
             var negative = decimal(DecimalMin.class, "-1.2500", closed);
             var equalClosed = decimal(DecimalMax.class, "+4.29496729600E+9", closed);
             var minClosed = decimal(DecimalMin.class, "4294967296", true);
             var minOpen = decimal(DecimalMin.class, "4294967296", false)) {
            checkDecimal(lower);
            checkDecimal(upper);
            checkDecimal(equal);
            checkDecimal(negative);
            checkDecimal(equalClosed);
            checkDecimal(minClosed);
            checkDecimal(minOpen);
            checkDecimal(lower);
        }
        try (var strictMin = defaultLimit(DecimalMin.class, fraction, false);
             var inclusiveMin = defaultLimit(DecimalMin.class, fraction, true);
             var strictMax = defaultLimit(DecimalMax.class, "1.2300", false);
             var inclusiveMax = defaultLimit(DecimalMax.class, "1.2300", true)) {
            checkDecimal(strictMin);
            checkDecimal(inclusiveMin);
            checkDecimal(strictMax);
            checkDecimal(inclusiveMax);
        }
        try (var invalid = decimal(DecimalMin.class, "1.2.3", false)) {
            invalid.getValidator().validate(new Second());
            throw new AssertionError("invalid decimal accepted");
        } catch (ValidationException expected) {
            System.out.println("invalid decimal rejected");
        }
        checkMethod(parameter(String.class, NotBlank.class));
        checkMethod(parameter(int.class, Positive.class));
        checkMethod(typeParameter(String.class, NotEmpty.class));
        checkMethod(typeParameter(int.class, Negative.class));
        checkMethod(parameter(String[].class, NotEmpty.class));
        var docs = new Documents();
        show(docs.forField(12L, NotNull.class, "shared", First.class));
        show(docs.forField(13L, Null.class, "shared", Second.class));
        show(docs.forField(14L, NotBlank.class, "first", First.class));
        int n = args.length + 4;
        long upper = 4294967296L + args.length;
        show(threshold(Min.class, "lower {value}", 4294967297L));
        show(threshold(Min.class, "quoted/${value eq '04294967297'}/${formatter.format(value gt '4294967297' ? 'high=%d' : 'low=%d', value)}", upper + 1));
        show(threshold(Min.class, "quoted/${value eq '04294967297'}/${formatter.format(value gt '4294967297' ? 'high=%d' : 'low=%d', value)}", upper + 2));
        show(threshold(Max.class, "upper {value}", upper));
        show(threshold(Max.class, "upper {value}", -4294967297L));
        show(standard("NotEmpty", "indexed"));
        show(standard("Null", "indexed"));
        show(standard(NotBlank.class.getSimpleName(), "simple"));
        String shortName = Null.class.getSimpleName();
        show(standard(shortName, "simple"));
        show(standardClass(NotEmpty.class, "viaClass"));
        String dynamicLimit = Integer.toString(n);
        String dynamicRegex = "a." + args.length;
        show(scalarValues(Size.class, "min", dynamicLimit));
        show(scalarValues(Size.class, "max", dynamicLimit));
        show(scalarValues(Pattern.class, "regexp", dynamicRegex));
        show(shortPattern("a.*"));
        show(shortPattern("z.*"));
        show(standardLocal("viaLocal", NotBlank.class));
        show(exact(Size.class, n));
        show(exact(Size.class, 2));
        show(sized(First.class, "formatted", n));
        show(sized(First.class, "formatted", 1));
        show(annotated(Second.class, "formatted", NotNull.class));
        show(limits(Second.class, "second", n));
        show(limits(Second.class, "second", 1));
        String original = limits(First.class, "edited", 3);
        String extra = "<constraint annotation=\"jakarta.validation.constraints.Null\"/>";
        show(original);
        show(original.replace("</field>", extra + "</field>"));
        show(limits(First.class, "edited", 1).replace("</field>",
            "<constraint annotation=\"jakarta.validation.constraints.Pattern\"><element name=\"regexp\">z</element></constraint></field>"));
        show(original);
        String fixedEdit = """
            <constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <bean class="example.ValidationMappingCallProbe$First"><field name="fixedEdit">
                <constraint annotation="jakarta.validation.constraints.NotNull"/>
              </field></bean>
            </constraint-mappings>
            """;
        show(fixedEdit.replace("NotNull", "NotBlank"));
        show(fixedEdit.replace("NotNull", "NotBlank").replace("NotBlank", "NotEmpty"));
        String intermediate = original.replace("</field>", extra + "</field>");
        show(intermediate.replace("unused", "ignored").replace(".Null", ".NotBlank"));
        show(fixedEdit);
        String begin = "<constraint annotation=\"";
        String end = "\"/>";
        show(fixedEdit.replace("</field>", begin + Null.class.getName() + end + "</field>"));
        show(fixedEdit.replace("</field>",
            "<constraint annotation=\"%s\"/></field>".formatted(NotEmpty.class.getName())));
        show(fixedEdit.replace(NotNull.class.getName(), Null.class.getName()));
        show(fixedEdit.replace("</field>", String.format(java.util.Locale.ROOT,
            "<constraint annotation=\"%s\"/></field>", NotBlank.class.getName())));
        show(Paired.source().replace("NotNull", "NotEmpty"));
        show(Paired.source());
        String length = limits(First.class, "first", 8);
        show(length);
        String blank = "<constraint annotation=\"jakarta.validation.constraints.NotBlank\"/>";
        show(length.replace("</field>", blank + "</field>"));
        show(length.replace("<field name=\"first\">", "<field name=\"first\">" + blank));
        show(length);
        final String limit = "<constraint annotation=\"jakarta.validation.constraints.Size\">"
            + "<element name=\"min\">6</element></constraint>";
        show(fragment(limit));
        show(fragment(limit).replace("</field>", "<constraint annotation=\"jakarta.validation.constraints.Null\"/></field>"));
        try {
            show(docs.forField(15L, NotBlank.class, "second", First.class));
            throw new AssertionError("member of another owner accepted");
        } catch (ValidationException expected) {
            System.out.println("missing field rejected");
        }
    }
}
