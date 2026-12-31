// SPDX-License-Identifier: Apache-2.0

package others;

import java.lang.classfile.*;
import java.lang.constant.*;
import java.util.ArrayList;
import java.util.List;
import java.util.function.Consumer;
import org.junit.jupiter.api.Test;
import static java.lang.constant.ConstantDescs.*;
import static java.lang.classfile.Opcode.*;
import static org.junit.jupiter.api.Assertions.*;

class InstructionEmissionTest {
    // Inspect instructions before they reach the writer. Individual opcodes
    // have different stack requirements and are not a standalone method body.
    private static void check(Opcode expected, Consumer<CodeBuilder> emit) {
        List<Opcode> actual = new ArrayList<>();
        ClassFile.of().build(ClassDesc.of("test.Sample"), builder ->
                builder.withMethodBody("example", MethodTypeDesc.of(CD_void), ClassFile.ACC_STATIC, code -> {
                    code.transforming((out, element) -> {
                        if (element instanceof Instruction instruction) actual.add(instruction.opcode());
                    }, emit);
                    code.return_();
                }));
        assertEquals(List.of(expected), actual);
    }

    @Test
    void emitFieldAccess3880() {
        check(GETSTATIC, b -> b.fieldAccess(GETSTATIC, b.constantPool().fieldRefEntry(CD_Integer, "MAX_VALUE", CD_int)));
    }

    @Test
    void emitAastore3907() {
        check(AASTORE, b -> b.aastore());
    }

    @Test
    void emitAnewarray3909() {
        check(ANEWARRAY, b -> b.anewarray(b.constantPool().classEntry(CD_String)));
    }

    @Test
    void emitAnewarray3910() {
        check(ANEWARRAY, b -> b.anewarray(CD_String));
    }

    @Test
    void emitAthrow3914() {
        check(ATHROW, b -> b.athrow());
    }

    @Test
    void emitBaload3915() {
        check(BALOAD, b -> b.baload());
    }

    @Test
    void emitBastore3916() {
        check(BASTORE, b -> b.bastore());
    }

    @Test
    void emitCaload3918() {
        check(CALOAD, b -> b.caload());
    }

    @Test
    void emitCastore3919() {
        check(CASTORE, b -> b.castore());
    }

    @Test
    void emitCheckcast3920() {
        check(CHECKCAST, b -> b.checkcast(b.constantPool().classEntry(CD_String)));
    }

    @Test
    void emitD2f3922() {
        check(D2F, b -> b.d2f());
    }

    @Test
    void emitD2l3924() {
        check(D2L, b -> b.d2l());
    }

    @Test
    void emitDaload3926() {
        check(DALOAD, b -> b.daload());
    }

    @Test
    void emitDastore3927() {
        check(DASTORE, b -> b.dastore());
    }

    @Test
    void emitDcmpg3928() {
        check(DCMPG, b -> b.dcmpg());
    }

    @Test
    void emitDcmpl3929() {
        check(DCMPL, b -> b.dcmpl());
    }

    @Test
    void emitDconst_03930() {
        check(DCONST_0, b -> b.dconst_0());
    }

    @Test
    void emitDdiv3932() {
        check(DDIV, b -> b.ddiv());
    }

    @Test
    void emitDmul3934() {
        check(DMUL, b -> b.dmul());
    }

    @Test
    void emitDneg3935() {
        check(DNEG, b -> b.dneg());
    }

    @Test
    void emitDrem3936() {
        check(DREM, b -> b.drem());
    }

    @Test
    void emitDsub3939() {
        check(DSUB, b -> b.dsub());
    }

    @Test
    void emitDup2_x23943() {
        check(DUP2_X2, b -> b.dup2_x2());
    }

    @Test
    void emitDup_x13944() {
        check(DUP_X1, b -> b.dup_x1());
    }

    @Test
    void emitDup_x23945() {
        check(DUP_X2, b -> b.dup_x2());
    }

    @Test
    void emitF2d3946() {
        check(F2D, b -> b.f2d());
    }

    @Test
    void emitF2l3948() {
        check(F2L, b -> b.f2l());
    }

    @Test
    void emitFadd3949() {
        check(FADD, b -> b.fadd());
    }

    @Test
    void emitFaload3950() {
        check(FALOAD, b -> b.faload());
    }

    @Test
    void emitFastore3951() {
        check(FASTORE, b -> b.fastore());
    }

    @Test
    void emitFcmpg3952() {
        check(FCMPG, b -> b.fcmpg());
    }

    @Test
    void emitFcmpl3953() {
        check(FCMPL, b -> b.fcmpl());
    }

