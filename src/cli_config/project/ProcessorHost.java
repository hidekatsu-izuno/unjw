import java.io.*;
import java.net.URI;
import java.util.*;
import java.util.zip.ZipFile;
import java.util.zip.ZipEntry;
import javax.annotation.processing.*;
import javax.lang.model.SourceVersion;
import javax.lang.model.element.*;
import javax.lang.model.util.*;
import javax.tools.*;

// Built inside unjw with the project's processor path. No application classes
// or host filesystem handles are passed to this instance.
public class ProcessorHost implements ProcessingEnvironment, RoundEnvironment, Filer, Messager {
    private boolean over;
    private boolean failed;
    private boolean previousError;
    private final Set<String> typeNames = new HashSet<>();
    private SourceVersion version = SourceVersion.latestSupported();
    private final ProcessorModel model = new ProcessorModel();
    private final List<String> generated = new ArrayList<>();
    private final Set<String> created = new HashSet<>();
    private final Map<String,String> options = new HashMap<>();
    public static void main(String[] args) throws IOException {
        ProcessorHost host = new ProcessorHost();
        for (String arg : args) {
            if (arg.startsWith("RELEASE_")) {
                host.version = SourceVersion.valueOf(arg);
                continue;
            }
            int n = arg.indexOf('=');
            if (n >= 0) host.options.put(arg.substring(2,n),arg.substring(n+1));
            else host.options.put(arg.substring(2), null);
        }
        Processor[] processors = new Processor[] { /* processors */ };
        host.run(processors);
    }

    private boolean matches(Processor p, String annotation) {
        for (Object value : p.getSupportedAnnotationTypes()) {
            String pattern = value.toString();
            int slash=pattern.indexOf('/');
            if (slash>=0) {
                if (annotation.isEmpty()) continue;
                ModuleElement m=model.getModuleOf(model.getTypeElement(annotation));
                if (m==null || !m.getQualifiedName().contentEquals(pattern.substring(0,slash))) continue;
                pattern=pattern.substring(slash+1);
            }
            if (pattern.equals("*") || pattern.equals(annotation)) return true;
            if (pattern.endsWith(".*") && annotation.startsWith(pattern.substring(0,pattern.length()-1))) return true;
        }
        return false;
    }

