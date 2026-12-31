import javax.swing.*;
public class SwingCreateLook {
    public static void main(String[] args) throws Exception {
        for (String name : new String[]{"Nimbus", "Metal"}) {
            System.out.println(UIManager.createLookAndFeel(name).getClass().getName());
        }
        try { UIManager.createLookAndFeel("missing"); }
        catch (UnsupportedLookAndFeelException ok) { System.out.println("unknown"); }
    }
}
