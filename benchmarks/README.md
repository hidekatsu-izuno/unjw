# 性能比較

[性能比較資料](../docs/PERFORMANCE_COMPARISON.md) の再計測用に、Antigravity の作業領域にあった Java ソース、Servlet 設定、静的ファイル、HTTP 負荷クライアント、比較スクリプトをここに収録した。元の作業領域や保存済みの Wasm は不要。

Linux・WSL でリポジトリ直下から順に実行する。JDK 25、Python 3、GNU time、GCC、Tomcat Embedded Core 11.0.27 と Jakarta Annotation API 3.0.0 が必要。依存 JAR は Maven ローカルリポジトリ（`MAVEN_REPO_LOCAL`、既定は `~/.m2/repository`）から読む。HTTP 試験はループバックを使用する。

```sh
tools/low-load cargo build --offline --locked --bin unjw
tools/low-load bash tests/compare-sorted-match.sh
tools/low-load bash tests/compare-recursive-loops.sh
tools/low-load bash benchmarks/measure-byte-stride.sh
tools/low-load bash benchmarks/measure-byte-filter.sh
tools/low-load bash benchmarks/measure-java-compiler.sh
tools/low-load cargo test --offline --locked -p unjw-kernels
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

`measure-java-compiler.sh` は同じプロセスで `JavaCompiler.run()` を入力ごとに11回呼び、先頭2回を除いた9回の中央値と範囲を表示する。小規模なクラス、500メソッド、500メソッドと10段のソース依存、長い英文コメント群、CRLF の日本語コメント群を比較する。ファイルの読み書きは計測に含む。生成する15個の class の SHA-256 も表示するので、変更前後で照合する。

JAR から Wasm への変換は、同じ入力 JAR を保管し、変更前後に次のコマンドで測る。Java 25 向けに `unjw wasm` を6回起動し、先頭を除く5回の中央値と範囲を表示する。ファイル入出力と CLI 起動を含み、Wasmtime の AOT とアプリ実行は含まない。6回の Wasm が一致することを検査し、変更前後を照合するため SHA-256 を表示する。複数の JAR を指定すると順番に測る。

```sh
tools/low-load --test cli python3 benchmarks/measure-jar-wasm.py app.jar
```

開発ビルドで CLI 本体の最適化の影響だけを調べる場合は、次の手順で通常の測定と別の JSON に保存する。引数に 1 または 2 を指定すると、CLI バイナリだけに `-C opt-level=1` または `-C opt-level=2` を適用する。省略時は 1。ライブラリや依存パッケージのビルド設定は変わらない。並列実行の回帰試験後に動的配信と所有者のみの対照試験を行い、`target/benchmarks/servlet_dynamic_cli_opt1.json` または `target/benchmarks/servlet_dynamic_cli_opt2.json` に保存する。終了後は共有 CLI を通常の開発ビルドに戻す。

```sh
tools/low-load bash benchmarks/measure-servlet-optimized.sh 2 --threads
```

ウォームアップ条件、要求数、起動順の影響を分けて測るには `tools/low-load bash benchmarks/measure-servlet-optimized.sh 2 --matrix` を使う。通常ビルドの場合は `tools/low-load python3 -B benchmarks/run_servlet_bench.py --dynamic --matrix` を使う。結果はそれぞれ `servlet_matrix_cli_opt2.json` と `servlet_matrix.json`。各経路 12,000 件のウォームアップを 4 接続または 16 接続で行う。各条件で Tomcat 先行・unjw 先行の両方を実施し、プロセスを起動し直す。各プロセスで 4・16 接続と 4,800・9,600 件の 4 通りを順序を回転しながら各 4 回測る。起動順ごとの試行数は 4、合計は各条件 8。起動順は `reverse`、ウォームアップ時の接続数は `warm_clients`、本計測の接続数は `c`、要求数は `total` に記録する。

任意の `--threads` を付けると、同じバイナリでスレッド別の比較と区間計測も実行し、上記の例では `target/benchmarks/servlet_threads_cli_opt2.json` に保存する。区間計測の `unjw_trace` には次の項目がある。

- `drivers` は受付スレッド ID 別の要求数、接続担当での実行件数、平均開始待ち（µs）、接続担当で処理中だった時間の割合、最初の処理開始から最後の処理完了までの時間（µs）。
- `concurrency_fraction` は要求の組み立てから応答引き渡しまでの区間が同時に何件重なったかを経過時間の割合で示す。最初の組み立て開始から最後の引き渡しまでを分母とする。CPU 上で実行を中断した時間も含む。
- `executing_drivers` は実行スレッド ID ごとの処理件数と実行区間の合計を計測時間で割った値。所有者の実行を除く。`transferred` は受付担当以外の接続担当で処理した件数のうち、所有者のキューを経由せずに移動した件数。
- `claimed` は接続担当が所有者のキューから引き取った件数。`local` の内数で、1 件以上あれば `claim_wait_us` に受付から引き取りまで（`before`）と引き取りから要求組み立て開始まで（`after`）の平均時間を µs で記録する。
- `owner_at_depth` は所有者に渡った要求を、受付時に接続担当が処理中だった件数で分類する。受付と実行枠の取得は異なる時点で、枠の取得失敗の原因までは判別できない。

- `compare-general-optimizations.sh` は Java 17・25 向けの Wasm を生成する。配列の範囲外、連結リストの集計、反復中の変更、型検査、丸めとオーバーフロー、サロゲートと不正 UTF-8 の扱いを OpenJDK と照合し、主要な変換が適用されたことも確認する。
- `compare-sorted-match.sh` はローカルなリストの拡張 for、マップの検索、ソート、文字列生成、正規表現の出力と例外を OpenJDK と照合し、対象の最適化が適用されたことも確認する。
- `run_cli_bench.py` は `Hello` と `CliBench` を使い、起動時間と 11 種の計算を測る。各計算は 20 回のウォームアップと 20 回の測定を行う。
- `repeat_cli_bench.py` は指定した 1 種をプロセスの実行順を変えて 3 試行する。各 20 回のウォームアップ後に 100 回測定し、中央値と p95 を表示する。全測定値は `target/benchmarks/repeat_<処理名>.json` に保存する。同じ CliBench.java から以前に生成した互換性のある Wasm が手元にあれば、`--baseline-wasm ファイル名` で比較に加えられる。
- `run_servlet_bench.py` は `BenchServlet` を同一の WAR から実行し、Tomcat と 4 経路の応答を照合する。`/compute` は素数の篩で、負荷生成には `http_bench.c` を使用する。
- `run_servlet_bench.py --dynamic` は両サーバーに同数の要求を送る。ping、JSON、素数の篩を 4 接続で各 12,000 件ウォームアップした後、Keep-Alive で 1 条件につき合計 4,800 件を 3 回測る。接続数の順序は 1→4→16、4→16→1、16→1→4 と入れ替える。req/s、平均応答時間、p50、p95、p99 はそれぞれ 3 試行の中央値を表示し、各試行の結果は `target/benchmarks/servlet_dynamic.json` に保存する。
- `tools/low-load python3 -B benchmarks/measure_servlet_threads.py` は Linux、4 論理 CPU、JDK 25 用。サーバーの CPU を 4 と 3 に変え、各 9,600 件を 3 回測る。結果は `target/benchmarks/servlet_threads.json`。各試行の `groups` は役割別に、各スレッドの `/proc/.../schedstat` の CPU 実行時間と実行待ち時間を計測区間で割った組を格納する。Tomcat はウォームアップ後の jcmd、unjw は `UNJW_TRACE_SERVLET_THREADS` の起動時ログとスレッド名で分類する。別の区間計測は Tomcat の一時クラスと unjw の `UNJW_TRACE_SERVLET_PHASES` を使い、各 2,000 件の中央値、p99、平均を µs 単位で保存する。`phases` の `setup_cpu`、`guest_cpu`、`finish_cpu` は Servlet 呼び出し前・中・後に実行スレッドが使った CPU 時間。`executor_cpu` は unjw の同じ 3 区間の平均 CPU 時間を接続担当（`local`）と所有者（`owner`）別に示す。両者の記録上限は各プロセス 65,536 件。既存の結果に対し `--trace-only` で区間計測だけを更新できる。unjw の `reply` はバッファ済み応答のチャネル送信の経過時間・スレッド CPU 時間、送信開始から受け取りまで、送信終了後の待ち（最小 0）の順。各項目は中央値・p99・平均。接続担当で処理した件数を `local`、要求組み立て開始までの時間を担当別に `local_queue` と `owner_queue` に記録する。全応答がバッファに収まる WAR を対象とし、送信が戻る前に受け取った件数を `overlap` に記録する。
- `unjw_trace` の `slow_replies` は、受付枠の取得後からバッファ済み応答の受け取りまでが長かった上位 1%（2,000 件中 20 件）を集計する。各要求に割り当てた同一の記録から、実行開始待ち（`queue_us`）、要求の組み立て開始から応答チャネル送信開始まで（`execution_us`）、送信開始から接続担当の受け取りまで（`delivery_us`）の平均と、合計時間の平均（`total_us`）を求める。`owner` は所有者が実行した件数、`claimed` は接続担当が所有者のキューから引き取った件数。ソケット送信は含まない。クライアントの p99 とは計測区間も集計方法も異なる。
- 1 接続では両サーバーの `single.all` と `single.slow` に全件と往復時間が長い 1% の平均を記録する。要求順で照合し、呼び出し開始がクライアントの往復区間内にあることを確認する。呼び出し終了が本文受信より遅い場合は `overlap` に数え、経過時間だけを本文受信までに切り詰める。
- `single.near_p99` は 2,000 件を往復時間の昇順に並べた 1,971〜1,990 番目の平均、`single.worst` は最も遅い 1 件。Linux では診断時だけ `SO_TIMESTAMPNS` を有効にし、最初の `recvmsg` が返したカーネルの受信時刻から呼び出し直後までを `receive_delay_us` に記録する。TCP の読み出しに複数パケットが含まれる場合、時刻は最後のパケットに対応する。時刻が取得できない場合や時計の変化で差が要求区間外になった場合はこの平均から除き、有効件数を `stamped` に示す。`read_rest_us` は最初の読み出しから本文受信完了まで。これらは往復時間の内訳の補助指標であり、Servlet 終了前に送信が始まる場合もある。
- `trace-imports` 機能付きの CLI では、1 接続の `single` に Wasmtime のホスト呼び出し回数 `import_calls`、その中の CPU 時間 `import_cpu_us`、残りの CPU 時間 `other_cpu_us` が加わる。`write_cpu_us` はホスト関数の CPU 時間のうち、文字配列の範囲取得から文字コード変換・応答バッファへの書き込みまでを測る。書き込み後の送信待ちは含めない。ホスト関数から Wasm に再入した区間はホスト関数の時間から除く。同期処理で全応答がバッファに収まる場合に限って使う。時刻取得を伴うため、通常の性能比較とは分けて実行する。

  ```sh
  tools/low-load bash -ec 'trap "cargo build --offline --locked --bin unjw" EXIT
    cargo rustc --features trace-imports --offline --locked --bin unjw -- -C opt-level=2
    python3 -B benchmarks/measure_servlet_threads.py --trace-only --result-name servlet_imports.json'
  ```

- `--json-sizes` は 1 接続で同じ Servlet の `/json?n=1`、`/json?n=20`、`/json?n=100` を各 2,000 回ずつ測る。3 周して各サイズが先頭になる順に入れ替える。応答本文を Tomcat と照合し、`body_bytes` にバイト数を保存する。上のコマンドの Python 行を以下に置き換えると、起動を 3 回繰り返して区間別の CPU 時間を採取できる。

  ```sh
  for i in 1 2 3; do
    python3 -B benchmarks/measure_servlet_threads.py --json-sizes --result-name "servlet_json_sizes_${i}.json"
  done
  ```

- `slow_roundtrips` は同じ試験でクライアントの往復時間が長かった上位 1% を選ぶ。`before_us` はクライアントの計測開始から受付枠取得後まで、`after_us` は応答の受け取りからクライアントの本文読み取り完了まで。他の 3 区間は `slow_replies` と同じ定義で、`total_us` は 5 区間の合計。Linux の同一ホスト上で `CLOCK_MONOTONIC` を共有し、接続元ポートごとに要求順で照合する。パイプラインを使わず、再接続がなく、すべてのサーバー計測区間が対応するクライアントの往復区間に収まることを検査する。クライアントの時刻出力は区間計測時だけ有効になり、負荷生成スレッドがすべて終了してから出力する。
- `--dynamic --direct-control` は要求間の並列化を維持し、初回の HTTP メソッドを引数で渡す入口を無効にし、所有者から補助ワーカーに渡す条件（`unjw_standard_entry`）を加える。接続担当での実行にもこの入口が必要なため、入口の違いと実行スレッドの違いが両方含まれる。`--owner-control` と併用できる。
- `--dynamic --owner-control` は同じ CPU 上限で要求処理を所有者だけに限定した条件を加える。一時 Wasm の独立要求用エクスポート名だけを変更する。Linux では各試行の前後にサーバーの `/proc/<pid>/stat` を読み、全スレッドのユーザー・システム CPU 時間の合計を要求数で割った値（µs/件）と、負荷生成プロセスの起動から終了までの経過時間で割った値（平均使用 CPU 数）を記録する。負荷生成側の CPU 時間は含まない。 ユーザー時間とシステム時間の内訳は `server_user_us_per_request` と `server_system_us_per_request` に記録する。計時区間の外側で各スレッドの状態も読み、開始時と終了時に同じ ID・起動時刻で存在したスレッドについて自発的・非自発的なコンテキストスイッチ数を要求数で割る（`server_voluntary_switches_per_request`、`server_involuntary_switches_per_request`）。スレッド名の末尾の連番をまとめたグループごとの合計は `server_switches_by_thread_name` に自発的、非自発的の順に保存する。片方の時点だけに存在したスレッド数は `server_unmatched_threads` に記録する。
- `compare-kernels.sh` はアリーナと正規表現の境界条件を比較し、`SimdP2Bench` の中央値とチェックサムを出力する。
- `measure-auto-parallel.py` は補足試験。CLI と Servlet の計算を OpenJDK、unjw の上限 1、自動の順で比較する。こちらの `/compute` は整数範囲の集計で、HTTP の同時接続数は 1・4・16。各接続数で軽負荷、計算、計算と ping の交互実行、本文到着を 5 ms 遅らせた POST を含む混在負荷、500 件の JSON、軽負荷の順に測る。Python クライアントの全接続が準備できてから計時する。2 試行の RPS、両試行を合わせた経路別 p99、サーバープロセスの合計 CPU 秒（接続準備を含む）、各負荷直後の RSS とその内訳、ピーク RSS を標準出力に記録する。
- `tools/low-load python3 -B benchmarks/measure_servlet_drivers.py` は、Java 処理を所有者に固定し、計算の並列化を使わない経路と静的配信で I/O の並列度を比較する。CPU 上限を 4・1・2 に切り替え、4・16 接続で各 4,800 件を 3 回測る。結果は `target/benchmarks/servlet_drivers.json` に保存する。
- Wasm からの直接呼び出しは `tools/low-load env UNJW_TRACE_HOST_CALLS=1 python3 -B benchmarks/run_servlet_bench.py` で集計する。入力件数や配列長を変えながら要求を 1 件ずつ送り、2 周のウォームアップ後に同期処理の呼び出し数を `target/benchmarks/servlet_host_calls.json` に記録する。同じ環境変数を JAR の Wasm 変換時と実行時の両方に指定すれば、エントリ関数の実行中に記録した合計を標準エラーで確認できる。計測対象はコンパイラが出力する archive-runtime インポートへの直接呼び出し。間接呼び出し、別モジュール、非同期処理の帰属や所要時間は測らない。計測用の Wasm は通常の性能比較には使わない。
- Linux x86-64 でサーバーの CPU 使用箇所を調べるには `tools/low-load python3 -B benchmarks/profile_servlet.py` を実行する。専用の一時ライブラリを測定対象の unjw にだけ読み込み、`SIGPROF` で採取した命令位置をプロセス終了後に `addr2line` で集計する。16 接続で各経路 3,200 件のウォームアップ後、32,000 件を測る。スレッド別の標本数に所有者と I/O の役割を付け、unjw は関数単位、Wasm は `nm` と `objdump` から得た AOT の関数単位、libc はシステムコール復帰位置（関数名とオフセット）またはコードのページ単位で表示する。Wasm では標本数が最大の命令位置と周辺の逆アセンブル結果も表示する。スレッドへのシグナル配送には偏りがあるため、標本の割合は CPU 時間の厳密な内訳には使えない。
- `tools/low-load python3 -B benchmarks/measure_servlet_slots.py` は同じ WAR で整数集計を測る。`/total?scale=2` は一次式の総和で各試行 4,800 件、`/total?scale=2&mask=31` は XOR で添字を変換する総和で各試行 192 件。後者は中断枠を 1 件に制限した場合も測る。結果は `target/benchmarks/servlet_slots.json` の `affine` と `results` にそれぞれ記録する。
- 時間の内訳を調べる場合は `tools/low-load env UNJW_TRACE_COMPUTE=1 python3 benchmarks/measure-auto-parallel.py` を使う。負荷前後の ping について、受付準備、受付枠待ち、待ち行列、ゲスト実行、応答の引き渡しまでの後処理を中央値と p99（µs）で示す。接続準備の ping も含む。標準試験の経路別内訳は `tools/low-load env UNJW_TRACE_COMPUTE=1 python3 benchmarks/run_servlet_bench.py` で取得する。unjw に 4 接続で各 2,000 件を送信し、標準試験とは別の `target/benchmarks/servlet_phases.json` に保存する。Linux では同期ディスパッチの実行スレッドで CPU 時計を読み、要求の組み立て、ゲスト呼び出し（ホスト関数を含む）、応答の後処理についても中央値と p99 を µs 単位で記録する。`--trace-clients 1` または `--trace-clients 16` を付けると接続数を変えて `servlet_phases_c1.json` または `servlet_phases_c16.json` に保存する。補助ワーカーへの投入から実行開始までの時間を `handoff`、比較に使った期間数を並列度別に `sampled_windows` へ記録する。接続担当で実行した要求数を `local`、そのうち所有者の CPU 枠を借りている間に受け付けた件数を `lent`、接続担当を含む補助側で処理した要求数を `isolated_count`、2 件をまとめて引き渡した回数を `grouped_handoffs`、補助ワーカーが待ち行列から直接取得した件数を `continued` に記録する。同一接続の順序や管理処理のために、所有者が完了通知を待った回数を `order_wait_count`、その待ち時間の中央値と p99（µs）を `order_wait` に記録する。通知を即座に取得できた場合は含めない。Java スレッドの計算でも `UNJW_TRACE_COMPUTE=1` で `handoff_us` を確認できる。ワーカーを経由しない静的配信では内訳は空になる。接続担当で実行した要求はこのログの区間集計に含まれないため、両経路を合わせた時間は `measure_servlet_threads.py` で調べる。ログ出力が計測に影響するため、サーバー間の性能比較にはトレースを無効にした結果を使う。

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

### 一定間隔の配列書き込み

`tools/low-load bash benchmarks/measure-byte-stride.sh` は同じ配列に同じ添字列で書き込む 2 条件を交互に実行する。開始位置は 3、間隔は 2〜8、16、24、32、48、64、128、256。上限を 1 だけ変えても書き込みの位置や終了時の添字が同じになる。各条件 3 回のウォームアップ後、7 回の中央値を配列 1 回あたりの ns で示す。終了時の添字と OpenJDK との配列ハッシュの一致も検査する。

[一定間隔の書き込み](../src/wasm/bytecode/lower/byte_loop.rs)では、対象範囲を間隔で割った整数部分が、間隔 1〜4 では 1,024、5〜48 では 2,048、49 以上では 4,096 に達すると一括処理を試みる。配列境界、終了時の添字、他の Java タスクによる干渉の有無も検査する。Wasmtime は書き込み可能な範囲を GC 停止中だけホストに貸し出す。[unjw-kernels](../crates/unjw-kernels/src/stride.rs) は間隔 2〜8 で `wide::u8x16` を使い、対象外のバイトを保持する。16 バイトのベクトルと間隔の最小公倍数を処理単位とし、端数は逐次処理する。間隔 9 以上は 8 回ずつ書き込む。

2026-12-28 の x86-64 開発ビルド（AMD Ryzen AI 9 465、SSE2）で各切り替え位置を測定した。間隔 128・256 では、切り替え直後は一括処理が遅い。

| 間隔 | 書き込み回数 | Wasm ループ（ns） | 一括処理（ns） |
| ---: | ---: | ---: | ---: |
| 2 | 1,024 | 339 | 284 |
| 3 | 1,024 | 339 | 293 |
| 4 | 1,024 | 349 | 303 |
| 5 | 2,048 | 701 | 373 |
| 6 | 2,048 | 682 | 385 |
| 7 | 2,048 | 682 | 418 |
| 8 | 2,048 | 680 | 436 |
| 16 | 2,048 | 680 | 661 |
| 24 | 2,048 | 708 | 681 |
| 32 | 2,048 | 749 | 679 |
| 48 | 2,048 | 799 | 741 |
| 64 | 4,096 | 1,670 | 1,558 |
| 128 | 4,096 | 1,883 | 2,019 |
| 256 | 4,096 | 2,016 | 2,256 |

### byte 配列と boolean 配列の条件付き集計

[コンパイラ](../src/wasm/bytecode/lower/byte_loop.rs)は、ゼロまたは非ゼロの要素数と添字の合計を求めるループで、対象範囲が有効かつ 1,024 要素以上であり、実行中の他の Java タスクによる干渉がない場合に `filter-bytes` を使う。ホストは GC 配列を直接読み、x86-64 で AVX2 が利用できる場合は 512 バイト単位で集計する。他の環境と端数には 8 バイト単位の処理と逐次処理を使う。負の添字や部分的な範囲外アクセスでは元のループで例外までの結果を保持する。

[単独試験](ByteFilterBench.java)は開始位置 3 からゼロの件数と添字の合計を求める。反復ごとに先頭の値を変更し、5 回のウォームアップ後の 9 回の中央値を走査 1 回あたりの ns で示す。通常の開発ビルドで 13 条件すべてのチェックサムが OpenJDK と一致した。以下は抜粋で、HTTP 処理や配列の初期化は含まない。

| 要素数 | OpenJDK（ns） | unjw（ns） |
| ---: | ---: | ---: |
| 1,023 | 194 | 722 |
| 1,024 | 200 | 253 |
| 4,096 | 880 | 302 |
| 50,000 | 11,173 | 1,191 |
| 65,536 | 13,843 | 1,416 |
| 524,288 | 127,891 | 9,489 |
