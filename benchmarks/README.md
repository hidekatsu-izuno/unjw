# 性能比較

[性能比較資料](../docs/PERFORMANCE_COMPARISON.md) の再計測用に、Antigravity の作業領域にあった Java ソース、Servlet 設定、静的ファイル、HTTP 負荷クライアント、比較スクリプトをここに収録した。元の作業領域や保存済みの Wasm は不要。

Linux・WSL でリポジトリ直下から順に実行する。JDK 25、Python 3、GNU time、GCC、Tomcat Embedded Core 11.0.27 と Jakarta Annotation API 3.0.0 が必要。依存 JAR は Maven ローカルリポジトリ（`MAVEN_REPO_LOCAL`、既定は `~/.m2/repository`）から読む。HTTP 試験はループバックを使用する。

```sh
tools/low-load cargo build --offline --locked --bin unjw
tools/low-load bash tests/compare-sorted-match.sh
tools/low-load bash tests/compare-recursive-loops.sh
tools/low-load bash tests/compare-general-optimizations.sh
tools/low-load python3 benchmarks/run_cli_bench.py
tools/low-load python3 -B benchmarks/repeat_cli_bench.py string_regex
tools/low-load python3 -B benchmarks/repeat_cli_bench.py gc_tree
tools/low-load python3 -B benchmarks/repeat_cli_bench.py sieve
tools/low-load python3 -B benchmarks/repeat_cli_bench.py graph_bfs
tools/low-load python3 -B benchmarks/repeat_cli_bench.py sha256
tools/low-load python3 -B benchmarks/repeat_cli_bench.py unicode_utf8
tools/low-load python3 benchmarks/run_servlet_bench.py
tools/low-load python3 benchmarks/run_servlet_bench.py --dynamic
tools/low-load python3 benchmarks/run_servlet_bench.py --dynamic --owner-control
tools/low-load bash benchmarks/compare-kernels.sh
tools/low-load python3 benchmarks/measure-auto-parallel.py
```

開発ビルドで CLI 本体の最適化の影響だけを調べる場合は、次の手順で通常の測定と別の JSON に保存する。依存ライブラリのビルド設定は変わらない。終了後は共有 CLI を通常の開発ビルドに戻す。

```sh
tools/low-load bash -ec '
  trap "cargo build --offline --locked --bin unjw" EXIT
  cargo rustc --offline --locked --bin unjw -- -C opt-level=1
  python3 -B benchmarks/run_servlet_bench.py --dynamic --owner-control --result-name servlet_dynamic_cli_opt1.json
'
```

- `compare-general-optimizations.sh` は Java 17・25 向けの Wasm を生成する。配列の範囲外、連結リストの集計、反復中の変更、型検査、丸めとオーバーフロー、サロゲートと不正 UTF-8 の扱いを OpenJDK と照合し、主要な変換が適用されたことも確認する。
- `compare-sorted-match.sh` はローカルなリストの拡張 for、マップの検索、ソート、文字列生成、正規表現の出力と例外を OpenJDK と照合し、対象の最適化が適用されたことも確認する。
- `run_cli_bench.py` は `Hello` と `CliBench` を使い、起動時間と 11 種の計算を測る。各計算は 20 回のウォームアップと 20 回の測定を行う。
- `repeat_cli_bench.py` は指定した 1 種をプロセスの実行順を変えて 3 試行する。各 20 回のウォームアップ後に 100 回測定し、中央値と p95 を表示する。全測定値は `target/benchmarks/repeat_<処理名>.json` に保存する。同じ CliBench.java から以前に生成した互換性のある Wasm が手元にあれば、`--baseline-wasm ファイル名` で比較に加えられる。
- `run_servlet_bench.py` は `BenchServlet` を同一の WAR から実行し、Tomcat と 4 経路の応答を照合する。`/compute` は素数の篩で、負荷生成には `http_bench.c` を使用する。
- `run_servlet_bench.py --dynamic` は両サーバーに同数の要求を送る。ping、JSON、素数の篩を 4 接続で各 12,000 件ウォームアップした後、Keep-Alive で 1 条件につき合計 4,800 件を 3 回測る。接続数の順序は 1→4→16、4→16→1、16→1→4 と入れ替える。req/s と p99 はそれぞれ 3 試行の中央値を表示し、各試行の結果は `target/benchmarks/servlet_dynamic.json` に保存する。
- `--dynamic --owner-control` は同じ CPU 上限で要求処理を所有者だけに限定した条件を加える。一時 Wasm の独立要求用エクスポート名だけを変更する。Linux では各試行の前後にサーバーの `/proc/<pid>/stat` を読み、全スレッドのユーザー・システム CPU 時間の合計を要求数で割った値（µs/件）と、負荷生成プロセスの起動から終了までの経過時間で割った値（平均使用 CPU 数）を記録する。負荷生成側の CPU 時間は含まない。
- `compare-kernels.sh` はアリーナと正規表現の境界条件を比較し、`SimdP2Bench` の中央値とチェックサムを出力する。
- `measure-auto-parallel.py` は補足試験。CLI と Servlet の計算を OpenJDK、unjw の上限 1、自動の順で比較する。こちらの `/compute` は整数範囲の集計で、HTTP の同時接続数は 1・4・16。各接続数で軽負荷、計算、計算と ping の交互実行、本文到着を 5 ms 遅らせた POST を含む混在負荷、500 件の JSON、軽負荷の順に測る。Python クライアントの全接続が準備できてから計時する。2 試行の RPS、両試行を合わせた経路別 p99、サーバープロセスの合計 CPU 秒（接続準備を含む）、各負荷直後の RSS とその内訳、ピーク RSS を標準出力に記録する。
- Linux x86-64 でサーバーの CPU 使用箇所を調べるには `tools/low-load python3 -B benchmarks/profile_servlet.py` を実行する。専用の一時ライブラリを測定対象の unjw にだけ読み込み、`SIGPROF` で採取した命令位置をプロセス終了後に `addr2line` で集計する。16 接続で各経路 3,200 件のウォームアップ後、32,000 件を測る。Wasm と共有ライブラリはファイル単位、unjw は関数単位で表示する。スレッドへのシグナル配送には偏りがあるため、標本の割合は CPU 時間の厳密な内訳には使えない。
- 時間の内訳を調べる場合は `tools/low-load env UNJW_TRACE_COMPUTE=1 python3 benchmarks/measure-auto-parallel.py` を使う。負荷前後の ping について、受付準備、受付枠待ち、待ち行列、ゲスト実行、応答の引き渡しまでの後処理を中央値と p99（µs）で示す。接続準備の ping も含む。標準試験の経路別内訳は `tools/low-load env UNJW_TRACE_COMPUTE=1 python3 benchmarks/run_servlet_bench.py` で取得する。unjw に 4 接続で各 2,000 件を送信し、標準試験の JSON ファイルは上書きしない。ワーカーを経由しない静的配信では内訳は空になる。ログ出力が計測に影響するため、サーバー間の性能比較にはトレースを無効にした結果を使う。

