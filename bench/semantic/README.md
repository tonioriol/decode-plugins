# Search benchmarks

Decode Semantic started as a Rust port of [MinishLab Semble](https://github.com/MinishLab/semble) ([`engine/`](../../engine)) and has been improved since. This page has three measurements, each tagged with the engine version it comes from:

- speed and memory on real data, against Python Semble 0.9.2;
- ranking quality on Semble's own benchmark, against Python Semble 0.9.2, and on questions about memory entries;
- an earlier in-process run of Semble's benchmark, kept as a dated record.

## Real data: speed and memory

Decode Semantic v0.1.14 (the release binary) against Python Semble 0.9.2, 2026-12-25. Both run as their own stdio MCP server, driven by the same client, on one machine. Each ships different default models: Python Semble uses `blink-code-16M-int8` and the Shimmer sparse model, Decode Semantic uses `potion-code-16M-v2` and BM25. Each cell reads Python → Decode Semantic (how many times better).

| | Code: 6,968 files, 107 MB | Memory entries: 9,357 files, 193 MB | Past chats: 14,636 files, 442 MB |
| --- | ---: | ---: | ---: |
| Warm search, median ms | 5.65 → 1.11 (5.1×) | 1.86 → 0.73 (2.5×) | 11.98 → 2.81 (4.3×) |
| Cold index and first answer, s | 6.0 → 4.3 (1.4×) | 4.1 → 2.1 (2.0×) | 72.8 → 44.2 (1.6×) |
| Peak memory, MB | 1,391 → 436 (3.2×) | 963 → 317 (3.0×) | 14,128 → 5,066 (2.8×) |
| Idle memory after 150 searches, MB | 830 → 231 (3.6×) | 563 → 141 (4.0×) | 7,596 → 2,119 (3.6×) |
| Index on disk, MB | 216 → 84 (2.6×) | 121 → 48 (2.5×) | 2,345 → 1,022 (2.3×) |

Python Semble 0.9.2 set to `potion-code-16M-v2`, the embedding model Decode Semantic uses, with its other defaults unchanged:

| | Code | Memory entries | Past chats |
| --- | ---: | ---: | ---: |
| Warm search, median ms | 4.99 | 1.94 | 11.31 |
| Cold index and first answer, s | 11.1 | 6.2 | 138.1 |
| Peak memory, MB | 1,507 | 1,037 | 14,210 |
| Idle memory after 150 searches, MB | 1,507 | 620 | 8,789 |
| Index on disk, MB | 216 | 121 | 2,345 |

- The data is the author's own: a code repository, his memory entries, and his past agent chats exported as text (user and assistant text only). The queries are 50 real past searches per corpus, a seeded sample. Sizes are file contents; in the code repository both engines index about 3,200 of the files (37 MB of code and docs) and skip the rest, such as JSON and images.
- Code and memory entries: median of 3 runs. Past chats: 1 run.
- Apple M4 Pro, 14 cores, 24 GB, shared with other work (1-minute load 15–20 at the start of each run, swap 3.5–5.7 GB), 4 compute threads and `nice -n 10` for both engines, one process at a time.
- Cold: empty index folder, spawn the server, wall time until the first answer. Warm: 100 searches after a warm-up pass. Memory is the macOS physical footprint (Activity Monitor's "Memory") summed over the process tree. Idle is measured 3 s after the last search.
- Python was run as `semble[mcp]==0.9.2` with `--content docs` on memory entries and chats and `--content code docs config` on code, and asked for full chunks (its default is 10 lines), as Decode Semantic returns.
- On code, Python therefore also indexed 461 config files (1.9 MB) that Decode Semantic never indexes. Three later runs without them gave Python 1,355 MB peak memory and a 206 MB index, so those ratios drop to 3.1× and 2.5×. Their timings were discarded because the machine was too busy, so the effect on speed is not measured.
- The warm-search ratio on code was 3.7×, 4.9× and 5.2× in the three runs. Decode Semantic uses more CPU time up to the first answer (12.9 s against 10.2 s on code, 163 s against 131 s on chats) but spreads it better over the 4 threads.
- Warm search favours Python slightly: Decode Semantic checks the folder for changes on every search, inside its timings, while Python's server skips revalidation for a while.
- Idle memory varies most between runs and days. On code, Python read 1,417 MB in one of its three runs and about 830 MB in the other two; the three later runs split the same way (1,355, 798 and 1,356 MB). Peak memory is the steadier figure. An earlier version of this page gave 447 MB for v0.1.6 on past chats; on 2026-12-25 the same v0.1.6 binary read 2,174 MB, so do not compare idle figures across dates.
- This driver reads private data and is not published.

## Code quality: Semble's benchmark

[Semble's own benchmark](https://github.com/MinishLab/semble/tree/22a6c4c6ec1a35ada3ac9dac7682df26f302576c/benchmarks), 63 repositories, 1,251 queries, 19 languages. Scoring and queries come unchanged from upstream: commit `22a6c4c6` (Semble 0.9.0) for the v0.1.8, v0.1.11 and Python Semble 0.9.0 rows, run on one machine on 2026-12-07 (v0.1.11: 2026-12-08); v0.1.14 and Python Semble 0.9.2 were run on 2026-12-21 with the scoring of 0.9.2 and match the v0.1.11 and 0.9.0 scores; commit `a1ba6c18` (Semble 0.7.3) for the older rows. Decode Semantic v0.1.7 scores the same on both commits.

v0.1.5 was tuned on this benchmark. The 63 repositories are split by hash, within each language, into 42 development repositories, used while tuning, and 21 held-out repositories. No value was tuned on the held-out ones, but their scores were checked before a change was kept, so they are not a fully blind test. Both splits score Decode Semantic v0.1.14 above Python Semble 0.9.2 with its default models (the Shimmer sparse model and `blink-code-16M-int8`); Decode Semantic keeps `potion-code-16M-v2` and BM25:

| NDCG@10 | 42 development repositories | 21 held-out repositories |
| --- | ---: | ---: |
| Decode Semantic v0.1.11 to v0.1.14 | 0.8663 | 0.8752 |
| Decode Semantic v0.1.8 to v0.1.10 | 0.8656 | 0.8741 |
| Python Semble 0.9.0 and 0.9.2 | 0.8496 | 0.8677 |
| Python Semble 0.9.2 with `potion-code-16M-v2` | 0.8493 | 0.8744 |
| Decode Semantic v0.1.5, v0.1.6 and v0.1.7 | 0.8633 | 0.8723 |
| Python Semble 0.7.3 | 0.8515 | 0.8611 |
| Decode Semantic v0.1.4 (start of the tuning) | 0.8516 | 0.8586 |

v0.1.8 takes two ranking changes from Semble 0.9.0: each further chunk of the same file is weighted 0.3 instead of 0.5, and the keyword index repeats the file name three times instead of twice. v0.1.5 embeds each code chunk with the words of its file path, fuses the two rankings with reciprocal rank fusion (k 40) and a 2× definition boost, and lets keyword search offer three times as many candidates. v0.1.11 weighs documentation chunks 0.6 instead of 0.8 in a search that also covers code: 8 development and 6 held-out queries rank better, none worse.

Scores on all 63 repositories together:

| NDCG@10 | Score |
| --- | ---: |
| Decode Semantic v0.1.11 to v0.1.14 | 0.8693 |
| Decode Semantic v0.1.8 to v0.1.10 | 0.8685 |
| Decode Semantic v0.1.6 and v0.1.7 | 0.8663 |
| Python Semble 0.9.2 with `potion-code-16M-v2` | 0.8577 |
| Python Semble 0.9.0 and 0.9.2 | 0.8556 |
| Python Semble 0.7.3 | 0.8547 |
| Decode Semantic v0.1.3 | 0.8539 |
| Decode Semantic v0.1.2 | 0.8514 |
| Decode Semantic, engine of 2026-11-19 | 0.8513 |

- Decode Semantic indexes docs by default. The answers label code only, so a README ranked first costs NDCG; with docs turned off it scored 0.8553 on the engine of 2026-11-19 (above Semble's 0.8547). That code-only score was not re-measured on v0.1.3 or later.
- By query category (architecture / semantic / symbol), v0.1.8 scores 0.8208 / 0.8614 / 0.9705 and Python Semble 0.9.0 0.8050 / 0.8532 / 0.9494. Not re-measured on later versions.
- On the benchmark's own speed mode, v0.1.14 indexes a repository in 102 ms (cold) and answers in 0.21 ms (warm p50); Python Semble 0.9.2 takes 155 ms and 0.74 ms.
- Python Semble 0.7.3's all-63 score is from the run of 2026-11-19.

## Memory ranking

Questions about the author's own memory entries, each labelled with the entry (and, where known, the lines) that answers it, scored with span-aware NDCG@10. 117 development queries, used while tuning, and 83 blind holdout queries, held back from it. The entries and questions are private.

| NDCG@10 | Decode Semantic v0.1.2 | Decode Semantic v0.1.3 | Decode Semantic v0.1.5 to v0.1.14 |
| --- | ---: | ---: | ---: |
| 117 development queries | 0.68 | 0.80 | 0.8119 |
| 83 blind holdout queries | 0.78 | 0.86 | 0.8679 |

v0.1.3 adds each Markdown chunk's heading chain to what is embedded and keyword-indexed, weighs docs a little below code when both are indexed (0.8 up to v0.1.10, 0.6 from v0.1.11; the memory questions score the same, as that folder holds no code), and tunes ranking for folders that hold only memory entries.

## Earlier run: in-process harness, engine of 2026-11-19

Full corpus, Semble 0.7.3, same model, same machine. Not re-run on v0.1.3 or later: the full corpus needs about 3 GB of disk; the commands below repeat it. Where the sections above measure the same thing (NDCG@10, speed), they supersede this table.

| | Decode Semantic | Decode Semantic, code only | Python Semble |
| --- | ---: | ---: | ---: |
| NDCG@10 (63 repos, 1,251 queries) | 0.8513 | 0.8553 | 0.8547 |
| Architecture / semantic / symbol | 0.804 / 0.845 / 0.951 | 0.807 / 0.848 / 0.954 | 0.808 / 0.847 / 0.954 |
| Cold index, mean ms (19 repos) | 110.8 | 123.6 | 658.5 |
| Warm query p50, ms | 0.32 | 0.34 | 1.92 |
| Tokens to first relevant hit | 358 | 353 | 353 |
| Recall at 500 / 1,000 / 2,000 tokens | 0.836 / 0.921 / 0.963 | 0.842 / 0.923 / 0.964 | 0.843 / 0.921 / 0.963 |

- Run on a busy 14-core Apple laptop with 4 threads each. Compare engines only on one machine.
- Decode Semantic's cold index includes writing and reopening its index file (about 3.6 ms); Python Semble builds in memory.
- Timings call the engines in-process, without CLI or MCP overhead, after the model is loaded, on small repositories. The real-data table above measures the servers as agents use them.

## Modes

- `quality`: NDCG@10 over all queries, per language and category.
- `speed`: cold index time and warm query p50 on 19 repos, CPU only.
- `token`: tokens read before the first relevant hit, and recall at token budgets.
- `ablations`: Python Semble only.

## Run

These commands repeat the ranking and in-process speed comparison with Python Semble 0.7.3. The real-data speed and memory test runs on private data and is not published.

Needs Rust 1.89+, Python 3.10–3.13, Git, and about 3 GB for the full corpus. From this folder:

```bash
git init upstream
git -C upstream remote add origin https://github.com/MinishLab/semble.git
git -C upstream fetch --depth 1 origin a1ba6c18a4b0a58a3d1a15217d64bc92678d1d9d
git -C upstream checkout --detach FETCH_HEAD

cargo build --release --manifest-path harness/Cargo.toml
./harness/target/release/decode-semantic-bench model ./model   # downloads and checksums the model

python3 -m venv .venv && .venv/bin/pip install -r requirements.txt
python3 fetch_corpus.py                      # or --repo axios --repo flask --repo rack for a quick run

export SEMBLE_INDEX_WORKERS=4 RAYON_NUM_THREADS=4 OMP_NUM_THREADS=4 OPENBLAS_NUM_THREADS=4 \
  MKL_NUM_THREADS=4 VECLIB_MAXIMUM_THREADS=4 TOKENIZERS_PARALLELISM=false MPLBACKEND=Agg
for engine in decode-semantic decode-semantic-code python; do
  for mode in quality speed token; do .venv/bin/python bench.py "$engine" "$mode"; done
done
```

Results go to `results/<engine>-<mode>.json`. Runs with `--repo` write `-subset` files. `python token` also needs `rg`. Delete `harness/target/`, `cache/`, `model/`, `.venv/` and `upstream/` afterwards to free the space.
