import java.lang.classfile.ClassFile;

public class NativeClassfile {
    public static void main(String[] args) throws Exception {
        try (var input = NativeClassfile.class.getResourceAsStream("/sample.bin")) {
            var model = ClassFile.of().parse(input.readAllBytes());
            System.out.println(model.majorVersion());
            System.out.println(model.thisClass().asInternalName());
            System.out.println(model.methods().size());
        }
    }
}