CLI と Servlet の結果はそれぞれ `target/benchmarks/cli_results.json` と `target/benchmarks/servlet_results.json` に上書きする。作業ファイルは一時ディレクトリに作成する。現在の実行手順は開発用の共通バイナリ `target/debug/unjw` を使用する。

## 数値配列の並列ソート

`tools/low-load python3 benchmarks/measure-array-sort.py` で同じ Wasm を 1 CPU 上限と自動選択で実行する。JDK 21 以降を使う。6 型の疑似乱数配列を各 12 回整列し、毎回の配列ハッシュを Java と照合する。262,144 要素は `Arrays.parallelSort`、524,288 と 1,048,576 要素は `Arrays.sort` を呼ぶ。配列生成とハッシュ計算を除き、ホストとの転送を含む呼び出し時間を測る。後半 6 回の中央値と実際に選ばれた並列数の内訳を表示する。トレース有効時の開発ビルドでの比較に用いる。

## CliBench の処理内容

標準計測は次の順に実行する。先頭 6 種の計算内容と順序は拡張前と同じ。新しい 5 種も入力データの生成を含めて計時する。入力は毎回同じで、時刻、外部ファイル、ネットワークに依存しない。

| 単独計測に指定する名前 | 1 回の処理 |
| --- | --- |
| `sieve` | 100 万までの素数を篩で求め、件数と合計を計算 |
| `matmul` | 160 × 160 の倍精度行列積 |
| `gc_tree` | 二分木の再帰的な生成と走査 |
| `collections` | 3 万件の文字列キーの登録、ソート、添字アクセスとマップ検索 |
| `string_regex` | 5,000 行のログ生成と正規表現による抽出 |
| `sha256` | 64 KiB のデータを 256 回投入して SHA-256 を計算 |
| `graph_bfs` | 32,768 頂点、各 4 本の有向辺を持つグラフを幅優先探索し、全頂点への到達を確認して距離を集計 |
| `iterator_orders` | 注文オブジェクト 16,384 件を格納したリストを Iterator で走査し、数量で絞り込んで 17 地域の売上を集計 |
| `unicode_utf8` | 2,048 行の多言語テキストを UTF-8 に変換して復元し、元の文字列との一致を確認してコードポイントを集計。補助文字と結合文字を含む |
| `dispatch` | 割引・手数料・最低料金の 3 実装を固定シードの疑似乱数で切り替え、同じ箇所から 131,072 回インターフェースを呼び出す |
| `decimal_invoice` | 512 明細の金額と税率 7.5% の税額を BigDecimal で計算。明細ごとに小数第 2 位まで HALF_EVEN で丸め、合計をセントに変換 |

Java 側で各反復のチェックサムの安定性を検証し、比較スクリプトで OpenJDK と unjw の結果を照合する。拡張前の 6 種版と比較するときは、同じ処理の中央値・p95 を使う。全体の時間、ピーク RSS、成果物のサイズには追加処理の影響が含まれる。
