# アーカイブのホスト関数と Wasm ABI

対象は core Wasm の `unjw:archive-runtime`。この版番号を含まないモジュール名を初版として維持する。WASI、Component、動的クラス用の他のモジュールはそれぞれの規約に従う。

## 初版の読み方

[初版の一覧](../crates/unjw-host-abi/archive-v1.txt) は先頭行がモジュール名、以降が機能、名前、引数型、戻り値型の順。例えば次の行は、配列参照と整数を二つずつ取り、配列参照または null を返す。

```text
core image-icc-cmyk (array,i32,i32,array) -> (array?)
```

- `core` は標準構成で定義する。ほかの行の先頭は Cargo の機能名。ホストごとに登録できる関数は異なる。例えば `cdi-*` はコンパイル時の CDI 検出用 VM にだけ登録する。
- `array`、`struct`、`eq`、`extern`、`func` は共有されない参照型で、末尾の `?` が null 許容を表す。`()` は値がないことを表す。引数、複数の戻り値ともに左から順に並ぶ。
- `= 名前` は同じ型を持つ別名の対応先を表す。別名ごとの Java の動作も維持する。Java 8 専用のデコーダー名を優先し、該当しなければ Java 11 以下で旧 UTF-16 名を使う。該当する別名がなければ通常名を使う。
- `array-list-step` と `character-loop` は基底名を記載した。実際には `array-list-step/17` のように対象 Java リリースを十進数で付ける。ホストは対象の Wasm を読み込むときに補助関数を準備する。

## WasmGC の配列と文字列

[Wasmtime 共通層](../crates/unjw-host-wasmtime/src/lib.rs) はルートの Cargo.toml で指定する同梱版 Wasmtime を使う。新しいホスト実装はこの crate を直接参照する。

- `GuestArray` は呼び出し元のルートスコープに属する。`GuestBytes` は配列への参照と検査済みの範囲を保持し、アクセスのたびにストアからデータを借りる。オフセットは指定範囲の先頭から数える。終端の長さ 0 は許可し、範囲外や変更不可の配列への書き込みはエラーにする。借りたスライスはコールバック内で使い切る。
- `bytes_array`、`char_array`、`array` はテンプレートと同じ具体的な配列型で新しい配列を作る。Java の `char[]` は常に UTF-16 のコード単位を保持する。
- 文字列の格納形式は Latin-1 の i8 配列または UTF-16 の i16 配列。`units` は孤立したサロゲートも保存し、Rust の `String` に変換する `string` は孤立したサロゲートを U+FFFD に置き換える。`string_storage` は幅を変更するとき、ゲストが公開する `unjw-string-bytes` または `unjw-string-chars` の型を使う。必要な幅を確保できなければエラーにする。
- 文字列を `char[]` のひな型にも使う場合、`utf16_storage` は i16 配列をそのまま返し、Latin-1 だけをゲストの i16 配列に変換する。例えば HTTP は URI の格納形式にかかわらず、応答ヘッダーに UTF-16 の値を格納できる。

## ICC 色変換

[配列アダプター](../crates/unjw-image/src/io/convert/profile.rs) は `image-icc-cmyk` の入力を先に読み、[色変換](../crates/unjw-image/src/convert/profile.rs) の実行中だけプロファイルのバイト列を借用する。入力が短い場合はプロファイルが不正でも trap になる。結果の配列は入力と同じ具体型で新規に確保する。

[変換経路の準備](../crates/unjw-image/src/io/convert/plan.rs) では、隣接する色空間 ID が等しく、プロファイルが同じゲスト参照または両方とも null の場合に重複を省く。`image-icc-plan` が返す externref は [ColorPlan](../crates/unjw-image/src/convert/plan.rs) を所有し、以後の `image-icc-row` は準備時点の変換表を使う。ゲスト配列への参照は保持しない。

## 文書と JDBC

[共通の文書操作](../crates/unjw-host-wasmtime/src/document.rs) は externref が所有する文書に対して種別、検索、整数値、文字列を問い合わせる。JSON と XML は別々に実装し、個別の操作で必要な型を検査する。文字列の戻り値はゲスト配列にコピーし、参照を文書に保存しない。

[JDBC](../crates/unjw-jdbc/src/lib.rs) は SQL 日時と WebRowSet XML を別々に登録する。日時変換は呼び出し元の既定タイムゾーンを使う。[WebRowSet](../crates/unjw-jdbc/src/rowset.rs) はバイト入力に XML の文字コード判定を使い、文字入力は UTF-16 として受け取る。更新前の値、更新の有無、現在値を保持し、null と空文字列を区別する。