    @Test
    void emitFconst_03954() {
        check(FCONST_0, b -> b.fconst_0());
    }

    @Test
    void emitFconst_23956() {
        check(FCONST_2, b -> b.fconst_2());
    }

    @Test
    void emitFdiv3957() {
        check(FDIV, b -> b.fdiv());
    }

    @Test
    void emitFload3958() {
        check(FLOAD_2, b -> b.fload(2));
    }

    @Test
    void emitFmul3959() {
        check(FMUL, b -> b.fmul());
    }

    @Test
    void emitFneg3960() {
        check(FNEG, b -> b.fneg());
    }

    @Test
    void emitFrem3961() {
        check(FREM, b -> b.frem());
    }

    @Test
    void emitFreturn3962() {
        check(FRETURN, b -> b.freturn());
    }

    @Test
    void emitFsub3964() {
        check(FSUB, b -> b.fsub());
    }

    @Test
    void emitGetfield3965() {
        check(GETFIELD, b -> b.getfield(b.constantPool().fieldRefEntry(CD_Integer, "MAX_VALUE", CD_int)));
    }

    @Test
    void emitGetstatic3967() {
        check(GETSTATIC, b -> b.getstatic(b.constantPool().fieldRefEntry(CD_Integer, "MAX_VALUE", CD_int)));
    }

    @Test
    void emitGetstatic3968() {
        check(GETSTATIC, b -> b.getstatic(CD_String, "sample", CD_String));
    }

    @Test
    void emitI2b3971() {
        check(I2B, b -> b.i2b());
    }

    @Test
    void emitI2c3972() {
        check(I2C, b -> b.i2c());
    }

    @Test
    void emitI2f3974() {
        check(I2F, b -> b.i2f());
    }

    @Test
    void emitI2s3976() {
        check(I2S, b -> b.i2s());
    }

    @Test
    void emitIand3979() {
        check(IAND, b -> b.iand());
    }

    @Test
    void emitIastore3980() {
        check(IASTORE, b -> b.iastore());
    }

    @Test
    void emitIf_acmpeq3989() {
        check(IF_ACMPEQ, b -> b.if_acmpeq(b.startLabel()));
    }

    @Test
    void emitIf_acmpne3990() {
        check(IF_ACMPNE, b -> b.if_acmpne(b.startLabel()));
    }

    @Test
    void emitIf_icmpge3992() {
        check(IF_ICMPGE, b -> b.if_icmpge(b.startLabel()));
    }

    @Test
    void emitIf_icmpgt3993() {
        check(IF_ICMPGT, b -> b.if_icmpgt(b.startLabel()));
    }

    @Test
    void emitIf_icmple3994() {
        check(IF_ICMPLE, b -> b.if_icmple(b.startLabel()));
    }

    @Test
    void emitIf_icmplt3995() {
        check(IF_ICMPLT, b -> b.if_icmplt(b.startLabel()));
    }

    @Test
    void emitIf_icmpne3996() {
        check(IF_ICMPNE, b -> b.if_icmpne(b.startLabel()));
    }

    @Test
    void emitIfnonnull3997() {
        check(IFNONNULL, b -> b.ifnonnull(b.startLabel()));
    }

    @Test
    void emitIfnull3998() {
        check(IFNULL, b -> b.ifnull(b.startLabel()));
    }

    @Test
    void emitIfle4002() {
        check(IFLE, b -> b.ifle(b.startLabel()));
    }

    @Test
    void emitIfne4004() {
        check(IFNE, b -> b.ifne(b.startLabel()));
    }

    @Test
    void emitImul4007() {
        check(IMUL, b -> b.imul());
    }

    @Test
    void emitInstanceOf4009() {
        check(INSTANCEOF, b -> b.instanceOf(b.constantPool().classEntry(CD_String)));
    }

    @Test
    void emitInvokeinterface4013() {
        check(INVOKEINTERFACE, b -> b.invokeinterface(b.constantPool().interfaceMethodRefEntry(ClassDesc.of("java.util.List"), "size", MethodTypeDesc.of(CD_int))));
    }

    @Test
    void emitInvokespecial4015() {
        check(INVOKESPECIAL, b -> b.invokespecial(b.constantPool().interfaceMethodRefEntry(ClassDesc.of("java.util.List"), "size", MethodTypeDesc.of(CD_int))));
    }

    @Test
    void emitInvokespecial4016() {
        check(INVOKESPECIAL, b -> b.invokespecial(b.constantPool().methodRefEntry(CD_String, "length", MethodTypeDesc.of(CD_int))));
    }

