# unjw

**A high-performance, low-memory Java runtime built on a hybrid Rust and WebAssembly architecture - no JVM required.**

unjw is neither a traditional JVM nor a pure-WebAssembly runtime. Instead, it combines ahead-of-time WebAssembly compilation with a native Rust standard runtime:

- **Application bytecode** (from JARs and WARs) compiles to WasmGC and ahead-of-time (AOT) native machine code via embedded Wasmtime.
- **Java SE and Jakarta EE standard libraries & runtime services** (HTTP/1.1 & HTTP/2 Servlet server, TLS/OpenSSL, cryptography, XML/JSON, regex, compression, Java2D/fonts, I/O) run natively in **Rust**.

By offloading standard APIs and I/O to Rust while compiling application code ahead of time, unjw eliminates JVM warm-up, interpreter/JIT memory overhead, and runtime JDK dependencies — while maintaining high compatibility with **OpenJDK** and **Java EE / Jakarta EE**.

Keep your existing Maven or Gradle builds and run their JAR/WAR outputs directly, precompile them with an AOT cache, link them into a **single standalone native executable**, or manage entire Java projects with the built-in `unjw` CLI.

## Features

- **Hybrid WasmGC + Rust execution**: Fast startup and low memory footprint without a JVM or JDK on the deployment host. Run JARs/WARs directly, reuse a disk-backed AOT cache, or build a self-contained single binary (`unjw native`) with unused runtime code stripped.
- **High OpenJDK (Java SE 8, 11, 17, 21, 25) compatibility**:
  - Covers **158 / 158** Java SE 25 packages (**3,125** types, **27,605** methods & constructors, **5,438** fields) in the Java SE inventory, plus `jdk.unsupported` (`sun.misc.Unsafe`, `sun.reflect.ReflectionFactory`, `com.sun.nio.file`).
  - Supports multi-release JARs, JPMS modules (`--module-path`, `--add-opens`, etc.), Spring Boot executable JAR/WAR layouts, and Maven Shade / Gradle Shadow uber-JARs.
