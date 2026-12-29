import jakarta.validation.*;
import jakarta.validation.constraints.*;
import java.util.*;

public class ValidationEmptyProbe {
    static final String EMPTY="${empty validatedValue ? 'empty' : 'present'}";
    @Null(message=EMPTY) Map<String,String> mapping;
    @Null(message=EMPTY) List<Integer> list;
    @Null(message=EMPTY) String[] names;
    @Null(message=EMPTY) int[] numbers;
    @Null(message=EMPTY) Object other;
    @Null(message="${empty validatedValue.names}|${not empty validatedValue.list}") ValidationEmptyProbe bean;
    public String[] getNames(){return names;}
    public List<Integer> getList(){return list;}
    public static void main(String[] args) {
        try(var f=Validation.buildDefaultValidatorFactory()) {
            Validator v=f.getValidator();
            ValidationEmptyProbe t=new ValidationEmptyProbe();
            t.bean=t;
            for(int n=0;n<2;n++){
                t.mapping=n==0?Map.of():Map.of("k","v");
                t.list=n==0?List.of():List.of(1);
                t.names=new String[n];
                t.numbers=new int[n];
                t.other=t.list;
                for(String p:new String[]{"mapping","list","names","numbers","other","bean"})
                    for(var failure:v.validateProperty(t,p))
                        System.out.println(p+" "+failure.getMessage());
            }
            for(Object value:new Object[]{""," ",new StringBuilder(),new Object[0],new int[0],new int[0][],new String[1],1,Map.of(),Set.of(),Set.of(1)}) {
                t.other=value;
                for(var failure:v.validateProperty(t,"other")) System.out.println(failure.getMessage());
            }
        }
    }
}