    private void run(Processor[] processors) throws IOException {
        boolean[] active = new boolean[processors.length];
        model.readRound();
        boolean[] initialized=new boolean[processors.length];
        for (Element root : model.roots)
            if (root instanceof TypeElement) typeNames.add(root.toString());
        while (true) {
            generated.clear();
            Set<String> remaining = new LinkedHashSet<>(model.annotated.keySet());
            boolean empty = remaining.isEmpty();
            for (int i=0; i<processors.length; i++) {
                if (!active[i] && remaining.isEmpty() && !empty) continue;
                Processor p = processors[i];
                if (!initialized[i]) {
                    p.init(this);
                    initialized[i]=true;
                }
                Set<TypeElement> selected = new LinkedHashSet<>();
                for (String name : remaining) {
                    if (matches(p,name)) selected.add(model.getTypeElement(name));
                }
                if (!active[i] && selected.isEmpty() && !(empty && matches(p,""))) continue;
                active[i] = true;
                if (p.process(Collections.unmodifiableSet(selected), this)) {
                    for (TypeElement t : selected) remaining.remove(t.getQualifiedName().toString());
                    if (matches(p,"")) empty = false;
                }
            }
            if (generated.isEmpty() || failed) break;
            List<String> args = new ArrayList<>();
            args.add("-XDunjw-round");
            args.add("--release");
            args.add(version.name().substring(8));
            args.addAll(generated);
            int status = ToolProvider.getSystemJavaCompiler().run(null,null,null,args.toArray(new String[0]));
            if (status!=0) throw new IOException("cannot enter generated sources");
            model.readRound();
        }
        previousError=failed;
        over = true;
        model.clearRound();
        for (int i=0; i<processors.length; i++)
            if (active[i]) processors[i].process(Collections.emptySet(), this);
        if (failed) throw new IllegalStateException("annotation processing failed");
    }
    public Filer getFiler() { return this; }
    public Map<String,String> getOptions() { return Collections.unmodifiableMap(options); }
    public Locale getLocale() { return Locale.ROOT; }
    public SourceVersion getSourceVersion() { return version; }
    public Elements getElementUtils() { return model; }
    public Types getTypeUtils() { return model; }
    public Messager getMessager() { return this; }
    public void printMessage(Diagnostic.Kind kind, CharSequence msg) {
        printMessage(kind,msg,null);
    }
    public void printMessage(Diagnostic.Kind kind, CharSequence msg, Element e) {
        printMessage(kind,msg,e,null,null);
    }
    public void printMessage(Diagnostic.Kind kind, CharSequence msg, Element e, AnnotationMirror a) {
        printMessage(kind,msg,e,a,null);
    }
    public void printMessage(Diagnostic.Kind kind, CharSequence msg, Element e, AnnotationMirror a, AnnotationValue v) {
        if (kind==Diagnostic.Kind.ERROR) failed=true;
        String location=null;
        if (v instanceof ProcessorModel.Value) location=((ProcessorModel.Value)v).location;
        if (location==null && a instanceof ProcessorModel.Use) location=((ProcessorModel.Use)a).location;
        while (e instanceof ProcessorModel.Node && location==null) {
            location=((ProcessorModel.Node)e).location;
            e=e.getEnclosingElement();
        }
        String prefix=location==null ? "" : location+": ";
        System.err.println(prefix+kind+": "+msg);
    }
    public boolean processingOver() { return over; }
    public boolean errorRaised() { return previousError; }
    public Set<? extends Element> getRootElements() { return Collections.unmodifiableSet(model.roots); }
    private Set<? extends Element> annotated(String name) {
        Set<Element> found = model.annotated.get(name);
        if (found==null) return Collections.emptySet();
        return Collections.unmodifiableSet(found);
    }
    public Set<? extends Element> getElementsAnnotatedWith(TypeElement t) {
        if (t.getKind()!=ElementKind.ANNOTATION_TYPE) throw new IllegalArgumentException();
        return annotated(t.getQualifiedName().toString());
    }
    public Set<? extends Element> getElementsAnnotatedWith(Class<? extends java.lang.annotation.Annotation> t) {
        if (!t.isAnnotation()) throw new IllegalArgumentException();
        return annotated(t.getCanonicalName());
    }

