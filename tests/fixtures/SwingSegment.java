import javax.swing.text.Segment;
public class SwingSegment {
    public static void main(String[] args) {
        Segment s = new Segment("012345".toCharArray(), 1, 4);
        System.out.println(s.getBeginIndex() + " " + s.getEndIndex() + " " + s.length());
        System.out.println(s.first() + " " + s.next() + " " + s.last() + " " + (int)s.next());
        System.out.println(s.previous() + " " + s.setIndex(2) + " " + s.getIndex() + " " + s.current());
        System.out.println(s.charAt(0) + " " + s.subSequence(1, 3));
        s.setPartialReturn(true);
        Segment copy = (Segment)s.clone();
        copy.array[2] = 'z';
        System.out.println(copy.isPartialReturn() + " " + copy.getIndex() + " " + s);
        try { s.setIndex(6); } catch (IllegalArgumentException e) { System.out.println("index"); }
        try { s.charAt(4); } catch (StringIndexOutOfBoundsException e) { System.out.println("end"); }
        Segment empty = new Segment();
        System.out.println((int)empty.first() + " " + (int)empty.last() + " " + empty);
    }
}
