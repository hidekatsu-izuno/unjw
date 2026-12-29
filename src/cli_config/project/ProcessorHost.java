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
    private boolean preview;
    private boolean releaseView;
    private boolean failed;
    private boolean warned;
    private boolean quiet;
    private boolean warningsAsErrors;
    private boolean previousError;
    private final Set<String> typeNames = new HashSet<>();
    private SourceVersion version = SourceVersion.latestSupported();
    private final ProcessorModel model = new ProcessorModel();
    private final List<String> generated = new ArrayList<>();
    private final List<String> sources = new ArrayList<>();
    // javac reserves paths per module, but tracks open types by qualified
    // name alone. Closing either module's file clears the shared warning.
    private final Set<String> unclosed = new LinkedHashSet<>();
    private final Set<String> created = new HashSet<>();
    private final Map<String,String> options = new LinkedHashMap<>();
    public static void main(String[] args) throws IOException {
        ProcessorHost host = new ProcessorHost();
        for (String arg : args) {
            if (arg.equals("-nowarn")) { host.quiet=true; continue; }
            if (arg.equals("-Werror")) { host.warningsAsErrors=true; continue; }
            if (arg.equals("--release")) { host.releaseView=true; continue; }
            if (arg.equals("--enable-preview")) { host.preview=true; continue; }
            if (arg.startsWith("RELEASE_")) {
                host.version = SourceVersion.valueOf(arg);
                continue;
            }
            int n = arg.indexOf('=');
            String key=n<0 ? arg.substring(2) : arg.substring(2,n);
            if (!SourceVersion.isName(key)) {
                System.err.println("error: key in annotation processor option '"+arg+"' is not a dot-separated sequence of identifiers");
                throw new IllegalArgumentException(arg);
            }
            host.options.put(key,n<0 || n+1==arg.length() ? null : arg.substring(n+1));
        }
        host.run(new Processor[/* count */]);
    }

    // Discovery is lazy. A processor after a successful claim might
    // never be needed, or it might first be needed in a generated round.
    private static Processor instantiate(int index) {
        /* processors */
        throw new IllegalArgumentException();
    }

    private boolean matches(Set<String> patterns, TypeElement type) {
        String annotation=type==null ? "" : type.getQualifiedName().toString();
        for (Object value : patterns) {
            String pattern = value.toString();
            int slash=pattern.indexOf('/');
            if (slash>=0) {
                if (annotation.isEmpty()) continue;
                ModuleElement m=model.getModuleOf(type);
                if (m==null || !m.getQualifiedName().contentEquals(pattern.substring(0,slash))) continue;
                pattern=pattern.substring(slash+1);
            }
            if (pattern.equals("*") || pattern.equals(annotation)) return true;
            if (pattern.endsWith(".*") && annotation.startsWith(pattern.substring(0,pattern.length()-1))) return true;
        }
        return false;
    }

    // javac selects processors from a name-indexed table. Its iteration
    // order differs from the element scan used for RoundEnvironment queries.
    private Set<TypeElement> roundAnnotations() {
        Map<String,TypeElement> byName=new HashMap<>(model.annotated.size());
        for (TypeElement annotation : model.annotated.keySet()) {
            String key=annotation.getQualifiedName().toString();
            if (version.ordinal()>=9) {
                ModuleElement module=model.getModuleOf(annotation);
                if (module!=null) key=module.getQualifiedName()+"/"+key;
            }
            byName.put(key,annotation);
        }
        return new LinkedHashSet<>(byName.values());
    }

    private void reserveInput(Element e) {
        if (e instanceof PackageElement) {
            typeNames.add(((PackageElement)e).getQualifiedName()+".package-info");
        } else if (e instanceof TypeElement) {
            typeNames.add(((TypeElement)e).getQualifiedName().toString());
            // Walk only declarations in this source, without loading binaries.
            for (Element child : ((ProcessorModel.Node)e).members)
                if (child instanceof TypeElement) reserveInput(child);
        }
    }

    private void run(Processor[] processors) throws IOException {
        boolean[] active = new boolean[processors.length];
        model.moduleAware=version.ordinal()>=9;
        model.inputs.readIndex();
        model.readRound();
        Set<String> unused=new LinkedHashSet<>(options.keySet());
        List<Set<String>> patterns=new ArrayList<>();
        for (int i=0;i<processors.length;i++) patterns.add(null);
        // javac reserves initial input names across modules, but tracks
        // newly created files separately for each target module.
        for (Element root : model.roots) reserveInput(root);
        while (true) {
            generated.clear();
            Set<TypeElement> remaining = roundAnnotations();
            boolean empty = remaining.isEmpty();
            for (int i=0; i<processors.length; i++) {
                if (!active[i] && remaining.isEmpty() && !empty) continue;
                Processor p = processors[i];
                if (p==null) {
                    p=instantiate(i);
                    processors[i]=p;
                    p.init(this);
                    SourceVersion supported=p.getSupportedSourceVersion();
                    if (supported.ordinal()<version.ordinal())
                        printMessage(Diagnostic.Kind.WARNING,"Supported source version '"+supported
                            +"' from annotation processor '"+p.getClass().getName()
                            +"' less than -source '"+version.name().substring(8)+"'");
                    patterns.set(i,new LinkedHashSet<>(p.getSupportedAnnotationTypes()));
                    for (Object value : p.getSupportedOptions()) {
                        String option=value.toString();
                        for (String part : option.split("[.]",-1)) {
                            if (!SourceVersion.isIdentifier(part)) {
                                printMessage(Diagnostic.Kind.ERROR,"Bad option name '"+option
                                    +"' provided by processor '"+p.getClass().getName()+"'");
                                break;
                            }
                        }
                        unused.remove(option);
                    }
                }
                Set<TypeElement> selected = new LinkedHashSet<>();
                for (TypeElement name : remaining) {
                    if (matches(patterns.get(i),name)) selected.add(name);
                }
                if (!active[i] && selected.isEmpty() && !(empty && matches(patterns.get(i),null))) continue;
                active[i] = true;
                if (p.process(Collections.unmodifiableSet(selected), this)) {
                    for (TypeElement t : selected) remaining.remove(t);
                    if (matches(patterns.get(i),null)) empty = false;
                }
            }
            if (generated.isEmpty() || failed || (warned && warningsAsErrors)) break;
            List<String> args = new ArrayList<>();
            args.add("-XDunjw-round");
            args.add("--release");
            args.add(version.name().substring(8));
            if (model.multiModule) args.add("-XDunjw-multi");
            args.addAll(generated);
            int status = ToolProvider.getSystemJavaCompiler().run(null,null,null,args.toArray(new String[0]));
            if (status!=0) throw new IOException("cannot enter generated sources");
            model.readRound();
        }
        previousError=failed || (warned && warningsAsErrors);
        over = true;
        model.clearRound();
        for (int i=0; i<processors.length; i++)
            if (active[i]) processors[i].process(Collections.emptySet(), this);
        for (ProcessorModel.Deferred d : model.deferred) {
            failed=true;
            String name=d.use.type.name;
            String where="";
            if (name.contains(".")) where="package "+ProcessorModel.prefix(name);
            else if (d.node.owner instanceof ProcessorModel.Decl)
                where="class "+d.node.owner.getSimpleName();
            String detail=where.isEmpty() ? "  symbol: class "+name
                : "  symbol:   class "+d.use.type.getSimpleName()+"\n  location: "+where;
            System.err.println(d.use.symbolLocation+": ERROR: cannot find symbol\n"+detail);
        }
        if (!unclosed.isEmpty())
            printMessage(Diagnostic.Kind.WARNING,"Unclosed files for the types '"+String.join(",",unclosed)
                +"'; these types will not undergo annotation processing");
        if (!unused.isEmpty())
            printMessage(Diagnostic.Kind.WARNING,"The following options were not recognized by any processor: '"+unused+"'");
        if (!failed && warned && warningsAsErrors)
            printMessage(Diagnostic.Kind.ERROR,"warnings found and -Werror specified");
        if (failed) throw new IllegalStateException("annotation processing failed");
        // Only a closed createSourceFile output is a compilation unit. A
        // SOURCE_OUTPUT resource may have the same extension.
        java.nio.file.Files.writeString(new File("/generated/.unjw-sources").toPath(),String.join("\n",sources));
    }
    public Filer getFiler() { return this; }
    public Map<String,String> getOptions() { return Collections.unmodifiableMap(options); }
    public Locale getLocale() { return Locale.ROOT; }
    public boolean isPreviewEnabled() { return preview; }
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
        if (quiet && (kind==Diagnostic.Kind.WARNING || kind==Diagnostic.Kind.NOTE)) return;
        if (kind==Diagnostic.Kind.WARNING || kind==Diagnostic.Kind.MANDATORY_WARNING) warned=true;
        if (kind==Diagnostic.Kind.ERROR) failed=true;
        String location=null;
        // Only descend through an annotation written on this declaration.
        // A default, unrelated value or synthetic container has no more
        // precise syntax node than the enclosing annotation or element.
        if (e!=null && a instanceof ProcessorModel.Use) {
            ProcessorModel.Use use=(ProcessorModel.Use)a;
            if (e.getAnnotationMirrors().contains(use.root)) {
                location=use.location;
                if (v instanceof ProcessorModel.Value) {
                    ProcessorModel.Value value=(ProcessorModel.Value)v;
                    if (value.location!=null && value.owner.root==use.root && value.path.startsWith(use.prefix))
                        location=value.location;
                }
            }
        }
        while (e instanceof ProcessorModel.Node && location==null) {
            location=((ProcessorModel.Node)e).location;
            // Implicit record and enum methods have no declaration tree.
            // Default constructors, in contrast, point to the class.
            if (e.getKind()==ElementKind.METHOD) break;
            e=e.getEnclosingElement();
        }
        String prefix=location==null ? "" : location+": ";
        System.err.println(prefix+kind+": "+msg);
    }
    public boolean processingOver() { return over; }
    public boolean errorRaised() { return previousError; }
    public Set<? extends Element> getRootElements() { return Collections.unmodifiableSet(model.roots); }
    private Set<? extends Element> annotated(TypeElement name) {
        Set<Element> found = model.annotated.get(name);
        if (found==null) return Collections.emptySet();
        return Collections.unmodifiableSet(found);
    }
    public Set<? extends Element> getElementsAnnotatedWith(TypeElement t) {
        if (t.getKind()!=ElementKind.ANNOTATION_TYPE) throw new IllegalArgumentException();
        return annotated(t);
    }
    public Set<? extends Element> getElementsAnnotatedWith(Class<? extends java.lang.annotation.Annotation> t) {
        if (!t.isAnnotation()) throw new IllegalArgumentException();
        return annotated(model.getTypeElement(t.getCanonicalName()));
    }

    // javac reports matches in element traversal order regardless of the
    // order of the requested annotations.
    private Set<? extends Element> ordered(Set<Element> matches) {
        Set<Element> result=new LinkedHashSet<>();
        for (Element e : model.annotatedElements) if (matches.contains(e)) result.add(e);
        return Collections.unmodifiableSet(result);
    }
    public Set<? extends Element> getElementsAnnotatedWithAny(TypeElement... types) {
        Set<Element> matches=new HashSet<>();
        for (TypeElement type : types) matches.addAll(getElementsAnnotatedWith(type));
        return ordered(matches);
    }
    public Set<? extends Element> getElementsAnnotatedWithAny(Set<Class<? extends java.lang.annotation.Annotation>> types) {
        Set<Element> matches=new HashSet<>();
        for (Class<? extends java.lang.annotation.Annotation> type : types)
            matches.addAll(getElementsAnnotatedWith(type));
        return ordered(matches);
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
            if (output.host!=null) {
                if (output.getKind()==JavaFileObject.Kind.SOURCE)
                    output.host.sources.add(output.path.substring("/generated/".length()));
                output.host.unclosed.remove(output.typeName);
                output.host.generated.add(output.path);
            }
        }
    }
    static class Output extends SimpleJavaFileObject {
        final String path;
        final ProcessorHost host;
        final String typeName;
        final boolean writable;
        boolean opened;
        byte[] data;
        String archive;
        public String getName() {
            return archive==null ? path : archive+"("+path.substring("/classpath".length())+")";
        }
        Output(String path, JavaFileObject.Kind kind, boolean writable) {
            this(path,kind,writable,null,null);
        }
        Output(String path, JavaFileObject.Kind kind, boolean writable,ProcessorHost host,String typeName) {
            super(URI.create("file:" + path.replace("%","%25").replace(" ","%20")), kind);
            this.path = path;
            this.host=host;
            this.typeName=typeName;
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
    private String outputPrefix(String requested,String pkg) throws FilerException {
        if (requested!=null) {
            ModuleElement target=model.moduleAware ? model.modules.get(requested) : null;
            if (target==null) throw new FilerException("Module: "+requested+" does not exist.");
            if (!model.sourceModules.contains(target)) throw new FilerException("Cannot write to the given module.");
            return model.multiModule ? requested+"/" : "";
        }
        if (!model.multiModule) return "";
        if (model.sourceModules.size()==1) return model.sourceModules.iterator().next().getQualifiedName()+"/";
        PackageElement found=model.getPackageElement(pkg);
        if (found==null || !model.sourceModules.contains(model.getModuleOf(found)))
            throw new FilerException("Cannot determine target module.");
        return model.getModuleOf(found).getQualifiedName()+"/";
    }
    private JavaFileObject createType(String name,JavaFileObject.Kind kind) throws IOException {
        int slash=name.indexOf('/');
        String requested=slash<0 ? null : name.substring(0,slash);
        name=name.substring(slash+1);
        String prefix=outputPrefix(requested,ProcessorModel.prefix(name));
        boolean source=kind==JavaFileObject.Kind.SOURCE;
        boolean packageInfo=(source && name.equals("package-info")) || (name.endsWith(".package-info")
            && SourceVersion.isName(name.substring(0,name.length()-13)));
        if (!SourceVersion.isName(name) && !packageInfo)
            throw new FilerException("Illegal name "+name);
        if (!model.sourceModules.isEmpty() && name.indexOf('.')<0)
            throw new FilerException("Attempt to create a type in unnamed package of a named module: "+name);
        String path=(source ? "/generated/" : "/classes/")+prefix+name.replace('.', '/')+(source ? ".java" : ".class");
        if (typeNames.contains(name) || typeNames.contains(prefix+name) || !created.add(path))
            throw new FilerException("Attempt to recreate a file for type "+name);
        typeNames.add(prefix+name);
        unclosed.add(name);
        if (over) {
            List<String> diagnostics=model.unresolvedSignatures.get(prefix+name);
            if (diagnostics!=null) {
                failed=true;
                for (String diagnostic : diagnostics) System.err.println(diagnostic);
            }
            printMessage(Diagnostic.Kind.WARNING,"File for type '"+name
                +"' created in the last round will not be subject to annotation processing.");
        }
        return new Output(path,kind,true,this,name);
    }
    public JavaFileObject createSourceFile(CharSequence name, Element... origin) throws IOException {
        return createType(name.toString(),JavaFileObject.Kind.SOURCE);
    }
    public JavaFileObject createClassFile(CharSequence name, Element... origin) throws IOException {
        return createType(name.toString(),JavaFileObject.Kind.CLASS);
    }
    private static boolean moduleInput(JavaFileManager.Location loc) {
        return loc==StandardLocation.MODULE_PATH || loc==StandardLocation.MODULE_SOURCE_PATH
            || loc==StandardLocation.PATCH_MODULE_PATH || loc==StandardLocation.SYSTEM_MODULES;
    }
    private String resource(JavaFileManager.Location loc,CharSequence pkg,CharSequence name) throws IOException {
        int slash=pkg.toString().indexOf('/');
        String requested=slash<0 ? null : pkg.toString().substring(0,slash);
        pkg=pkg.toString().substring(slash+1);
        if (requested!=null && !moduleInput(loc) && !(loc.isOutputLocation() && model.multiModule))
            throw new FilerException("Module specified but the location is neither a module-oriented location, nor a multi-module output location.");
        if (pkg.length()>0 && !SourceVersion.isName(pkg)) throw new FilerException("Illegal name "+pkg);
        String relative=name.toString();
        if (relative.indexOf('\\')>=0) throw new IllegalArgumentException(relative);
        for (String part : relative.split("/",-1))
            if (part.isEmpty() || part.equals(".") || part.equals("..")) throw new IllegalArgumentException(relative);
        String base;
        if (loc==StandardLocation.SOURCE_OUTPUT) base="/generated/";
        else if (loc==StandardLocation.CLASS_OUTPUT) base="/classes/";
        else if (loc==StandardLocation.CLASS_PATH || loc==StandardLocation.SOURCE_PATH) base="/classpath/";
        else if (moduleInput(loc)) {
            if (requested==null || !SourceVersion.isName(requested)) throw new FilerException(pkg.toString());
            base="/classpath/";
        }
        else throw new FileNotFoundException(loc.getName()+"/"+relative);
        if (pkg.length()==0 && (relative.startsWith(".unjw-input") || relative.equals(".unjw-round") || relative.equals(".unjw-sources")))
            throw new FilerException(relative);
        if (loc.isOutputLocation()) base+=outputPrefix(requested,pkg.toString());
        String folder = pkg.length() == 0 ? "" : pkg.toString().replace('.', '/') + "/";
        return base + folder + relative;
    }
    public FileObject createResource(JavaFileManager.Location loc, CharSequence pkg, CharSequence name, Element... origin) throws IOException {
        if (!loc.isOutputLocation()) throw new IllegalArgumentException();
        String path=resource(loc,pkg,name);
        if (!created.add(path)) throw new FilerException(path);
        return new Output(path,JavaFileObject.Kind.OTHER,true);
    }
    public FileObject getResource(JavaFileManager.Location loc, CharSequence pkg, CharSequence name) throws IOException {
        String path=resource(loc,pkg,name);
        if (loc==StandardLocation.SOURCE_PATH) {
            JavaFileObject source=model.inputs.find("source/",path,JavaFileObject.Kind.OTHER);
            if (source==null) throw new FileNotFoundException(path);
            return source;
        }
        if (loc==StandardLocation.CLASS_PATH) return model.inputs.lookup("",path,JavaFileObject.Kind.OTHER);
        if (moduleInput(loc)) {
            String module=pkg.toString().substring(0,pkg.toString().indexOf('/'));
            if (loc==StandardLocation.MODULE_SOURCE_PATH)
                return model.inputs.lookup("source/"+module,path,JavaFileObject.Kind.OTHER);
            if (loc==StandardLocation.PATCH_MODULE_PATH)
                return model.inputs.lookup("patch/"+module,path,JavaFileObject.Kind.OTHER);
            if (loc==StandardLocation.MODULE_PATH)
                return model.inputs.lookup(module,path,JavaFileObject.Kind.OTHER);
            ProcessorModel.Mod mod=model.modules.get(module);
            if (mod==null || model.inputs.modules.contains(module) || model.sourceModules.contains(mod))
                throw new FilerException(module);
            String entry=path.substring("/classpath/".length());
            if (!entry.endsWith(".class")) throw new FileNotFoundException(entry);
            JavaFileObject file=model.platformFile(mod,entry.substring(0,entry.length()-6).replace('/','.'));
            if (file==null) throw new FileNotFoundException(entry);
            // --release exposes platform signatures, without the corresponding
            // runtime resources in the system-module file manager.
            if (releaseView) throw new java.nio.file.NoSuchFileException(entry);
            return file;
        }
        if (created.contains(path)) throw new FilerException(path);
        if (!new File(path).isFile()) throw new FileNotFoundException(path);
        return new Output(path,JavaFileObject.Kind.OTHER,false);
    }
    static final class Inputs {
        final List<String> modules=new ArrayList<>();
        final List<Map<String,String>> versions=new ArrayList<>();
        void readIndex() throws IOException {
            for (String line : java.nio.file.Files.readAllLines(new File("/generated/.unjw-inputs").toPath())) {
                String[] f=line.split("\t",-1);
                if (f[0].equals("I")) {
                    modules.add(ProcessorModel.decode(f[1]));
                    versions.add(new HashMap<>());
                } else {
                    versions.get(versions.size()-1).put(ProcessorModel.decode(f[1]),ProcessorModel.decode(f[2]));
                }
            }
        }
        JavaFileObject lookup(String module,String path,JavaFileObject.Kind kind) throws IOException {
            if (!module.isEmpty() && !modules.contains(module)) throw new FilerException(module);
            JavaFileObject input=find(module,path,kind);
            if (input==null) throw new FileNotFoundException(path);
            return input;
        }
        JavaFileObject find(String module,String path,JavaFileObject.Kind kind) throws IOException {
            String entryName=path.substring("/classpath/".length());
            for (int i=0;i<modules.size();i++) {
                if (!module.equals(modules.get(i))) continue;
                File jar=new File("/generated/.unjw-input-"+i+".jar");
                String selected=versions.get(i).get(entryName);
                try (ZipFile zip=new ZipFile(jar)) {
                    ZipEntry entry=zip.getEntry(selected==null ? entryName : selected);
                    if (entry==null || entry.isDirectory()) continue;
                    Output resource=new Output(path,kind,false);
                    resource.archive=jar.getPath();
                    try (InputStream in=zip.getInputStream(entry)) { resource.data=in.readAllBytes(); }
                    return resource;
                }
            }
            return null;
        }
    }
}
