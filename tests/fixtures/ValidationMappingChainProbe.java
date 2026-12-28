package example;

import jakarta.validation.*;
import jakarta.validation.constraints.*;
import java.io.ByteArrayInputStream;
import java.nio.charset.StandardCharsets;

public class ValidationMappingChainProbe {
    public static class Root {
        @Size(min=2) public String value() { throw new AssertionError(); }
        @Size(min=2) public String annotated() { throw new AssertionError(); }
    }
    public static class Middle extends Root {
        @Pattern(regexp="a.*") public String value() { throw new AssertionError(); }
        @Pattern(regexp="a.*") public String annotated() { throw new AssertionError(); }
    }
    public static class Leaf extends Middle {
        @Size(max=3) public String value() { throw new AssertionError(); }
        @Size(max=3) public String annotated() { throw new AssertionError(); }
    }

    public static class Sibling extends Root {
        @NotNull public String value() { throw new AssertionError(); }
        @NotNull public String annotated() { throw new AssertionError(); }
    }

    static void inspect(Validator v, Object bean, String name) throws Exception {
        var type = bean.getClass();
        var info = v.getConstraintsForClass(type).getConstraintsForMethod(name);
        System.out.print(info == null ? "-" : info.getReturnValueDescriptor().getConstraintDescriptors().size() + "");
        for (var method : new java.lang.reflect.Method[]{Root.class.getMethod(name), type.getMethod(name)}) {
            for (String value : new String[]{null, "", " ", "ab", "abcd"})
                System.out.print("/" + v.forExecutables().validateReturnValue(bean, method, value).size());
        }
        System.out.println();
    }
    static void check(Validator v) throws Exception {
        for (String name : new String[]{"value", "annotated"}) {
            inspect(v, new Root(), name);
            inspect(v, new Middle(), name);
            inspect(v, new Leaf(), name);
            inspect(v, new Sibling(), name);
        }
    }
    public static void main(String[] args) throws Exception {
        String[] names = {"root", "middle", "leaf"};
        String[] xml = new String[3];
        for (int i=0; i<3; i++) {
            try (var in = ValidationMappingChainProbe.class.getResourceAsStream("/META-INF/" + names[i] + ".xml")) {
                xml[i] = new String(in.readAllBytes(), StandardCharsets.UTF_8);
            }
        }
        try (var base = Validation.buildDefaultValidatorFactory()) {
            check(base.getValidator());
            for (int mode=0; mode<2; mode++) {
                for (int mask=0; mask<8; mask++) {
                    var config = Validation.byDefaultProvider().configure().ignoreXmlConfiguration();
                    for (int i=0; i<3; i++) {
                        String text = xml[i];
                        if ((mask & (1 << i)) == 0) {
                            if (mode == 0) continue;
                            text = text.substring(0, text.indexOf("<method")) + text.substring(text.indexOf("</bean>"));
                        }
                        config.addMapping(new ByteArrayInputStream(text.getBytes(StandardCharsets.UTF_8)));
                    }
                    try (var factory = config.buildValidatorFactory()) {
                        System.out.println(mode + ":" + mask);
                        check(factory.usingContext().getValidator());
                    }
                }
            }
            check(base.getValidator());
        }
    }
}
