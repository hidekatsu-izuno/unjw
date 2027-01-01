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

[配列アダプター](../src/runtime_cli/archive/image_io/convert/profile.rs) は `image-icc-cmyk` の入力を先に読み、[色変換](../crates/unjw-image-color/src/convert/profile.rs) の実行中だけプロファイルのバイト列を借用する。入力が短い場合はプロファイルが不正でも trap になる。結果の配列は入力と同じ具体型で新規に確保する。

[変換経路の準備](../src/runtime_cli/archive/image_io/convert/plan.rs) では、隣接する色空間 ID が等しく、プロファイルが同じゲスト参照または両方とも null の場合に重複を省く。`image-icc-plan` が返す externref は [ColorPlan](../crates/unjw-image-color/src/convert/plan.rs) を所有し、以後の `image-icc-row` は準備時点の変換表を使う。ゲスト配列への参照は保持しない。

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
tools/low-load cargo test --offline --locked -p unjw-image-color
tools/low-load cargo test --offline --locked --bin unjw -- host_abi_tests guest_array_tests http_io::tests cmyk_guest_results
tools/low-load cargo test --offline --locked --features swing,native-access,remote-rmi --bin unjw host_abi_tests
tools/low-load cargo build --offline --locked --bin unjw
tools/low-load --test cli bash tests/check-host-abi.sh
tools/low-load bash tests/check-host-abi.sh native
```

[ホスト登録テスト](../src/runtime_cli/host_abi_tests.rs) は ABI から import だけを持つ Wasm を組み立て、Servlet を含む CLI の登録と照合する。登録漏れ、未定義の登録、参照型の null 許容を含む型の差を検出する。重複登録は Wasmtime の Linker が拒否する。CDI は[専用の登録処理](../src/wasm/bytecode/link/discovery_vm.rs)で、未知の import を trap に置き換える前に照合する。