    private static class ResultStream extends OutputStream {
        final OutputStream stream;
        final Output output;
        boolean closed;
        ResultStream(Output o, OutputStream s) { stream=s; output=o; }
        public void write(int b) throws IOException { stream.write(b); }
        public void write(byte[] b,int off,int len) throws IOException { stream.write(b,off,len); }
        public void flush() throws IOException { stream.flush(); }
        public void close() throws IOException {
            if (closed) return;
            stream.close();
            closed=true;
            if (output.pending!=null) output.pending.add(output.path);
        }
    }
    private static class Output extends SimpleJavaFileObject {
        final String path;
        final List<String> pending;
        final boolean writable;
        boolean opened;
        byte[] data;
        Output(String path, JavaFileObject.Kind kind, boolean writable,List<String> pending) {
            super(URI.create("file:" + path.replace("%","%25").replace(" ","%20")), kind);
            this.path = path;
            this.pending=pending;
            this.writable=writable;
        }
        public OutputStream openOutputStream() throws IOException {
            if (!writable) throw new IllegalStateException();
            if (opened) throw new IOException(path);
            File file = new File(path);
            file.getParentFile().mkdirs();
            opened=true;
            return new ResultStream(this,new FileOutputStream(file));
        }
        public Writer openWriter() throws IOException {
            return new OutputStreamWriter(openOutputStream(), java.nio.charset.StandardCharsets.UTF_8);
        }
        public InputStream openInputStream() throws IOException {
            if (writable) throw new IllegalStateException();
            if (data!=null) return new ByteArrayInputStream(data);
            return new FileInputStream(path);
        }
        public Reader openReader(boolean ignore) throws IOException {
            return new InputStreamReader(openInputStream(),java.nio.charset.StandardCharsets.UTF_8);
        }
        public CharSequence getCharContent(boolean ignore) throws IOException {
            if (writable) throw new IllegalStateException();
            if (data!=null) return new String(data,java.nio.charset.StandardCharsets.UTF_8);
            return java.nio.file.Files.readString(new File(path).toPath());
        }
    }
    private JavaFileObject createType(String name,JavaFileObject.Kind kind) throws IOException {
        boolean source=kind==JavaFileObject.Kind.SOURCE;
        boolean packageInfo=name.equals("package-info") || (name.endsWith(".package-info")
            && SourceVersion.isName(name.substring(0,name.length()-13)));
        if (!SourceVersion.isName(name) && !packageInfo)
            throw new FilerException(name);
        String path=(source ? "/generated/" : "/classes/")+name.replace('.', '/')+(source ? ".java" : ".class");
        if (typeNames.contains(name) || !created.add(path)) throw new FilerException(name);
        typeNames.add(name);
        return new Output(path,kind,true,generated);
    }
    public JavaFileObject createSourceFile(CharSequence name, Element... origin) throws IOException {
        return createType(name.toString(),JavaFileObject.Kind.SOURCE);
    }
    public JavaFileObject createClassFile(CharSequence name, Element... origin) throws IOException {
        return createType(name.toString(),JavaFileObject.Kind.CLASS);
    }
    private String resource(JavaFileManager.Location loc,CharSequence pkg,CharSequence name) throws IOException {
        if (pkg.length()>0 && !SourceVersion.isName(pkg)) throw new FilerException(pkg.toString());
        String relative=name.toString();
        if (relative.indexOf('\\')>=0) throw new IllegalArgumentException(relative);
        for (String part : relative.split("/",-1))
            if (part.isEmpty() || part.equals(".") || part.equals("..")) throw new IllegalArgumentException(relative);
        String base;
        if (loc==StandardLocation.SOURCE_OUTPUT) base="/generated/";
        else if (loc==StandardLocation.CLASS_OUTPUT) base="/classes/";
        else if (loc==StandardLocation.CLASS_PATH) base="/classpath/";
        else throw new FileNotFoundException(loc.getName()+"/"+relative);
        if (pkg.length()==0 && (relative.startsWith(".unjw-input-") || relative.equals(".unjw-round")))
            throw new FilerException(relative);
        String folder = pkg.length() == 0 ? "" : pkg.toString().replace('.', '/') + "/";
        return base + folder + relative;
    }
    public FileObject createResource(JavaFileManager.Location loc, CharSequence pkg, CharSequence name, Element... origin) throws IOException {
        if (!loc.isOutputLocation()) throw new IllegalArgumentException();
        String path=resource(loc,pkg,name);
        if (!created.add(path)) throw new FilerException(path);
        return new Output(path,JavaFileObject.Kind.OTHER,true,null);
    }
    public FileObject getResource(JavaFileManager.Location loc, CharSequence pkg, CharSequence name) throws IOException {
        String path=resource(loc,pkg,name);
        if (loc==StandardLocation.CLASS_PATH) {
            for (int i=0;;i++) {
                File jar=new File("/generated/.unjw-input-"+i+".jar");
                if (!jar.isFile()) throw new FileNotFoundException(path);
                try (ZipFile zip=new ZipFile(jar)) {
                    ZipEntry entry=zip.getEntry(path.substring("/classpath/".length()));
                    if (entry==null || entry.isDirectory()) continue;
                    Output resource=new Output(path,JavaFileObject.Kind.OTHER,false,null);
                    try (InputStream in=zip.getInputStream(entry)) { resource.data=in.readAllBytes(); }
                    return resource;
                }
            }
        }
        if (created.contains(path)) throw new FilerException(path);
        if (!new File(path).isFile()) throw new FileNotFoundException(path);
        return new Output(path,JavaFileObject.Kind.OTHER,false,null);
    }
}
