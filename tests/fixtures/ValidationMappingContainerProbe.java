package example;
import jakarta.validation.*;
import java.io.ByteArrayInputStream;
import java.nio.charset.StandardCharsets;
import jakarta.validation.constraints.NotNull;
import java.util.*;

public class ValidationMappingContainerProbe {
    public interface Later {}
    public interface Other {}
    public static class Child {
        @NotNull(groups=Later.class) String id;
    }
    public static class Order<T extends Number> {
        public class Batch {
            List<T> values;
            Batch(T value) { values = List.of(value); }
        }
        Map<String,List<T>> items = new HashMap<>();
        Child child = new Child();
        String code = "wrong";
        public <T extends CharSequence> List<T> update(List<T> names) {throw new AssertionError();}
    }
    static void report(Set<? extends ConstraintViolation<?>> violations) {
        var rows = new ArrayList<String>();
        for (var item : violations) {
            rows.add(item.getPropertyPath()+" "+item.getConstraintDescriptor().getAnnotation().annotationType().getSimpleName());
        }
        Collections.sort(rows);
        System.out.println(rows);
    }
    static void check(Validator validator) throws Exception {
        var info = validator.getConstraintsForClass(Order.class).getConstraintsForProperty("items");
        System.out.println(info == null ? 0 : info.getConstrainedContainerElementTypes().size());
        var order = new Order<Integer>();
        report(validator.validate(order.new Batch(0)));
        order.items.put("", List.of(1,0));
        report(validator.validate(order));
        order.items.clear();
        order.child.id = "item";
        report(validator.validate(order));
        report(validator.validate(order, Other.class, jakarta.validation.groups.Default.class));
        order.code = "abc";
        report(validator.validate(order));
        var v = validator.forExecutables();
        var m = Order.class.getMethod("update", List.class);
        report(v.validateParameters(order,m,new Object[]{List.of("")}));
        report(v.validateReturnValue(order,m,Collections.singletonList(null)));
    }
    public static void main(String[] args) throws Exception {
        // Select the same compiled declaration with a qualified class name.
        String xml;
        try (var source = ValidationMappingContainerProbe.class.getResourceAsStream("/META-INF/constraints.xml")) {
            xml = new String(source.readAllBytes(), StandardCharsets.UTF_8)
                .replace("ValidationMappingContainerProbe$Later", Later.class.getName());
        }
        try (var f=Validation.buildDefaultValidatorFactory();
             var g=Validation.byDefaultProvider().configure().ignoreXmlConfiguration().buildValidatorFactory()) {
            check(f.getValidator());
            check(g.getValidator());
        }
        try (var configured = Validation.byDefaultProvider().configure().ignoreXmlConfiguration()
                .addMapping(new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8)))
                .buildValidatorFactory()) {
            check(configured.getValidator());
        }
    }
}
