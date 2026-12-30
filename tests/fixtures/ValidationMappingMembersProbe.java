package example;

import jakarta.validation.*;
import java.io.ByteArrayInputStream;
import java.nio.charset.StandardCharsets;
import java.util.*;

public class ValidationMappingMembersProbe {
    public static class Bean {
        String first;
        String second;
        String fixed;
        public String getLeft() { return null; }
        public String getRight() { return null; }
        public void accept(String text, int count) {}
        public void accept(Integer number, int count) {}
        public void other(String text, long count) {}
        public void update(String text) {}
        public void update(Integer number) {}
    }

    static ValidatorFactory factory(String field, String getter, String method, String type, String last) {
        String xml = """
            <v:constraint-mappings xmlns:v="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
              <v:default-package>jakarta.validation.constraints</v:default-package>
              <v:bean class="example.ValidationMappingMembersProbe$Bean">
                <v:field name="fixed"><v:constraint annotation="NotNull"/></v:field>
                <v:field name="%s"><v:constraint annotation="NotNull">
                  <v:message><![CDATA[</v:field>]]></v:message>
                </v:constraint></v:field>
                <!-- <v:field name="absent"/> -->
                <v:getter name="%s"><v:constraint annotation="NotBlank"/></v:getter>
                <v:method name="%s">
                  <v:parameter type="%s"><v:constraint annotation="NotNull"/></v:parameter>
                  <v:parameter type="int"/>
                </v:method>
                <v:method name="update">
                  <v:parameter type="%s"><v:constraint annotation="NotNull"/></v:parameter>
                </v:method>
              </v:bean>
            </v:constraint-mappings>
            """.formatted(field, getter, method, type, last);
        return Validation.byDefaultProvider().configure()
            .addMapping(new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8))).buildValidatorFactory();
    }

    static void show(ValidatorFactory factory) throws Exception {
        var bean = new Bean();
        var v = factory.getValidator();
        var info = v.getConstraintsForClass(Bean.class);
        var failures = new ArrayList<String>();
        for (var failure : v.validate(bean))
            failures.add(failure.getPropertyPath() + "/" + failure.getMessage());
        Collections.sort(failures);
        System.out.println(failures);
        for (var type : new Class<?>[]{String.class, Integer.class}) {
            var accept = Bean.class.getMethod("accept", type, int.class);
            var update = Bean.class.getMethod("update", type);
            var exec = v.forExecutables();
            System.out.println(type.getName() + "/"
                + (info.getConstraintsForMethod("accept", type, int.class) != null) + "/"
                + exec.validateParameters(bean, accept, new Object[]{null, 1}).size() + "/"
                + (info.getConstraintsForMethod("update", type) != null) + "/"
                + exec.validateParameters(bean, update, new Object[]{null}).size());
        }
    }

    public static void main(String[] args) throws Exception {
        Locale.setDefault(Locale.US);
        String[] names = {"first", "second", "left", "right", "accept", "java.lang.String", "java.lang.Integer"};
        try (var a = factory(names[0], names[2], names[4], names[5], names[6]);
             var b = factory(names[1], names[3], names[4], names[6], names[5])) {
            show(a);
            show(b);
            show(a);
        }
    }
}