- **Built-in Java EE & Jakarta EE runtime**:
  - Matches public API declarations in **63 / 63** tracked Jakarta packages (**905** types, **4,797** methods & constructors) across Servlet 6.1, JSP 4.0, JSTL 3.0, EL 6.0, CDI 4.1 (Lite), Jakarta REST (JAX-RS) 4.0, JSON-P 2.1, JAXB 4.0, Validation 3.1, Annotations 3.0, Dependency Injection 2.0, Transactions 2.0, WebSocket 2.2, and Authentication 3.1.
  - See [Jakarta implementation boundaries](docs/COMPATIBILITY.md#jakarta-implementation-boundaries) for services that require an external provider or additional container support.
  - **Automatic `javax.*` → `jakarta.*` namespace mapping** is enabled by default, allowing both legacy Java EE and modern Jakarta EE applications to run seamlessly.
  - Built-in HTTP/1.1 & HTTP/2 Servlet server with TLS, authentication realms, and optional WASI HTTP component packaging.
- **All-in-one Java project & dependency toolchain**:
  - Manage dependencies directly from Maven Central with `unjw init`, `install`, `add`, `remove`, `tree`, `outdated`, `update`, `jar`, `build`, and `test` — supporting BOMs (`dependencyManagement`), a single lockfile (`unjw.lock`), annotation processors, and reproducible `--offline --locked` builds.
- **Explicit host access controls**:
  - Restrict environment variables (`--allow-env`), host directories (`--allow-dir`), incoming peers (`--allow-incoming`), network destinations (`--allow-outgoing`), and external processes (`--allow-process`) per run.
- **Flexible deployment & interop**:
  - Split third-party JARs into separate Wasm modules (`--split-jar`), export and call static Java methods (`--entry` / `--invoke`), serve interactive AWT/Applet UIs in a browser (`--web`), or execute Wasm modules from Java via `javax.script`.

See [API coverage and compatibility notes](docs/COMPATIBILITY.md#api-support) for the full package matrix and runtime notes.

> **Wasm format compatibility**: Until 1.0, compile and run Wasm artifacts with the same `unjw` build, and regenerate `.wasm` files from the original JAR/WAR after upgrading.

## Installation

Build from source with the latest stable Rust toolchain, Cargo, a C linker, and OpenSSL development files (`pkg-config` on Linux). macOS builds also require Xcode Command Line Tools with `xcrun`, `swiftc` and the macOS SDK for the CryptoKit AES-GCM bridge.

```sh
git clone https://github.com/hidekatsu-izuno/unjw.git
cd unjw
cargo build --release --locked
export PATH="$PWD/target/release:$PATH"
```

To install `unjw` into Cargo's binary directory instead:

```sh
cargo install --path . --locked
```

## Quick start

### Run an existing JAR or WAR

```sh
# Run an executable CLI JAR directly (arguments after -- go to Java)
unjw run app.jar -- arg1 arg2

# Serve a Servlet / REST / JSP WAR
unjw run --listen 127.0.0.1:8080 app.war
```

### Compile once for fast startup or a single native executable

```sh
# Compile JAR to Wasm + prime the AOT cache
unjw wasm --java-version 17 --with-aot-cache app.jar -o app.wasm
unjw run app.wasm -- arg1 arg2

# Or package into a standalone native executable (no unjw or JVM needed at runtime)
unjw native app.wasm -o app
./app arg1 arg2
```

### Start a new Java project with `unjw`

Source builds use unjw’s built-in Java compiler, JAR writer and documentation generator. No external JDK is required. The compiler supports a subset of javac options. Documentation includes a type index and a page for each documented type.

```sh
mkdir hello && cd hello
unjw init --package-name com.example.hello
# Add com.example.hello.Main under src/main/java/com/example/hello/Main.java
unjw add org.slf4j:slf4j-api:2.0.17
unjw build
unjw run build/hello.wasm
```

## CLI overview

<a id="unjw-arguments"></a>

| Command | Purpose |
| --- | --- |
| `unjw init [--config FILE] [--package-name NAME] [--type jar\|war]` | Scaffold `unjw.config.json` and standard `src/` layout |
| `unjw --version` or `unjw -V` | Print the unjw version |
| `unjw clean [--dry-run]` | Remove tracked project build outputs and compiler caches |
| `unjw publish --repository DIR\|HTTPS_URL [--dry-run]` | Publish Maven releases or SNAPSHOTs |
| `unjw publish --central [--dry-run] [--bundle FILE]` | Stage a signed Central Portal release or upload a SNAPSHOT |
| `unjw install [--offline] [--locked]` | Resolve and fetch all configured dependencies |
| `unjw add [--offline] [--dev\|--build\|--peer] groupId:artifactId[:version]` | Add or update a direct dependency |
| `unjw remove [--offline] [--dev\|--build\|--peer] groupId:artifactId` | Remove a direct dependency and update the lockfile |
| `unjw tree [--config FILE] [--offline] [--locked]` | Inspect the resolved Maven dependency tree |
| `unjw outdated [--latest] [--offline] [--dev\|--build\|--peer] [coord]` | Check for newer dependency versions |
| `unjw update [--latest] [--offline] [--dev\|--build\|--peer] [coord]` | Upgrade dependencies in `unjw.config.json` and refresh the lockfile |
| `unjw jar [--with-javadoc] [--with-sources]` | Compile Java sources and package the project JAR (optionally with sources and Javadoc JARs) |
| `unjw wasm [options] [app.jar\|app.war] [-o FILE]` | Compile a JAR or WAR to a WasmGC module (or WASI HTTP component) |
| `unjw wasm --with-aot-cache [--aot-cache-dir PATH] [app.jar\|app.war]` | Generate Wasm and populate the Linux AOT cache for the main module and split modules |
| `unjw build [--target jar\|wasm\|native]...` | Run project build stages up to the selected target(s) |
| `unjw run [options] <app.jar\|app.war\|app.wasm> [-- args...]` | Run a CLI app, Servlet/REST server, or Web AWT session |
| `unjw native [options] [app.wasm] [-o FILE]` | Link a Wasm module and stripped Rust runtime into a single native executable |
| `unjw test [--offline] [--locked] [--launcher CLASS] [run options] [-- args...]` | Compile `src/main/java` and `src/test/java` into two JARs and run the test launcher |

Use `-h` / `--help` for full syntax. A bare subcommand or a leading `--` immediately after it loads its [default arguments](#default-arguments). Any other first argument skips those defaults. Use `--config FILE` before the command to choose a file.

## Usage

### Run JARs and WARs

unjw automatically recognizes standard executable JARs, Maven Shade / Gradle Shadow uber-JARs, Spring Boot executable JARs/WARs, JPMS modular applications, and Jakarta/Java EE WARs.

```sh
# Target a specific Java release (8, 11, 17, 21, or 25; default 25)
unjw run --java-version 17 app.jar -- --verbose

# Run an executable WAR (e.g., Spring Boot WAR) as a CLI command
unjw run --command app.war -- arg1 arg2

# Run a modular application
unjw run --module-path libs app.jar

# Preserve and enable Java assertions
unjw wasm --keep-assertions app.jar -o app.wasm
unjw run -ea app.wasm
```

For multi-release JARs, pass `-Djdk.util.jar.version=N` or `-Djdk.util.jar.enableMultiRelease=false` when compiling or running an archive. For Spring Boot `PropertiesLauncher`, pass `-Dloader.config.location`, `-Dloader.path`, `-Dloader.main`, or `-Dloader.classLoader` at conversion time. Custom system class loaders can be selected with `-Djava.system.class.loader=example.AppLoader`.

<a id="java-8-installed-extensions"></a>
For **Java 8 installed extensions**, pass `-Djava.ext.dirs=PATHS` to `wasm` or archive `run`:

```sh
unjw wasm --java-version 8 -Djava.ext.dirs=./extensions app.jar -o app.wasm
unjw run app.wasm
```

### Serve Web Applications (Servlet, JSP, REST, CDI)

```sh
unjw wasm --java-version 17 app.war -o web.wasm
unjw run --listen 127.0.0.1:8080 --context-path /demo web.wasm
```

For a Java SE application that calls `SeBootstrap.start(...)`, use `unjw run app.jar`. The application selects the listener through `SeBootstrap.Configuration` (HTTP 8080 or HTTPS 8443 by default). Register resources explicitly through `Application.getClasses()` or `getSingletons()`. For small applications with statically resolvable resources, the compiler prelinks calls while preserving registration at startup. Standalone routes support literal paths, path templates, query and header parameters, and String or byte[] bodies. Path, query and header parameters can also use `List<T>`, `Set<T>` or `SortedSet<T>`. The default request body limit is 2 MiB. Set `.property("unjw.rest.maxRequestBytes", 4194304)` on the configuration builder for a 4 MiB limit. See [dispatch and security limitations](docs/COMPATIBILITY.md#rest-resource-dispatch).

For WAR deployments on Windows and macOS, use `unjw run --listen 0.0.0.0:8443 --tls-cert server.der web.wasm`. The DER leaf certificate selects an exact match in the current user's Windows personal certificate store or macOS Keychain. Install the server identity there before startup. unjw never imports a PEM key into the store. Windows supports TLS 1.2 and 1.3. On macOS the listener accepts TCP sockets before adding TLS, so it currently supports TLS 1.2 and HTTP/1.1 only. These listeners reject `--tls-key` at startup. Use `--tls-client-ca` to specify a separate PEM trust bundle for client authentication.

On Linux, enable HTTPS with PEM certificate and key files. All platforms can load users and roles from a JSON realm file.

```sh
unjw run --listen 0.0.0.0:8443 \
  --tls-cert cert.pem --tls-key key.pem \
  --realm realm.json web.wasm
```

For a WAR declaring `<auth-method>CLIENT-CERT</auth-method>`, add `--tls-client-ca clients.pem` to the HTTPS command. Provide only the intended client CA certificates in that PEM file. Map each verified leaf certificate to a user in `realm.json` using its 64 hexadecimal SHA-256 digits over DER. Replace the example fingerprint with the output of `openssl x509 -in client.pem -outform DER | sha256sum`.

```json
{"certificates":[{"sha256":"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef","name":"alice","roles":["reader"]}]}
```

Without a certificate, public URLs remain accessible. Protected URLs require a matching certificate and role. An invalid certificate fails the TLS handshake. Restart the listener after changing the CA file or realm.

- **Java EE (`javax.*`) compatibility**: `javax.*` servlet/Jakarta types are mapped to `jakarta.*` automatically. Pass `--disable-javax-to-jakarta` to turn this off.
- **CDI XML alternatives**: Pass `--cdi-xml-alternatives` to `wasm` to honor alternative selections in `beans.xml`.
- **WASI HTTP component**: Pass `--wasi-http-component` to `wasm` to package a Servlet deployment as a [WASI HTTP component](docs/COMPATIBILITY.md#wasi-http).

#### Optional HTTP session storage

On Java 17 and later, unjw supplies the [Jakarta NoSQL 1.0 API](https://jakarta.ee/specifications/nosql/1.0/). Package the database provider and its dependencies in your WAR and inject `jakarta.nosql.Template` using CDI. The provider handles mapping, queries and persistence. See [compatibility and testing](docs/COMPATIBILITY.md#jakarta-nosql) before choosing a provider.

Sessions stay in memory by default. To enable external storage with a compatible CDI provider, select a session store during WAR conversion. The application uses ordinary `HttpSession` methods.

```sh
unjw run --session-store nosql:shop shop.war
unjw wasm --session-store nosql:shop:redis shop.war -o shop.wasm
unjw run shop.wasm
```

Use a unique, stable namespace for each deployment (`shop`). Servers sharing a store and namespace require external session affinity, including after session ID changes. Stop the previous owner before switching servers. The optional last component selects a CDI bean by name (`@Named("redis")`). Omit it to use the default bean. Configure the database and credentials through the provider. Recompile the WAR to change the selection. See [session limitations](docs/COMPATIBILITY.md#http-session-storage) before enabling persistence.

### Build a Standalone Native Executable

`unjw native` ahead-of-time compiles a Wasm module for the build host and links it with a release build of the Rust runtime, including only the runtime subsystems the application actually uses. The resulting binary runs with no `unjw` CLI, no JVM, and no external `.wasm` files.

```sh
unjw wasm --java-version 17 app.jar -o app.wasm \
  --keep-class 'com.example.plugins.**' \
  --keep-class 'com.example.Factory'
unjw native app.wasm -o app
./app first "two words"
```

Servlet WARs package the same way into a standalone HTTP server binary:

```sh
unjw wasm --java-version 17 app.war -o web.wasm
unjw native web.wasm -o web
./web --listen 127.0.0.1:8080 --context-path /demo
```

- Use repeatable `--keep-class PATTERN` options on `wasm` to retain classes loaded dynamically by name (e.g., via `Class.forName`). `*` matches within one segment; `**` spans subpackages.
- All locales are included by default. Use `unjw wasm --keep-locale ja --keep-locale en-US app.jar -o app.wasm` or `unjw build --keep-locale ja,en-US` to select locales at the Wasm build stage. A language such as `ja` includes regional variants. A region such as `en-US` retains its parent `en` and the root fallback. Selection covers localized `.properties` and `ResourceBundle` classes from the application and dependencies, plus the built-in Java locale data. The shared `unjw` installation and input JARs stay intact. Native builds package the selected tables into the executable.
- On Windows, `unjw wasm --desktop` followed by `unjw native` produces a Windows GUI-subsystem `.exe` (native window rendering is pending).

### Split Dependencies & Export Static Methods

Split selected third-party JARs into sibling `.wasm` modules under `<output>.libs/`:

```sh
unjw wasm app.war \
  --split-jar 'vendor=WEB-INF/lib/vendor-*.jar' \
  --split-report deps.json -o web.wasm
unjw run web.wasm
# Relocate a split module at runtime if needed:
unjw run --module vendor=/opt/libs/vendor.wasm web.wasm
```

Export a specific public static method and invoke it directly from the CLI:

```sh
unjw wasm --entry 'demo.Math.twice(I)I' app.jar -o twice.wasm
unjw run --invoke demo.Math.twice twice.wasm -- 21
```

### Manage a Java Project

`unjw init` creates `unjw.config.json`, standard `src/main/{java,resources}` and `src/test/{java,resources}` directories (plus `src/main/webapp/WEB-INF` with `--type war`), and `.gitignore` rules.

```json
{
  "project": { "name": "hello", "mainClass": "example.Main" },
  "dependencyManagement": {
    "org.junit:junit-bom": { "type": "pom", "version": "5.11.4" }
  },
  "dependencies": {
    "org.slf4j:slf4j-api": "2.0.17",
    "org.slf4j:slf4j-simple": { "version": "2.0.17", "scope": "runtime" }
  },
  "peerDependencies": {
    "jakarta.servlet:jakarta.servlet-api": "6.1.0"
  },
  "devDependencies": {
    "org.junit.jupiter:junit-jupiter-api": {}
  },
  "compile": {"args": ["--release", "17", "-encoding", "UTF-8", "-parameters"]},
  "wasm": {"args": []},
  "build": { "args": [], "targets": ["wasm"] },
  "test": {"args": ["--allow-dir", "", "-Dstage=test"]}
}
```

#### Default arguments

Every subcommand uses an object with an optional `args` array in
`unjw.config.json`. Each entry is one argument. **Migration required:** wrap each
former array in an object, for example change `"run": ["-Dmode=dev"]` to
`"run": {"args": ["-Dmode=dev"]}`. Direct arrays, including `[]`, are rejected.
Keep Java compiler options under `compile.args` and archive conversion options
under `wasm.args`. Other fields such as `processors` and `build.targets` keep
their existing formats.

```json
{
  "init": {"args": ["--type", "jar", "--package-name", "org.example"]},
  "install": {"args": ["--locked"]},
  "add": {"args": ["--dev"]},
  "remove": {"args": ["--dev"]},
  "tree": {"args": ["--offline"]},
  "outdated": {"args": ["--latest"]},
  "update": {"args": ["--offline"]},
  "compile": {"args": ["--release", "17"]},
  "jar": {"args": ["--with-sources"]},
  "wasm": {"args": ["--keep-assertions"]},
  "native": {"args": []},
  "build": {"args": ["--locked"], "targets": ["jar"], "outputDir": "build"},
  "test": {"args": ["--locked", "-Dstage=test"]},
  "run": {"args": ["-Dmode=dev"]},
  "clean": {"args": ["--dry-run"]},
  "publish": {"args": ["--repository", "./repo", "--with-sources"]}
}
```

A subcommand expands its `args` only when invoked **without arguments** or
when the **first argument is `--`**. The first `--` is consumed. Options after
it extend the defaults and override matching options, including the dependency
section, build targets and publication destination.

| Invocation | Behavior with the example above |
| --- | --- |
| `unjw build` | Applies `build.args` and builds a JAR with the lockfile |
| `unjw build -- --offline` | Combines `--locked` and `--offline` |
| `unjw build --offline` | Skips `build.args` and keeps `build.targets`, `build.outputDir` and compiler settings |
| `unjw add -- org.example:api:1` | Adds a development dependency |
| `unjw add org.example:api:1` | Adds a regular dependency |
| `unjw publish -- --dry-run` | Previews publication to `./repo` with sources |
| `unjw publish --dry-run` | Skips `publish.args` and requires a destination |
| `unjw run -- app.jar -- input.txt` | Applies `run.args` and passes `input.txt` to Java |
| `unjw run app.jar -- input.txt` | Passes `input.txt` to Java without `run.args` |

The default file is `unjw.config.json` in the current directory. To use another
file, put `--config FILE` before the subcommand or after the leading `--`.
A `--config` option immediately following the subcommand counts as an explicit
argument and skips defaults. To initialize a new directory with saved options,
use `unjw --config template.json init`. Only `init.args` is applied from the template.

You can save one input file in `run.args`, e.g. `{"run":{"args":["build/app.wasm"]}}`.
Then `unjw run` selects that file and `unjw run -- -- input.txt` passes an argument
to it. A later `--` separates guest or test launcher arguments, without enabling
defaults. Project metadata, dependencies and the settings of other build stages
remain in effect when a command skips its own defaults.

For a Central release you can save
`"publish": {"args": ["--central", "--signing-key", "FINGERPRINT"]}`.
Review the destination before publishing. Portal deployment operations
(`--status`, `--release`, `--drop`) require an explicit `--central` and deployment
ID on the command line. The Central origin override is also CLI-only.

#### Dependencies and the lockfile

Use `add` and `remove` to edit dependencies. When migrating scripts, change
`install <coordinate>` to `add <coordinate>` and `uninstall <coordinate>` to
`remove <coordinate>`. Keep `install` for fetching the configured dependencies.

```sh
unjw install                                           # Resolve and lock all dependencies
unjw add org.slf4j:slf4j-api:2.0.17                # Add/update a direct dependency
unjw add --dev org.assertj:assertj-core:3.27.3     # Add a devDependency
unjw add --peer jakarta.servlet:jakarta.servlet-api:6.1.0  # Add a provided dependency
unjw add commons-logging:commons-logging:exclude   # Globally exclude a module
unjw add org.slf4j:slf4j-api:latest                # Track latest release (pinned in lockfile)
unjw remove org.slf4j:slf4j-api
unjw tree                                              # Print resolved dependency trees
unjw outdated                                          # Check available updates (--latest for major)
unjw update                                            # Update versions and the lockfile
```

- `unjw.lock` pins resolved versions, ranges, and snapshots. Application dependencies stay at the top level. Optional `tests` and `processors` sections keep separate classpaths in the same file. Commit `unjw.lock` and run with `--locked --offline` in CI.
- Add build tools to `buildDependencies` with `unjw add --build example:codegen:1.0`. List processor classes in the top-level `"processors": ["example.Processor"]` array in invocation order. The processor path includes only build dependencies and their transitive dependencies. Test libraries in `devDependencies` stay separate. The built-in runner matches annotation names, module-qualified names, package wildcards and `*`. Processors can inspect source declarations and dependency members, read annotation defaults and classpath resources, resolve inherited generic signatures and process generated sources in subsequent rounds. [JSR 269 compatibility](docs/PLAN.md#ビルド専用のアノテーションプロセッサー) is still in progress. Run the [JSR 269 differential suite](tests/compare-project-jsr269.sh) with JDK 25 as the reference compiler. The [module test](tests/compare-project-modules.sh) checks lookup and output for two modules with identical package and type names. The [model test](tests/compare-project-model.sh) checks class-retained annotations and generic signatures against javac.
- Set `build.repositories` to customize Maven repositories (defaults to Maven Central).
- unjw and Maven share Central downloads in `~/.m2/repository`. unjw honors `<localRepository>` in `~/.m2/settings.xml`. Set `MAVEN_REPO_LOCAL` to override that path for unjw. For example, point it at the directory you pass to `mvn -Dmaven.repo.local=...`.
- `unjw remove` updates the project files and leaves cached dependencies intact. If a Central artifact is missing, unjw can read its old cache under `$XDG_CACHE_HOME/unjw/maven` (default `~/.cache/unjw/maven`) offline or import it on the next online install. Other HTTPS repositories keep separate caches by URL. Configured local directories are read directly.

#### Build stages and tests

Run `unjw wasm --with-aot-cache` without an archive to build the current project and cache its Wasm. Supply `--aot-cache-dir PATH` to choose a private directory. Repeating this command reuses matching cache entries. For Linux project builds, move the former `aot` target and its options to `build.wasm.args` as shown below.

```json
{
  "build": {
    "wasm": { "args": ["--with-aot-cache"] }
  }
}
```

`unjw build` adds these options to `wasm.args` whenever it generates Wasm, including with `--offline` or `--target native`. Single-valued options in `build.wasm.args` override shared Wasm defaults. The command line takes precedence for `--aot-cache-dir`. Direct `unjw wasm` and `unjw test` invocations keep their own settings.

Use `unjw jar` in place of `unjw compile` or `unjw build --target compile`. Keep Java compiler options in `compile.args`. Use `unjw wasm app.jar` for archive conversion.

The compiler sends class bytes directly to the JAR writer. The previous JAR and a source index under `.unjw-compile` let the next build reuse unchanged classes. When only method or constructor bodies change, the compiler parses the sources together and skips code generation for unchanged files. Changes to declarations, constants, the source list, compiler settings or dependencies trigger a full compilation. Resources are packaged afresh. Builds with annotation processors use temporary directories for processor outputs and run all rounds again.

`unjw build` executes stages in order (`jar` → `wasm` → `native`) up to `build.targets` (default `["wasm"]`) or the `--target` flags:

```sh
unjw build --target jar
unjw build --target native --with-aot-cache --locked --offline
unjw jar --with-sources --with-javadoc
unjw test
unjw test -- -- --select-class=example.CalcTest
```

`unjw test` compiles `src/main/java` and `src/test/java` into `<name>.jar` and `<name>-test.jar`, converts the test archive into a single Wasm module (`<name>-test.wasm`) with AOT caching, and invokes the test launcher's `main` method (default: `org.junit.platform.console.ConsoleLauncher` with `execute --scan-classpath` when no arguments follow `--`; override with `--launcher CLASS` or the `test.args` array in `unjw.config.json`).

#### Cleaning build outputs

Run `unjw clean --dry-run` to preview removals and `unjw clean` to apply them.
Build and test commands record generated archives, staged libraries, Wasm files
and the default native executable in `.unjw-outputs-<name>.json` under
`build.outputDir`. Clean removes these files, marked class directories and
compiler caches. It leaves untracked files (including older unrecorded archives),
custom native output paths, `unjw.lock`, Maven repositories and AOT caches intact.

#### Publishing Maven releases

Set the project coordinates in `unjw.config.json`, for example
`"project": {"name":"common","groupId":"org.example","version":"1.0.0"}`.
The artifact ID defaults to `project.name`. Set `project.artifactId` to change it.
Command-line overrides are `--group-id`, `--artifact-id` and `--version`.

```sh
unjw publish --repository ./repo --dry-run
unjw publish --repository ./repo --with-sources --with-javadoc
unjw publish --repository https://repo.example.org/releases --locked --dry-run
```

Set the destination in `publish.args` or on the command line. Relative repository paths start in the working directory.
Dry runs resolve dependencies and build the files without writing to the destination.
Use `--locked` to keep the lockfile unchanged and `--offline` for local publication.
The published JAR omits local Class-Path entries. The POM includes resolved direct
dependencies with their scopes and exclusions. Use a fixed release version, e.g.
`unjw add org.example:common:1.0.0` with the destination in `build.repositories`.

Local publication refuses to replace an existing version directory. HTTPS publication
uses a separate PUT with `If-None-Match: *` for each file, uploading the POM last.
Set `UNJW_PUBLISH_TOKEN` for Bearer authentication. Use a repository that enforces
immutable releases. A failed upload may leave a partial release.

#### Maven SNAPSHOTs

Use a version ending in `-SNAPSHOT` in the project or on the command line.

```sh
unjw publish --repository ./repo --version 1.1.0-SNAPSHOT --with-sources
unjw publish --repository https://repo.example.org/snapshots --version 1.1.0-SNAPSHOT
unjw publish --central --version 1.1.0-SNAPSHOT
```

Each publication uses a UTC timestamp and build number and updates the artifact
and version level `maven-metadata.xml` files after uploading the artifacts. Serialize
uploads for the same group and artifact to avoid concurrent metadata changes.
A remote dry run skips repository reads, so its build number is illustrative.
Consumers can use `unjw add org.example:common:1.1.0-SNAPSHOT` with the repository
in `build.repositories`. The lockfile pins the timestamped build until
`unjw update org.example:common`. Locked builds need the pinned files to remain
available locally or in the repository.

For [Central SNAPSHOTs](https://central.sonatype.org/publish/publish-portal-snapshots/),
enable SNAPSHOTs for your verified namespace and provide the Portal token described
below. This sends files directly to `https://central.sonatype.com/repository/maven-snapshots/`.
There is no staging or signing step for SNAPSHOTs.

#### Central Portal releases

Use your verified namespace as the group ID. Supply the [required POM metadata](https://central.sonatype.org/publish/requirements/)
in `unjw.config.json`. Replace these example values with your project's details.

```json
{
  "project": {
    "name": "common",
    "groupId": "org.example",
    "version": "1.0.0",
    "pom": {
      "description": "Shared utilities for Example",
      "url": "https://example.org/common",
      "licenseName": "MIT",
      "licenseUrl": "https://opensource.org/license/mit",
      "developerName": "Example Maintainer",
      "developerEmail": "maintainer@example.org",
      "scmUrl": "https://example.org/common",
      "scmConnection": "scm:git:https://example.org/common.git",
      "scmDeveloperConnection": "scm:git:ssh://example.org/common.git"
    }
  }
}
```

Install GnuPG, make your public signing key available to Central, and configure
`gpg-agent` for the secret key. The default GPG signing key is used unless you
pass `--signing-key FINGERPRINT`. A dry run still signs all four files. It requires
no Portal credentials. Use a new filename for `--bundle`.

```sh
unjw publish --central --dry-run --bundle release.zip
```

The ZIP includes the JAR, sources JAR, Javadoc JAR and POM, each with an armored
detached signature and MD5, SHA-1, SHA-256 and SHA-512 checksums. Release builds
reject direct SNAPSHOT dependencies. Each invocation rebuilds and signs the files.
To keep an exact copy of an upload, include `--bundle` on the staging command.

Set `CENTRAL_USERNAME` and `CENTRAL_PASSWORD` to the two parts of a **Portal user
token** in your environment. Keep them out of project files. The
[Portal API](https://central.sonatype.org/publish/publish-portal-api/) uses Bearer
authentication and the SNAPSHOT repository uses Basic authentication. The default
origin is `https://central.sonatype.com`. Only use `--central-url HTTPS_ORIGIN` for
a trusted alternative service, as it receives the token.

```sh
unjw publish --central --locked
unjw publish --central --status DEPLOYMENT_ID
```

The first command stages a `USER_MANAGED` deployment and prints its ID. Check
status until `VALIDATED` or `FAILED`. A failed validation prints the Portal
errors and exits with a nonzero status. To **publish permanently** after validation,
run `unjw publish --central --release DEPLOYMENT_ID`. To discard a validated or
failed deployment, use `unjw publish --central --drop DEPLOYMENT_ID`. These
operations use the deployment ID directly and do not rebuild the project.

### Optional JNI and Foreign Function & Memory support

The standard build does not load application native libraries. For trusted code, build
with `--features native-access` to enable [scalar JNI and Java 25 FFM calls](docs/COMPATIBILITY.md#native-access).
Native libraries run in the host process and have its full permissions. Only a subset
of the JNI function table is implemented.

### Configure the Runtime & Host Permissions

<a id="configure-the-runtime"></a>

By default, `unjw run` grants access to the host environment, filesystem, and network. Embedded Java commands can also launch host processes by default. Use the `--allow-*` flags to restrict resources independently (pass `""` to deny all):

| Resource | Default (omitted) | Allow specific entries (repeatable) | Deny all |
| --- | --- | --- | --- |
| Environment | Inherit UTF-8 host env vars | `--allow-env NAME` or `--allow-env NAME=VALUE` | `--allow-env ""` |
| Filesystem | Host root read/write | `--allow-dir HOST[::GUEST]` | `--allow-dir ""` |
| Incoming | Unrestricted | `--allow-incoming HOST[:PORT]` or `--allow-incoming CIDR` | `--allow-incoming ""` |
| Outgoing | Unrestricted | `--allow-outgoing HOST[:PORT]` or `--allow-outgoing CIDR` | `--allow-outgoing ""` |
| Processes (embedded Java commands) | Unrestricted | `--allow-process NAME=ABSOLUTE_PATH` | `--allow-process ""` |

```sh
# Deny guest access to the host environment, files, network and processes
unjw run --allow-env "" --allow-dir "" --allow-incoming "" --allow-outgoing "" --allow-process "" app.wasm

# Scoped access
unjw run \
  --allow-env LANG --allow-env APP_MODE=prod \
  --allow-dir "$PWD/data::/data" \
  --allow-incoming "" --allow-outgoing 127.0.0.1:8080 --allow-process "" app.wasm
```

**Process permissions**

Omitting `--allow-process` permits executable paths and command names resolved
through PATH. The first mapping restricts execution to the listed names.
An empty string clears the list. Later mappings add names again. The guest
chooses the arguments. A child runs with host OS privileges and can access
files and networks outside the guest's mounts and network rules. Pass
`--allow-process ""` when those restrictions must hold for the application.
Web deployments do not support subprocesses.

When a command imports process launch functions, use `--allow-process ""`
to keep it eligible for the Linux AOT cache. An explicit executable mapping
also disables the cache.

**Network permissions**

Each direction is independent. Omitting a flag allows all traffic in that direction. Repeat a flag to add entries. An empty string clears that direction's list and denies it until another entry is added.

- `--listen` selects the web server's local bind address. Java applications choose their own address with `ServerSocket` or `ServerSocketChannel`.
- `--allow-incoming client.example.org:8080` permits connections **from** the resolved client addresses **to local port 8080**. Omit the port for an OS-assigned listener port. The peer is the immediate client, including any reverse proxy.
- `--allow-outgoing api.example.org:443` permits connections **to** the resolved destination addresses on remote port 443. Replies on accepted TCP connections do not require a separate outgoing rule.

The launcher resolves hostnames at startup. Rules match IP addresses, so names sharing an address are indistinguishable at the socket layer. Use IPv4, bracketed IPv6 with a port, or a CIDR without a port. Replace a previous shared network list with separate entries for each direction you want to restrict.

```sh
unjw run --listen 127.0.0.1:8080 --allow-incoming localhost:8080 --allow-outgoing "" app.war
```

The equivalent `unjw.config.json` is

```json
{
  "run": {"args": ["--listen", "127.0.0.1:8080", "--allow-incoming", "localhost:8080", "--allow-outgoing", ""]}
}
```

**Linux AOT cache trust.** Cached `.cwasm` files contain native code. Use a dedicated directory accessible only to the current OS account, outside guest mounts. Trust every process running under that account and anyone who can populate or restore the directory. Ownership and permission checks cannot verify who generated the code. Use `--no-aot-cache` if you cannot trust those writers.

unjw publishes each entry once and reuses the first file when writers race. Never edit a published file in place, including while a process may have it mapped. To rebuild a damaged entry, remove it after stopping its users and rerun `unjw wasm --with-aot-cache` with the original project or archive and cache directory. A rejected entry is left untouched. Normal runs can compile in memory, while explicit cache preparation reports a failure if it cannot persist a usable entry.

Save reusable CLI defaults in `unjw.config.json` (see [docs/unjw.config.json](docs/unjw.config.json)) and load them with a leading `--`:

```sh
unjw --config unjw.config.json run -- app.wasm -- input.txt
```

Per-user `logging.properties`, `net.properties`, and `jaxp.properties` can be placed in `$XDG_CONFIG_HOME/unjw/conf/` (`lib/` for Java 8; `~/Library/Application Support/unjw` on macOS; `%APPDATA%\unjw` on Windows). Security overrides use guest paths via `-Djava.home=/jdk` or `-Djava.security.properties=/path`. HTTPS/JSSE uses the OS trust store by default; see [TLS configuration](docs/COMPATIBILITY.md#tls-trust).

### Additional Capabilities

#### Serve a Browser Session (Web AWT & Applets)

<a id="serve-a-browser-session"></a>

Run interactive AWT applications or Applets from a plain JAR in a browser over WebSocket (standard controls render as native HTML elements; custom painting renders on Canvas):

```sh
unjw wasm --web --main-class=example.Main app.jar -o app.wasm
# or: unjw wasm --web --applet-class=example.CounterApplet app.jar -o app.wasm
unjw run --listen 127.0.0.1:8080 app.wasm
```

See [Browser display](docs/COMPATIBILITY.md#browser-display) and [Headless AWT](docs/COMPATIBILITY.md#headless-awt) for details.

#### Run Wasm from Java (`javax.script`)

<a id="run-wasm-from-java"></a>

unjw includes a built-in `javax.script` engine (`"wasm"`, MIME `application/wasm`) for evaluating WAT or compiled `.wasm` modules inside Java code:

```java
ScriptEngine engine = new ScriptEngineManager().getEngineByName("wasm");
Invocable calls = (Invocable) engine;
engine.eval("(module (func (export \"answer\") (result i32) i32.const 42))");
System.out.println(calls.invokeFunction("answer")); // 42
((AutoCloseable) engine).close();
```

See [Wasm scripts](docs/COMPATIBILITY.md#wasm-scripts) for binary `.wasm` input, `CompiledScript` reuse, type mapping, and execution limits.

#### Optional Java Libraries, Printing, and Diagnostics

- **Swing** has an optional [Rust model API](crates/unjw-swing/) available with `--features swing`. Java applications can use a subset of the range, selection, list, combo box, table and tree models, plus layout calculations, rectangle operations, basic button and label operations, plain text editing and undo, column selection and movement, menu selection paths, and Metal and Nimbus selection. Swing painting is still pending. Other APIs still require the [Swing library](java/README.md).
- **External JMX/RMI** requires the [remote-rmi feature](crates/unjw-remote-rmi/). Standard registries stay local to the Wasm instance and open no host ports.
- **OS signing keys** — Run `unjw run --signing-key release=release.cer app.jar` with a DER public certificate. The application can sign arbitrary messages with this key. Grant access only to trusted applications. Load `KeyStore.getInstance("UNJW-Signing")` with `load(null, null)` and call `getKey("release", null)`. The private key stays in the OS.
- **Headless printing**: Enable an IPP/IPPS printer with `unjw run --ipp-uri ipps://printer.example.org/ipp/print app.wasm` (disabled by default; see [printing and sound](docs/COMPATIBILITY.md#headless-printing-and-sound)).
- **OpenTelemetry API**: Pass `--enable-opentelemetry` on `wasm` or archive `run` to prefer the bundled API over application classes (see [Local JMX and OpenTelemetry](docs/COMPATIBILITY.md#local-jmx-and-opentelemetry)).
- **Allocation report**: Pass `--lifetime-report allocations.json` to `wasm` to inspect compiler [allocation decisions](docs/COMPATIBILITY.md#allocation-decisions).

## CLI Options Reference

### Archive & Build Options (`wasm`, `native`, archive `run`)

| Option | Commands | Effect |
| --- | --- | --- |
| `--java-version N` | `wasm`, `run` | Select Java 8, 11, 17, 21, or 25 (default 25) |
| `--enable-preview` | `wasm`, `run` | Accept preview class files for the target release |
| `--keep-assertions` | `wasm`, `run` | Keep `javac` assertion checks for runtime `-ea`/`-da` |
| `--disable-javax-to-jakarta` | `wasm`, `run` | Disable automatic `javax.*` → `jakarta.*` mapping |
| `--enable-opentelemetry`, `--disable-opentelemetry` | `wasm`, `run` | Select bundled OpenTelemetry API or application classes (default) |
| `--otlp-endpoint HTTPS_BASE_URL` | `run` | Export runtime spans to `/v1/traces` and application logs, including explicit bodies and attributes, to `/v1/logs`. Requires the bundled API and network access. |
| `--session-store nosql:NAMESPACE[:BEAN]` | `wasm`, `run` | Enable Jakarta NoSQL HTTP session storage during WAR conversion |
| `--module-path PATHS` | `wasm`, `run` | Module path for JPMS launches (also supports `--add-modules`, `--add-reads`, `--add-exports`, `--add-opens`, `--enable-native-access`) |
| `-o FILE`, `--output FILE` | `wasm`, `native` | Output file path |
| `--command` | `wasm`, `run` | Launch an executable WAR through its `main` method |
| `--servlet CLASS` | `wasm` | Select a specific Servlet class |
| `--cdi-xml-alternatives` | `wasm` | Enable CDI alternatives from `beans.xml` |
| `--wasi-http-component` | `wasm` | Package a Servlet WAR as a WASI HTTP component |
| `--web`, `--desktop` | `wasm` | Build for browser AWT/Applet display or Windows GUI subsystem (`--main-class=CLASS` / `--applet-class=CLASS`) |
| `--entry 'Class.method(I)I'` | `wasm` | Export a public static Java method by JVM descriptor |
| `--keep-locale TAG` | `wasm`, `build` | Keep matching bundles and Java locale data (repeatable, default all) |
| `--keep-class PATTERN` | `wasm` | Retain classes matched by binary name pattern (`*`, `**`) |
| `--with-aot-cache`, `--aot-cache-dir PATH` | `wasm` | Precompile into the private Linux AOT cache |
| `--split-jar [NAME=]PATTERN`, `--split-report FILE` | `wasm` | Split selected JAR dependencies into separate Wasm modules |
| `--lifetime-report FILE` | `wasm` | Write compiler allocation decisions as JSON |

### Runtime & Server Options (`run`, `test`)

| Option | Effect |
| --- | --- |
| `-Dkey=value` | Set a Java system property |
| `-ea[:SELECTOR]`, `-da[:SELECTOR]`, `-esa`, `-dsa` | Enable or disable Java assertions |
| `--allow-env`, `--allow-dir`, `--allow-incoming`, `--allow-outgoing`, `--allow-process` | Control guest access to host environment, files, network, and processes |
| `--module NAME=PATH` | Override the path of a split Wasm module |
| `--invoke EXPORT` | Invoke an exported Wasm function created with `--entry` |
| `--aot-cache-dir PATH`, `--no-aot-cache` | Set or disable the private Linux AOT cache |
| `--max-cpus COUNT` | Cap parallel computations, including the caller (automatic by default, `1` disables helpers). This does not set OS affinity or limit I/O threads. |
| `--trace-config-sources` | Report configuration file names and source categories to stderr on successful reads. Disabled by default. |
| `--signing-key ALIAS=CERTIFICATE.der` | Allow a standalone Java command to sign with a matching Windows or macOS key. Repeat for additional identities. CLI only. |
| `--ipp-uri URI` | Expose an IPP/IPPS printer to `javax.print` |
| `--listen HOST:PORT` | HTTP server bind address (default `0.0.0.0:8080` for WARs, `127.0.0.1:8080` for `--web`) |
| `--context-path PATH` | Mount a Servlet app at a context path such as `/demo` (default `/`) |
| `--tls-cert DER` | Select a registered Servlet server identity on Windows or macOS |
| `--tls-cert PEM_CHAIN --tls-key PEM_KEY` | Enable Servlet HTTPS with a PEM key on Linux |
| `--https-redirect-origin ORIGIN` | For Servlet transport constraints, use `https://HOST[:PORT]` or `""` for a path and query only. Omit to return 403. |
| `--tls-client-ca PEM_CA` | Request client certificates for a CLIENT-CERT deployment |
| `--realm FILE` | Load Servlet users, certificate fingerprints and roles from a JSON file |
| `--max-accept-languages COUNT` | Limit the number of Accept-Language entries per request (default 10; `-1` for unlimited) |

For a protected request to `/app/report?id=1`, `--https-redirect-origin ""` returns a 302 with `Location: /app/report?id=1`. The browser keeps the current scheme. Use this mode only when a proxy handles the switch to HTTPS, since following the redirect directly over HTTP can cause a loop.

On Linux, the compute pool also watches visible cgroup v2 CPU throttling and local memory pressure events. It reduces parallelism after throttling, falls back to one lane under memory pressure and restores capacity gradually. No additional configuration is required.

Set `UNJW_TRACE_COMPUTE=1` on the host to log compute dispatch decisions, participating thread counts and binary Servlet request timings to stderr. For queued requests, `prepare_us` measures request preparation, `admission_us` measures time waiting for a queue slot, and `queue_us` measures the wait after admission. For example, `UNJW_TRACE_COMPUTE=1 unjw run --max-cpus 2 app.jar` allows the caller and one helper. Repeated same-size computations can use fewer lanes when an extra lane offers little benefit. The trace reports `feedback` for reduced parallelism, `serial` for a single-lane sort and `wasm` for a single-lane Wasm loop selected by timing. For recompiled kernels, `unjw sample` reports `total_us` through result writeback or completion of the original Wasm loop. Recompile existing Wasm files to enable automatic splitting of eligible Java `int[]` loops, including integer sums and dot products, square `double[]` matrix accumulations, and pure integer range reductions. For eligible synchronous Servlet and REST requests, `compute=park` and `compute=resume` identify the same request token across a handoff. The trace also reports process CPU time over sampling intervals, array transfers and asynchronous wait events. See [benchmark sources and instructions](benchmarks/README.md).

## Testing

Run Rust unit tests and OpenJDK comparison suites from the repository root (a JDK is required for Java comparison scripts; JDK 25 for the full API inventory):

```sh
cargo test --locked
cargo build --locked --bin unjw
bash tests/compare-runtime.sh --checksums
bash tests/compare-java-se.sh
bash tests/check-native.sh hello
```

[Native platform tests](.github/workflows/native-platform.yml) run only when triggered manually and cover Linux, Windows and macOS. Each runner builds its own CLI. Separate steps cover user settings for all five Java targets, WatchService against the native JDK 25, polling, TLS, randomness and Unix signal handling where available. Watch latency and short-lived events are reported in the job log. The Windows and macOS tests read system trust anchors without installing certificates.

To refresh the Java SE and Jakarta API support tables in `docs/COMPATIBILITY.md`, run `python3 tests/update-api-support.py` with JDK 25 and the reference API JARs.

## Documentation

- [API coverage and compatibility notes](docs/COMPATIBILITY.md)
- [Optional Java libraries (Swing)](java/README.md)
- [Optional JMX/RMI server](crates/unjw-remote-rmi/)
- [Implementation plan and optimization notes (Japanese)](docs/PLAN.md)

## License

unjw is licensed under the **GNU General Public License, version 2 only, with the Classpath Exception**. See [LICENSE](LICENSE) for details.

**SPDX**: `GPL-2.0-only WITH Classpath-exception-2.0`
