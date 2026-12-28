import java.lang.classfile.Opcode;
import java.lang.classfile.constantpool.ConstantPoolBuilder;
import java.lang.classfile.instruction.ConstantInstruction;

public class OpenJdkLdcIndexProbe {
    public static void main(String[] args) {
        ConstantPoolBuilder pool = ConstantPoolBuilder.of();
        for (int i = 1; i <= 256; i++) {
            var entry = pool.intEntry(i);
            if (entry.index() != i) throw new AssertionError("index " + i);
            if (i < 255) continue;
            if (ConstantInstruction.ofLoad(Opcode.LDC_W, entry).constantEntry() != entry)
                throw new AssertionError("wide index " + i);
            try {
                var instruction = ConstantInstruction.ofLoad(Opcode.LDC, entry);
                if (i > 255 || instruction.constantEntry() != entry)
                    throw new AssertionError("narrow index " + i);
            } catch (IllegalArgumentException ex) {
                if (i <= 255) throw ex;
            }
        }
    }
}