## Base64 と音声

- [Base64](../src/runtime_cli/archive/base64.rs) は入力範囲を借用し、出力先の指定があるときは長さを検査してからブロック単位で書き込む。出力先の指定がなければ新しい配列を返す。入力の不正と出力領域の不足は別のエラー値で返す。ストリームの状態と Java コールバックはゲスト側に残す。
- [MIDI ファイル](../src/runtime_cli/archive/midi_file.rs) のオフセットは元のバイト配列内の位置。範囲内に完全なメッセージがない場合は先頭の戻り値が -1、配列が null になる。
- [音声変換](../src/runtime_cli/archive/sampled.rs) は出力の範囲を先に検査し、変換後に指定範囲へコピーする。再サンプリングに失敗したときは -1 と入力時の位置を返す。

## ファイルと ZIP

[パスの解決](../crates/unjw-fs/src/open.rs) では呼び出し元のマウントを参照する。ゲストの UTF-16 パスはファイル操作時に変換する。マウント範囲外のパスや不正な入力の失敗は、各 Java API に応じたステータスまたは null で返す。

[リソース転送](../src/runtime_cli/archive/resource_data.rs) は新規配列を返す場合と既存配列にコピーする場合を区別し、ゲストの参照を保存しない。ZIP の [ストリーム](../crates/unjw-zip/src/streams.rs) は圧縮状態を所有する。入出力スライスのポインターは処理中だけ借用し、エラー時も切り離す。[ZIP ディレクトリ](../crates/unjw-zip/src/directory.rs) は同名のエントリーを物理順で列挙できる。ゲストのファイル記述子と Java オブジェクトの寿命はホストが管理する。

## 登録グループと native の選択

[unjw-core](../crates/unjw-core/Cargo.toml) が Java の読み込みと Wasm の生成を担う。[unjw-host-runtime](../crates/unjw-host-runtime/Cargo.toml) はこの API と機能別 crate を使い、コマンドと Servlet のストアにホスト関数を登録する。実装ファイルは従来の [src/runtime_cli](../src/runtime_cli.rs) 以下で共有する。通常の CLI と AOT 専用の起動処理は同じ登録順を使う。ルートの `unjw` は従来の公開 API を再公開する。

- [アーカイブの登録表](../src/runtime_cli/archive/services.rs) は、各組の提供する ABI 識別子と登録処理を対にする。先頭の識別子はリンクマップで登録処理を識別するためにも使う。機能フラグが必要な組では宣言と登録に同じ条件を付ける。
- [登録の選択処理](../src/runtime_cli/archive/services/registry.rs) はモジュール名と別名を含む関数名を照合し、`requires` の前提を推移的に追加する。`command` は標準入力や継承ソケットなど、WASI の直接参照がなくてもコマンドの実行環境が必要な関数を示す。依存先の循環があっても同じ組は一度だけ選ぶ。
- [システムの登録表](../src/runtime_cli/core_host/system.rs) は WASI と記述子の上書き順を保つ。システムの import があるときは、各組の登録結果からモジュール名と関数名を照合する。
- [native 変換](../src/runtime_cli/native/build.rs) は選択した組だけでリンクを検証する。[起動処理](../src/runtime_cli/native.rs) は同じ選択結果から定数評価で関数ポインターを取り出す。選択結果のバイト列はそのビルド専用で、保存した Wasm には含めない。動的クラスの仮想呼び出し先と単純名の問い合わせは、実行時コンパイルから独立して選択できる。

## 変更時の手順

1. 既存の名前、型、意味を維持する。互換な追加は [共通定義](../crates/unjw-host-abi/src/lib.rs) に新しい名前で追加し、初版の一覧には対応する行だけを追記する。Rust の列挙値や native 登録表の位置は ABI に含めない。
2. 配列の要素型と範囲、書き戻し、文字列の符号化、null、参照の寿命、メモリの所有者、失敗時の Java 例外・エラー値・trap を機能ごとに明記する。例えば `image-icc-cmyk` はプロファイルのバイト配列と入力の float 配列を読み、順方向で 4 要素から 3 要素、逆方向で 3 要素から 4 要素の新しい配列を作る。プロファイルが不正なら null、変換がなければ長さ 0 の配列を返す。入力配列の範囲外アクセスは trap になる。
3. 既存の型や意味を変更する場合は新しい版のモジュール名を導入し、旧名を従来の動作に変換するアダプターを残す。未対応のモジュール・関数や型不一致は Wasmtime のリンク時に対象の import とともに報告する。
4. 旧 Wasm を置き換えず、通常の CLI と native の両方で動作を確認する。容量の測定は別に行う。

