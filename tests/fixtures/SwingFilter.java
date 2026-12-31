import java.util.*;
import java.math.*;
import javax.swing.RowFilter;
import static javax.swing.RowFilter.ComparisonType.*;

public class SwingFilter extends RowFilter.Entry<String,Integer> {
    Object[] row;
    SwingFilter(Object... row){this.row=row;}
    public String getModel(){return "table";}
    public Integer getIdentifier(){return 1;}
    public int getValueCount(){return row.length;}
    public Object getValue(int i){return row[i];}

    static void number(Number ref, Number value) {
        SwingFilter item=new SwingFilter(value);
        for(RowFilter.ComparisonType t: RowFilter.ComparisonType.values()){
            RowFilter<String,Integer> f=RowFilter.numberFilter(t,ref);
            System.out.print(f.include(item) ? "1" : "0");
        }
        System.out.println();
    }
    public static void main(String[] args){
        SwingFilter item = new SwingFilter("Alpha", 42, null, new Date(3000));
        RowFilter<String,Integer> regex=RowFilter.regexFilter("ph",5,0);
        RowFilter<String,Integer> above=RowFilter.numberFilter(AFTER,40,1);
        Date threshold = new Date(2000);
        RowFilter<String,Integer> later=RowFilter.dateFilter(AFTER,threshold,3);
        threshold.setTime(4000);
        System.out.println(regex.include(item)+" "+above.include(item)+" "+later.include(item));
        System.out.println(RowFilter.<String,Integer>regexFilter("^$",2).include(item));
        List<RowFilter<String,Integer>> list=new ArrayList<>();
        list.add(regex);
        list.add(RowFilter.notFilter(above));
        RowFilter<String,Integer> all=RowFilter.andFilter(list);
        RowFilter<String,Integer> any=RowFilter.orFilter(list);
        list.clear();
        System.out.println(all.include(item)+" "+any.include(item)+" "+
            RowFilter.andFilter(list).include(item)+" "+RowFilter.orFilter(list).include(item));
        number(100,100);
        number(1L,2);
        number(2.75,2.25);
        number(9007199254740993L,9007199254740992d);
        number(new BigInteger("99999999999999999999"),new BigDecimal("1E+20"));
        number(new BigDecimal("10.00"),10);
        number(3,Double.NaN);
        number(Double.NEGATIVE_INFINITY,0L);
        number(-0.0,0.0);
        try {RowFilter.regexFilter("ok",-1);}catch(IllegalArgumentException e){System.out.println("negative");}
        try {RowFilter.numberFilter(null,1);}catch(IllegalArgumentException e){System.out.println("null type");}
        try {RowFilter.notFilter(null);}catch(IllegalArgumentException e){System.out.println("null filter");}
    }
}
