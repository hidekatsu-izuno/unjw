import java.util.*;
import java.util.jar.*;
import javax.swing.*;
import javax.swing.plaf.basic.BasicLookAndFeel;
import javax.swing.plaf.multi.MultiButtonUI;
import javax.swing.plaf.synth.SynthLookAndFeel;

public class OptionalSwingLaf {
    private static void auxiliaryUI() throws Exception {
        UIManager.setLookAndFeel(new javax.swing.plaf.metal.MetalLookAndFeel());
        var extra = new javax.swing.plaf.basic.BasicButtonUI();
        var auxiliary = new javax.swing.plaf.metal.MetalLookAndFeel() {
            public UIDefaults getDefaults() {
                return new UIDefaults() {
                    public javax.swing.plaf.ComponentUI getUI(JComponent target) {
                        return target instanceof JButton ? extra : null;
                    }
                };
            }
        };
        UIManager.addAuxiliaryLookAndFeel(auxiliary);
        try {
            if (!(new JButton().getUI() instanceof MultiButtonUI multi)
                    || multi.getUIs().length != 2 || multi.getUIs()[1] != extra)
                throw new AssertionError("missing auxiliary button UI");
        } finally {
            UIManager.removeAuxiliaryLookAndFeel(auxiliary);
        }
        if (new JButton().getUI() instanceof MultiButtonUI)
            throw new AssertionError("auxiliary button UI still active");
    }

    private static void synthBeanReferences() throws Exception {
        String xml = """
                <synth>
                  <color id="ink" value="#123456"/>
                  <object id="border" class="javax.swing.border.LineBorder">
                    <object idref="ink"/>
                    <int>3</int>
                  </object>
                  <defaultsProperty key="test.border" type="idref" value="border"/>
                </synth>
                """;
        SynthLookAndFeel synth = new SynthLookAndFeel();
        synth.load(new java.io.ByteArrayInputStream(xml.getBytes(java.nio.charset.StandardCharsets.UTF_8)),
                OptionalSwingLaf.class);
        if (!(synth.getDefaults().get("test.border") instanceof javax.swing.border.LineBorder border)
                || !border.getLineColor().equals(new java.awt.Color(0x123456)) || border.getThickness() != 3) {
            throw new AssertionError("Synth bean references");
        }
    }

    public static void main(String[] args) throws Exception {
        try (JarFile jar = new JarFile(args[0])) {
            for (String path : List.of("javax/swing/plaf/basic/BasicLookAndFeel.class",
                    "javax/swing/plaf/metal/MetalLookAndFeel.class",
                    "javax/swing/plaf/multi/MultiLookAndFeel.class",
                    "javax/swing/plaf/multi/MultiButtonUI.class",
                    "javax/swing/plaf/nimbus/NimbusLookAndFeel.class",
                    "javax/swing/plaf/synth/SynthLookAndFeel.class",
                    "javax/swing/plaf/metal/icons/Error.gif",
                    "javax/swing/plaf/metal/resources/metal_ja.class")) {
                if (jar.getEntry(path) == null) throw new AssertionError(path);
            }
            jar.stream().map(JarEntry::getName).forEach(path -> {
                if (path.startsWith("com/sun/") || path.startsWith("sun/")
                        || path.contains("/plaf/motif/")
                        || path.contains("/plaf/gtk/") || path.contains("/plaf/windows/")
                        || path.startsWith("com/apple/laf/") || path.endsWith(".java"))
                    throw new AssertionError(path);
            });
        }
        List<String> names = new ArrayList<>();
        for (UIManager.LookAndFeelInfo info : UIManager.getInstalledLookAndFeels()) {
            UIManager.setLookAndFeel(info.getClassName());
            if (!(UIManager.getLookAndFeel() instanceof BasicLookAndFeel)
                    || new JButton("OK").getUI() == null) throw new AssertionError(info);
            if (!"取消".equals(UIManager.getString("FileChooser.cancelButtonText", Locale.JAPANESE)))
                throw new AssertionError("Missing Japanese file chooser resources for " + info);
            names.add(info.getName());
        }
        if (!names.equals(List.of("Metal", "Nimbus"))) throw new AssertionError(names);
        if (!UIManager.getSystemLookAndFeelClassName().equals(UIManager.getCrossPlatformLookAndFeelClassName()))
            throw new AssertionError("platform default");
        if (!new SynthLookAndFeel().getID().equals("Synth")) throw new AssertionError();
        auxiliaryUI();
        synthBeanReferences();
        System.out.println("PASS Swing look and feels");
    }
}