## 検証

[ArchiveV1.wasm](../tests/fixtures/host-abi/ArchiveV1.wasm) は分割前の CLI で [ArchiveV1.java](../tests/fixtures/host-abi/ArchiveV1.java) を Java 8 向けに変換した入力。旧名 `text-decode-known-legacy-utf16` を使う。比較スクリプトは一時ディレクトリで新規生成し、両方の出力と終了コード 0・37 を確認する。

```sh
tools/low-load cargo test --offline --locked -p unjw-host-abi
tools/low-load cargo test --offline --locked --manifest-path crates/unjw-host-abi/Cargo.toml --target-dir target --all-features
tools/low-load cargo test --offline --locked --lib discovery_host_abi
tools/low-load cargo test --offline --locked -p unjw-host-wasmtime
tools/low-load cargo test --offline --locked -p unjw-fs -p unjw-zip --lib
tools/low-load cargo test --offline --locked -p unjw-host-runtime -- host_abi_tests command_host_dependencies
tools/low-load cargo test --offline --locked -p unjw-image -p unjw-awt -p unjw-json -p unjw-text -p unjw-xml -p unjw-xml-crypto -p unjw-jdbc -p unjw-audio
tools/low-load cargo test --offline --locked --bin unjw -- host_abi_tests guest_array_tests http_io::tests cmyk_guest_results command_host_dependencies
tools/low-load cargo test --offline --locked --features swing,native-access,remote-rmi --bin unjw -- host_abi_tests command_host_dependencies cmyk_guest_results
tools/low-load cargo build --offline --locked --bin unjw
tools/low-load bash tests/check-host-dependencies.sh
tools/low-load cargo test --offline --locked -p unjw-classfile --lib
tools/low-load cargo test --offline --locked -p unjw-http -p unjw-servlet --features unjw-http/websocket,unjw-servlet/realm,unjw-servlet/tls --lib
tools/low-load --test cli bash tests/compare-dom-navigation.sh
tools/low-load --test cli bash tests/compare-xml-crypto.sh
tools/low-load --test cli bash tests/compare-classfile-signatures.sh
tools/low-load --test cli bash tests/compare-classfile-verify.sh
tools/low-load --test cli bash tests/check-host-abi.sh
tools/low-load bash tests/check-host-abi.sh native
```

[ホスト登録テスト](../src/runtime_cli/host_abi_tests.rs) は ABI から import だけを持つ Wasm を組み立て、Servlet を含む CLI の登録と照合する。登録漏れ、未定義の登録、参照型の null 許容を含む型の差を検出する。重複登録は Wasmtime の Linker が拒否する。CDI は[専用の登録処理](../src/wasm/bytecode/link/discovery_vm.rs)で、未知の import を trap に置き換える前に照合する。

[グループ別テスト](../src/runtime_cli/archive/services.rs) は各組の登録名を宣言と比較し、全別名を一つずつ選択する。native でも組ごとに import だけを持つ Wasm のリンクを検証する。システム側では終了コードの処理を有効・無効にした両方で、各登録名を単独で要求する。

容量を調査するときだけ、Linux で `tools/measure-native-size groups` を実行する。標準入力を使う一つのプログラムを、全組を有効にした対照と実際の選択結果でリンクする。[比較処理](../tests/native-group-size.py) はリンクマップに残る登録関数を組ごとに照合する。共通の下位関数は別の組から使われる場合がある。機能ごとの追加削減量は `hello`、`tcp`、`listener`、`classfile`、`xml`、`digest`、`tools`、`resources`、`file`、`zip`、`awt`、`jdbc`、`icc`、`base64`、`midi`、`sampled` を個別に指定して測る。

追加機能を含めた全登録の容量調査では、測定に使う CLI の機能を切り替え、最後に標準構成へ戻す。

```sh
tools/low-load cargo build --offline --locked --bin unjw
tools/measure-native-size groups
tools/low-load cargo build --offline --locked --features swing,native-access,remote-rmi --bin unjw
tools/measure-native-size groups
tools/low-load cargo build --offline --locked --bin unjw
```
