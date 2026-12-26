# 性能比較

[性能比較資料](../docs/PERFORMANCE_COMPARISON.md) の再計測用に、Antigravity の作業領域にあった Java ソース、Servlet 設定、静的ファイル、HTTP 負荷クライアント、比較スクリプトをここに収録した。元の作業領域や保存済みの Wasm は不要。

Linux・WSL でリポジトリ直下から順に実行する。JDK 25、Python 3、GNU time、GCC、Tomcat Embedded Core 11.0.27 と Jakarta Annotation API 3.0.0 が必要。依存 JAR は Maven ローカルリポジトリ（`MAVEN_REPO_LOCAL`、既定は `~/.m2/repository`）から読む。HTTP 試験はループバックを使用する。

```sh
tools/low-load cargo build --offline --locked --bin unjw
tools/low-load bash tests/compare-sorted-match.sh
tools/low-load bash tests/compare-recursive-loops.sh
tools/low-load python3 benchmarks/run_cli_bench.py
tools/low-load python3 -B benchmarks/repeat_cli_bench.py string_regex
tools/low-load python3 -B benchmarks/repeat_cli_bench.py gc_tree
tools/low-load python3 -B benchmarks/repeat_cli_bench.py sieve
tools/low-load python3 benchmarks/run_servlet_bench.py
tools/low-load bash benchmarks/compare-kernels.sh
tools/low-load python3 benchmarks/measure-auto-parallel.py
```

- `compare-sorted-match.sh` はローカルなリストの拡張 for、マップの検索、ソート、文字列生成、正規表現の出力と例外を OpenJDK と照合し、対象の最適化が適用されたことも確認する。
- `run_cli_bench.py` は `Hello` と `CliBench` を使い、起動時間と 6 種の計算を測る。各計算は 20 回のウォームアップと 20 回の測定を行う。
- `repeat_cli_bench.py` は指定した 1 種をプロセスの実行順を変えて 3 試行する。各 20 回のウォームアップ後に 100 回測定し、中央値と p95 を表示する。全測定値は `target/benchmarks/repeat_<処理名>.json` に保存する。同じ CliBench.java から以前に生成した互換性のある Wasm が手元にあれば、`--baseline-wasm ファイル名` で比較に加えられる。
- `run_servlet_bench.py` は `BenchServlet` を同一の WAR から実行し、Tomcat と 4 経路の応答を照合する。`/compute` は素数の篩で、負荷生成には `http_bench.c` を使用する。
- `compare-kernels.sh` はアリーナと正規表現の境界条件を比較し、`SimdP2Bench` の中央値とチェックサムを出力する。
- `measure-auto-parallel.py` は補足試験。CLI と Servlet の計算を OpenJDK、unjw の上限 1、自動の順で比較する。こちらの `/compute` は整数範囲の集計で、HTTP の同時接続数は 1・4・16。各接続数で軽負荷、計算、計算と ping の交互実行、本文到着を 5 ms 遅らせた POST を含む混在負荷、500 件の JSON、軽負荷の順に測る。Python クライアントの全接続が準備できてから計時する。2 試行の RPS、両試行を合わせた経路別 p99、サーバープロセスの合計 CPU 秒（接続準備を含む）、ピーク RSS を標準出力に記録する。

CLI と Servlet の結果はそれぞれ `target/benchmarks/cli_results.json` と `target/benchmarks/servlet_results.json` に上書きする。作業ファイルは一時ディレクトリに作成する。現在の実行手順は開発用の共通バイナリ `target/debug/unjw` を使用する。第 4・5 節の旧リリースビルドの測定値と直接比較しない。
