import java.lang.classfile.ClassFile;
import java.lang.constant.ClassDesc;
import java.lang.constant.MethodTypeDesc;
import java.lang.invoke.MethodHandles;
import java.lang.invoke.MethodType;
import org.junit.jupiter.api.Test;

import static java.lang.constant.ConstantDescs.*;
import static org.junit.jupiter.api.Assertions.assertFalse;

class MonitorOrderTest {
    @Test
    void monitorsCanBeReleasedInAcquisitionOrder() throws Throwable {
        var type = MethodTypeDesc.of(CD_void, CD_Object, CD_Object);
        byte[] bytes = ClassFile.of().build(ClassDesc.of("MonitorOrder"), c ->
                c.withMethodBody("release", type, ClassFile.ACC_STATIC, b ->
                        b.aload(0).monitorenter().aload(1).monitorenter()
                         .aload(0).monitorexit().aload(1).monitorexit().return_()));
        var lookup = MethodHandles.lookup().defineHiddenClass(bytes, true);
        var release = lookup.findStatic(lookup.lookupClass(), "release",
                MethodType.methodType(void.class, Object.class, Object.class));
        Object first = new Object();
        Object second = new Object();
        release.invokeExact(first, second);
        assertFalse(Thread.holdsLock(first));
        assertFalse(Thread.holdsLock(second));
    }
}
