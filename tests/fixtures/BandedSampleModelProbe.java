import java.awt.image.*;
import java.util.Arrays;

public class BandedSampleModelProbe {
    static void describe(SampleModel model) {
        ComponentSampleModel m=(ComponentSampleModel)model;
        DataBuffer b=m.createDataBuffer();
        // JDK-6588409: compare the hash of the same public layout across VMs.
        ComponentSampleModel layout = new ComponentSampleModel(m.getDataType(), m.getWidth(),
            m.getHeight(), m.getPixelStride(), m.getScanlineStride(), m.getBankIndices(), m.getBandOffsets());
        System.out.println(m.getWidth()+"x"+m.getHeight()+" "+m.getDataType()+" "+m.getTransferType()
            +" "+m.getPixelStride()+" "+m.getScanlineStride()+" "+m.getNumBands()+" "+m.getNumDataElements()
            +" "+m.getOffset(1,1)+" "+m.getOffset(1,1,1)+" "+layout.hashCode());
        System.out.println(Arrays.toString(m.getSampleSize())+" "+m.getSampleSize(1)+" "
            +Arrays.toString(m.getBankIndices())+" "+Arrays.toString(m.getBandOffsets())+" "
            +b.getNumBanks()+" "+b.getSize());
    }
    static void transfer(SampleModel m,DataBuffer b,Object values) {
        m.setDataElements(0,0,2,1,values,b);
        Object result=m.getDataElements(0,0,2,1,null,b);
        System.out.println(Arrays.deepToString(new Object[]{result}));
        Object pixel=m.getDataElements(1,0,null,b);
        System.out.println((pixel==m.getDataElements(0,0,pixel,b))+" "+Arrays.deepToString(new Object[]{pixel}));
    }
    public static void main(String[] args) {
        for(int t=0;t<=5;t++){
            BandedSampleModel m=new BandedSampleModel(t,3,2,2);
            describe(m);
            DataBuffer b=m.createDataBuffer();
            m.setPixel(2,1,new double[]{12.25,-3.75},b);
            System.out.println(Arrays.toString(m.getPixel(2,1,(double[])null,b))+" "+b.getElemDouble(1,5));
            m.setSample(1,1,0,35.5f,b);
            System.out.println(m.getSampleFloat(1,1,0,b)+" "+m.getSampleDouble(1,1,0,b));
            if(t==0)transfer(m,b,new byte[]{1,-1,2,-2});
            if(t==1||t==2)transfer(m,b,new short[]{-1,2,300,-400});
            if(t==3)transfer(m,b,new int[]{-100000,200000,300000,400000});
            if(t==4)transfer(m,b,new float[]{1.5f,2.25f,3.125f,-4.5f});
            if(t==5)transfer(m,b,new double[]{1.5,2.25,3.125,-4.5});
        }
        int[] banks={2,0,1};
        int[] offsets={3,1,2};
        BandedSampleModel m=new BandedSampleModel(3,3,2,5,banks,offsets);
        banks[0]=0; offsets[1]=0;
        m.getBankIndices()[0]=0;
        m.getBandOffsets()[1]=0;
        describe(m);
        DataBufferInt data=(DataBufferInt)m.createDataBuffer();
        m.setPixels(1,0,2,2,new int[]{1,2,3,4,5,6,7,8,9,10,11,12},data);
        m.setSamples(1,1,2,1,0,new int[]{70,100},data);
        System.out.println(Arrays.deepToString(data.getBankData()));
        System.out.println(Arrays.toString(m.getPixels(0,0,3,2,(int[])null,data)));
        System.out.println(Arrays.toString(m.getSamples(0,0,3,2,2,(int[])null,data)));
        SampleModel sub=m.createSubsetSampleModel(new int[]{2,0});
        describe(sub);
        sub.setPixel(2,1,new int[]{41,42},data);
        System.out.println(Arrays.toString(m.getPixel(2,1,(int[])null,data)));
        describe(sub.createCompatibleSampleModel(2,3));
        BandedSampleModel single=new BandedSampleModel(0,3,2,3,new int[]{0,0,0},new int[]{6,0,12});
        describe(single);
        describe(single.createCompatibleSampleModel(4,3));
        System.out.println(m.equals(m.createSubsetSampleModel(new int[]{0,1,2}))+" "
            +m.equals(new BandedSampleModel(3,3,2,5,new int[]{1,0,2},new int[]{3,1,2})));
        try{new BandedSampleModel(6,2,3,1);}catch(IllegalArgumentException e){System.out.println("type");}
        try{new BandedSampleModel(0,2,3,0);}catch(IllegalArgumentException e){System.out.println("bands");}
        try{new BandedSampleModel(0,2,3,2,new int[]{-1},new int[]{0});}catch(IllegalArgumentException e){System.out.println("bank");}
        try{m.createSubsetSampleModel(new int[4]);}catch(RasterFormatException e){System.out.println("subset");}
        try{m.getSample(1,0,3,data);}catch(ArrayIndexOutOfBoundsException e){System.out.println("index");}
        try{m.getDataElements(0,0,new byte[3],data);}catch(ClassCastException e){System.out.println("array");}
    }
}
