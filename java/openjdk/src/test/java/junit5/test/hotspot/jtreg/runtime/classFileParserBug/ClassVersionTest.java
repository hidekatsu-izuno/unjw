import java.lang.classfile.ClassFile;
import java.lang.constant.ClassDesc;
import java.lang.invoke.MethodHandles;
import org.junit.jupiter.params.ParameterizedTest;
import org.junit.jupiter.params.provider.ValueSource;

import static org.junit.jupiter.api.Assertions.assertEquals;

class ClassVersionTest {
    @ParameterizedTest
    @ValueSource(ints = {53, 54, 55, 56})
    void acceptsClassFileVersion(int major) throws Exception {
        String name = "Class" + major;
        byte[] bytes = ClassFile.of().build(ClassDesc.of(name), c -> c.withVersion(major, 0));
        assertEquals(name, MethodHandles.lookup().defineClass(bytes).getName());
    }
}
