package example;

import jakarta.validation.Validation;
import java.io.InputStream;

public class ValidationMappingModuleProbe {
    public static class Input {
        String first;
        String second;
        String third;
        String fourth;
        String fifth;
        String sixth;
        String seventh;
    }

    static void check(InputStream xml) throws Exception {
        if (xml == null) throw new AssertionError("missing module resource");
        try (xml; var factory = Validation.byDefaultProvider().configure()
                .addMapping(xml).buildValidatorFactory()) {
            var validator = factory.getValidator();
            var errors = validator.validate(new Input());
            System.out.println(errors.size() + "/" + errors.iterator().next().getPropertyPath());
        }
    }

    public static void main(String[] args) throws Exception {
        var module = Input.class.getModule();
        String variant = args.length == 0 ? "required" : args[0];
        check(module.getResourceAsStream("example/first-" + variant + ".xml"));
        check(module.getResourceAsStream("/example/second-%s.xml".formatted(variant)));
        String scope = args.length > 1 ? args[1] : "profile";
        check(module.getResourceAsStream("example/rules-" + scope + "/entity-" + variant + ".xml"));
        check(Input.class.getResourceAsStream("rules-%s/%s/fourth.xml".formatted(scope, variant)));
        check(Input.class.getResourceAsStream(new StringBuilder("local-")
                .append(variant).append('-').append(5).append(".xml").toString()));
        var path = new StringBuffer("example/buffer-");
        path.append(scope);
        path.append('/');
        path.append(variant).append(".xml");
        String resource = path.toString();
        check(module.getResourceAsStream(resource));
        check(Input.class.getResourceAsStream("local-" + Input.class.getSimpleName()
                + "-" + (args.length + 7) + ".xml"));
        try (var factory = Validation.buildDefaultValidatorFactory()) {
            System.out.println(factory.getValidator().validate(new Input()).size());
        }
    }
}
