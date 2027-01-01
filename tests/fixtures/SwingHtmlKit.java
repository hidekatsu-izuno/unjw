import java.io.*;
import javax.swing.text.*;
import javax.swing.text.html.*;
public class SwingHtmlKit extends HTMLEditorKit {
    public static void main(String[] args) throws Exception {
        SwingHtmlKit k=new SwingHtmlKit();
        System.out.println(k.getContentType()+"/"+k.isAutoFormSubmission());
        k.setAutoFormSubmission(false);
        System.out.println(k.isAutoFormSubmission()+"/"+k.getDefaultCursor().getType()+"/"+k.getLinkCursor().getType());
        HTMLDocument d = new HTMLDocument();
        System.out.println(d.getTokenThreshold()+"/"+d.getPreservesUnknownTags()+"/"+d.getAsynchronousLoadPriority()+"/"+d.getParser());
        d.setTokenThreshold(22);
        d.setPreservesUnknownTags(false);
        d.setAsynchronousLoadPriority(2);
        System.out.println(d.getTokenThreshold()+"/"+d.getPreservesUnknownTags()+"/"+d.getAsynchronousLoadPriority());
        d.setAsynchronousLoadPriority(-5);
        System.out.println(d.getAsynchronousLoadPriority());
        HTMLDocument doc=(HTMLDocument)k.createDefaultDocument();
        System.out.println(doc.getTokenThreshold()+"/"+doc.getAsynchronousLoadPriority()+"/"+(doc.getParser()==k.getParser()));
        System.out.println(doc.getStyleSheet()!=k.getStyleSheet());
        k.read(new StringReader("<html><head></head><body><p>one &amp; x</p><p>two</p></body></html>"),doc,0);
        System.out.println(doc.getText(0,doc.getLength()).replace('\n','|'));
        try {k.read(new StringReader("abc"),doc,100);}
        catch(BadLocationException e) {System.out.println(e.getMessage()+"/"+e.offsetRequested());}
    }
}
