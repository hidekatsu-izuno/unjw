import java.io.File;
import javax.swing.*;
import javax.swing.plaf.basic.BasicFileChooserUI;
import javax.swing.plaf.synth.SynthUI;

public class SwingSynthChooser {
    public static void main(String[] args) throws Exception {
        UIManager.setLookAndFeel("javax.swing.plaf.nimbus.NimbusLookAndFeel");
        JFileChooser box = new JFileChooser();
        BasicFileChooserUI ui = (BasicFileChooserUI)box.getUI();
        System.out.println((ui instanceof SynthUI) + "/" + ((SynthUI)ui).getContext(box).getComponentState());
        System.out.println(box.getActionMap().get("fileNameCompletion") != null);
        box.setApproveButtonText("Choose");
        JButton approve = ui.getDefaultButton(box);
        System.out.println(approve.getName() + "/" + approve.getText());
        ui.setFileName("sample");
        System.out.println(ui.getFileName());
        box.setSelectedFile(new File("item.txt"));
        System.out.println(ui.getFileName());
        box.setMultiSelectionEnabled(true);
        box.setSelectedFiles(new File[]{new File("a.txt"), new File("second file.txt")});
        System.out.println(ui.getFileName());
        box.updateUI();
        System.out.println(box.getActionMap().get("fileNameCompletion") != null);
    }
}