    @Test
    void emitInvokestatic4019() {
        check(INVOKESTATIC, b -> b.invokestatic(b.constantPool().interfaceMethodRefEntry(ClassDesc.of("java.util.List"), "size", MethodTypeDesc.of(CD_int))));
    }

    @Test
    void emitInvokestatic4020() {
        check(INVOKESTATIC, b -> b.invokestatic(b.constantPool().methodRefEntry(CD_String, "length", MethodTypeDesc.of(CD_int))));
    }

    @Test
    void emitInvokestatic4022() {
        check(INVOKESTATIC, b -> b.invokestatic(CD_String, "sample", MethodTypeDesc.of(CD_int), true));
    }

    @Test
    void emitInvokevirtual4023() {
        check(INVOKEVIRTUAL, b -> b.invokevirtual(b.constantPool().methodRefEntry(CD_String, "length", MethodTypeDesc.of(CD_int))));
    }

    @Test
    void emitInvokevirtual4024() {
        check(INVOKEVIRTUAL, b -> b.invokevirtual(CD_String, "sample", MethodTypeDesc.of(CD_int)));
    }

    @Test
    void emitIor4025() {
        check(IOR, b -> b.ior());
    }

    @Test
    void emitIrem4026() {
        check(IREM, b -> b.irem());
    }

    @Test
    void emitIshl4028() {
        check(ISHL, b -> b.ishl());
    }

    @Test
    void emitIshr4029() {
        check(ISHR, b -> b.ishr());
    }

    @Test
    void emitIsub4031() {
        check(ISUB, b -> b.isub());
    }

    @Test
    void emitIushr4032() {
        check(IUSHR, b -> b.iushr());
    }

    @Test
    void emitIxor4033() {
        check(IXOR, b -> b.ixor());
    }

    @Test
    void emitL2d4035() {
        check(L2D, b -> b.l2d());
    }

    @Test
    void emitL2f4036() {
        check(L2F, b -> b.l2f());
    }

    @Test
    void emitLaload4039() {
        check(LALOAD, b -> b.laload());
    }

    @Test
    void emitLand4040() {
        check(LAND, b -> b.land());
    }

    @Test
    void emitLastore4041() {
        check(LASTORE, b -> b.lastore());
    }

    @Test
    void emitLcmp4042() {
        check(LCMP, b -> b.lcmp());
    }

    @Test
    void emitLdc4046() {
        check(LDC, b -> b.ldc(b.constantPool().intEntry(90000)));
    }

    @Test
    void emitLdiv4047() {
        check(LDIV, b -> b.ldiv());
    }

    @Test
    void emitLmul4049() {
        check(LMUL, b -> b.lmul());
    }

    @Test
    void emitLneg4050() {
        check(LNEG, b -> b.lneg());
    }

    @Test
    void emitLor4051() {
        check(LOR, b -> b.lor());
    }

    @Test
    void emitLrem4052() {
        check(LREM, b -> b.lrem());
    }

    @Test
    void emitLshl4054() {
        check(LSHL, b -> b.lshl());
    }

    @Test
    void emitLshr4055() {
        check(LSHR, b -> b.lshr());
    }

    @Test
    void emitLsub4057() {
        check(LSUB, b -> b.lsub());
    }

    @Test
    void emitLushr4058() {
        check(LUSHR, b -> b.lushr());
    }

    @Test
    void emitLxor4059() {
        check(LXOR, b -> b.lxor());
    }

    @Test
    void emitMultianewarray4062() {
        check(MULTIANEWARRAY, b -> b.multianewarray(b.constantPool().classEntry(CD_String.arrayType(2)), 2));
    }

    @Test
    void emitNew_4064() {
        check(NEW, b -> b.new_(b.constantPool().classEntry(CD_String)));
    }

    @Test
    void emitPutfield4069() {
        check(PUTFIELD, b -> b.putfield(b.constantPool().fieldRefEntry(CD_Integer, "MAX_VALUE", CD_int)));
    }

    @Test
    void emitPutstatic4071() {
        check(PUTSTATIC, b -> b.putstatic(b.constantPool().fieldRefEntry(CD_Integer, "MAX_VALUE", CD_int)));
    }

    @Test
    void emitPutstatic4072() {
        check(PUTSTATIC, b -> b.putstatic(CD_String, "sample", CD_String));
    }

    @Test
    void emitSaload4074() {
        check(SALOAD, b -> b.saload());
    }

    @Test
    void emitSastore4075() {
        check(SASTORE, b -> b.sastore());
    }

    @Test
    void emitSwap4077() {
        check(SWAP, b -> b.swap());
    }
}
