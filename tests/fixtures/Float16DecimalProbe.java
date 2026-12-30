// Pass --add-modules jdk.incubator.vector to javac, java and the unjw archive command.
import java.math.BigDecimal;
import jdk.incubator.vector.Float16;

public class Float16DecimalProbe {
    static void show(Float16 v) {
        System.out.println(Float16.float16ToRawShortBits(v) + "/" + v.floatValue()
                + "/" + v.doubleValue() + "/" + Float16.toHexString(v));
    }

    public static void main(String[] args) {
        BigDecimal epsilon = BigDecimal.valueOf(1, 10000);
        for (Float16 v : new Float16[]{Float16.valueOf(0), Float16.MIN_VALUE,
                Float16.multiply(Float16.valueOf(3), Float16.MIN_VALUE), Float16.MIN_NORMAL,
                Float16.valueOf(1.0f), Float16.MAX_VALUE}) {
            show(v);
            show(Float16.nextUp(v));
            show(Float16.nextDown(v));
            Float16 ulp = Float16.ulp(v);
            show(ulp);
            BigDecimal mid = new BigDecimal(v.doubleValue() + ulp.doubleValue() * 0.5);
            for (BigDecimal n : new BigDecimal[]{mid.subtract(epsilon), mid, mid.add(epsilon)}) {
                show(Float16.valueOf(n));
                show(Float16.valueOf(n.negate()));
            }
        }
        show(Float16.POSITIVE_INFINITY);
        show(Float16.NEGATIVE_INFINITY);
        show(Float16.valueOf(new BigDecimal("-1e-1000")));
        show(Float16.valueOf(new BigDecimal("1e1000")));
    }
}
