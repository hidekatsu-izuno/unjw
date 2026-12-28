package example;

import jakarta.validation.*;
import jakarta.validation.constraints.*;
import java.io.InputStream;
import java.util.ArrayList;
import java.util.Collections;

public class ValidationMappingOverrideChainProbe {
    public static class Exact implements ConstraintValidator<Size, String> {
        public boolean isValid(String s, ConstraintValidatorContext ctx) {
            return "x".equals(s);
        }
    }
    public static class Root {
        @Size(min=2) public String value() { throw new AssertionError(); }
    }
    public static class Middle extends Root {
        @Pattern(regexp="a.*") public String value() { throw new AssertionError(); }
    }
    public static class Leaf extends Middle {
        @NotBlank public String value() { throw new AssertionError(); }
    }
    static InputStream xml(String name) {
        return ValidationMappingOverrideChainProbe.class.getResourceAsStream("/META-INF/" + name + ".xml");
    }
    static void check(Validator validator) throws Exception {
        for (Object bean : new Object[]{new Root(), new Middle(), new Leaf()}) {
            var type = bean.getClass();
            var result = validator.getConstraintsForClass(type)
                .getConstraintsForMethod("value").getReturnValueDescriptor();
            var names = new ArrayList<String>();
            for (var descriptor : result.getConstraintDescriptors()) {
                var name = descriptor.getAnnotation().annotationType().getSimpleName();
                names.add(name + descriptor.getConstraintValidatorClasses().contains(Exact.class));
            }
            Collections.sort(names);
            System.out.print(names);
            for (var method : new java.lang.reflect.Method[]{Root.class.getMethod("value"), type.getMethod("value")}) {
                for (String s : new String[]{null, "", "x", "ab", "abcd"})
                    System.out.print("/" + validator.forExecutables().validateReturnValue(bean, method, s).size());
            }
            System.out.println();
        }
    }
    public static void main(String[] args) throws Exception {
        try (var base = Validation.buildDefaultValidatorFactory();
             var plain = Validation.byDefaultProvider().configure().ignoreXmlConfiguration().buildValidatorFactory()) {
            check(base.getValidator());
            check(plain.getValidator());
            for (int mask=0; mask<8; mask++) {
                try (var definitions = xml("definitions"); var root = xml("root"); var middle = xml("middle")) {
                    var config = Validation.byDefaultProvider().configure().ignoreXmlConfiguration();
                    if ((mask & 4) != 0) config.addMapping(definitions);
                    if ((mask & 1) != 0) config.addMapping(root);
                    if ((mask & 2) != 0) config.addMapping(middle);
                    try (var factory = config.buildValidatorFactory()) {
                        System.out.println(mask);
                        check(factory.usingContext().getValidator());
                    }
                }
            }
            check(plain.getValidator());
            check(base.getValidator());
        }
    }
}
