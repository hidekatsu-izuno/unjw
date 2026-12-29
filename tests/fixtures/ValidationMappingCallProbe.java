package example;

import jakarta.validation.*;
import jakarta.validation.constraints.*;
import java.io.*;
import java.nio.charset.StandardCharsets;
import java.util.*;

public class ValidationMappingCallProbe {
    public static class First {
        String shared;
        String first = "";
        String getFirst() { return first; }
    }
    public static class Second {
        String shared = "abc";
        String second = "ab";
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

    static String limits(Class<?> owner, String field, int minimum) {
        return "<constraint-mappings xmlns=\"https://jakarta.ee/xml/ns/validation/mapping\" version=\"3.1\">"
            + "<bean class=\"" + owner.getName() + "\"><field name=\"" + field + "\">"
            + "<constraint annotation=\"jakarta.validation.constraints.Size\">"
            + "<element name=\"min\">" + minimum + "</element></constraint>"
            + "</field></bean></constraint-mappings>";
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
                            + (a instanceof Size s ? "/" + s.min() : ""));
                    }
                }
                Collections.sort(rows);
                System.out.println(rows + "/" + v.validate(input).size());
            }
        }
    }

    static void show(String xml) {
        show(new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8)));
    }

    public static void main(String[] args) {
        var docs = new Documents();
        show(docs.forField(12L, NotNull.class, "shared", First.class));
        show(docs.forField(13L, Null.class, "shared", Second.class));
        show(docs.forField(14L, NotBlank.class, "first", First.class));
        int n = args.length + 4;
        show(limits(Second.class, "second", n));
        show(limits(Second.class, "second", 1));
        show(limits(First.class, "first", 8));
        try {
            show(docs.forField(15L, NotBlank.class, "second", First.class));
            throw new AssertionError("member of another owner accepted");
        } catch (ValidationException expected) {
            System.out.println("missing field rejected");
        }
    }
}
