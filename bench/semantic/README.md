# Search benchmarks

Decode Semantic started as a Rust port of [MinishLab Semble](https://github.com/MinishLab/semble) ([`engine/`](../../engine)) and has been improved since. This page has three measurements, each tagged with the engine version it comes from:

- speed and memory on real data, against Python Semble 0.7.3;
- ranking quality on Semble's own benchmark, against Python Semble 0.9.0, and on questions about memory entries;
- an earlier in-process run of Semble's benchmark, kept as a dated record.

## Real data: speed and memory

Python Semble 0.7.3 against Decode Semantic, 2026-12-06. Both run as their own stdio MCP server, driven by the same client, with the same model (`minishlab/potion-code-16M-v2`), on one machine. Engine: the v0.1.6 release binary. Each cell reads Python → Decode Semantic (how many times better).

| | Code: 6,968 files, 118 MB | Memory entries: 206 MB | Past chats: 14,562 sessions, 434 MB of text |
| --- | ---: | ---: | ---: |
| Warm search, median ms | 4.69 → 1.17 (4.0×) | 2.49 → 1.18 (2.1×) | 11.26 → 3.20 (3.5×) |
| Cold index and first answer, s | 11.9 → 4.6 (2.6×) | 6.4 → 2.4 (2.7×) | 152.1 → 49.4 (3.1×) |
| Peak memory, MB | 1,036 → 438 (2.4×) | 709 → 328 (2.2×) | 10,466 → 4,907 (2.1×) |
| Idle memory after 150 searches, MB | 765 → 228 (3.4×) | 589 → 144 (4.1×) | 5,263 → 447 (11.8×) |
| Index on disk, MB | 153 → 84 (1.8×) | 75 → 48 (1.6×) | 1,486 → 1,002 (1.5×) |

- The data is the author's own: a code repository, his memory entries, and his past agent chats exported as text (user and assistant text only). The queries are 50 real past searches per corpus, a seeded sample.
- Code and memory entries: median of 3 runs. Past chats: 1 run.
- Apple M4 Pro, 14 cores, 24 GB, shared with other work (load 14.6–19.7, swap 10–12 GB), 4 compute threads and `nice -n 10` for both engines, one process at a time.
- Cold: empty index folder, spawn the server, wall time until the first answer. Warm: 100 searches after a warm-up pass. Memory is the macOS physical footprint (Activity Monitor's "Memory") summed over the process tree. Idle is measured 3 s after the last search.
- Python was run as `semble[mcp]==0.7.3` with `--content code docs config` on code and `--content docs` on memory entries and chats.
- Warm search favours Python slightly: Decode Semantic checks the folder for changes on every search, inside its timings, while Python's server skips revalidation for a while.
- This driver reads private data and is not published. Idle memory varies most between runs: Rust used 151–242 MB on code across these repetitions; the 2026-11-24 run measured 105 MB.

## Code quality: Semble's benchmark

[Semble's own benchmark](https://github.com/MinishLab/semble/tree/22a6c4c6ec1a35ada3ac9dac7682df26f302576c/benchmarks), 63 repositories, 1,251 queries, 19 languages. Scoring and queries come unchanged from upstream: commit `22a6c4c6` (Semble 0.9.0) for the v0.1.8, v0.1.11 and Python Semble 0.9.0 rows, run on one machine on 2026-12-07 (v0.1.11: 2026-12-08); commit `a1ba6c18` (Semble 0.7.3) for the older rows. Decode Semantic v0.1.7 scores the same on both commits.

v0.1.5 was tuned on this benchmark. The 63 repositories are split by hash, within each language, into 42 development repositories, used while tuning, and 21 held-out repositories, held back from it. Both splits score Decode Semantic v0.1.11 above Python Semble 0.9.0 with its default models (the Shimmer sparse model and `blink-code-16M-int8`); Decode Semantic keeps `potion-code-16M-v2` and BM25:

| NDCG@10 | 42 development repositories | 21 held-out repositories |
| --- | ---: | ---: |
| Decode Semantic v0.1.11 | 0.8663 | 0.8752 |
| Decode Semantic v0.1.8 to v0.1.10 | 0.8656 | 0.8741 |
| Python Semble 0.9.0 | 0.8496 | 0.8677 |
| Decode Semantic v0.1.5, v0.1.6 and v0.1.7 | 0.8633 | 0.8723 |
| Python Semble 0.7.3 | 0.8515 | 0.8611 |
| Decode Semantic v0.1.4 (start of the tuning) | 0.8516 | 0.8586 |

v0.1.8 takes two ranking changes from Semble 0.9.0: each further chunk of the same file is weighted 0.3 instead of 0.5, and the keyword index repeats the file name three times instead of twice. v0.1.5 embeds each code chunk with the words of its file path, fuses the two rankings with reciprocal rank fusion (k 40) and a 2× definition boost, and lets keyword search offer three times as many candidates. v0.1.11 weighs documentation chunks 0.6 instead of 0.8 in a search that also covers code: 8 development and 6 held-out queries rank better, none worse.

Scores on all 63 repositories together:

| NDCG@10 | Score |
| --- | ---: |
| Decode Semantic v0.1.11 | 0.8693 |
| Decode Semantic v0.1.8 to v0.1.10 | 0.8685 |
| Decode Semantic v0.1.6 and v0.1.7 | 0.8663 |
| Python Semble 0.9.0 | 0.8556 |
| Python Semble 0.7.3 | 0.8547 |
| Decode Semantic v0.1.3 | 0.8539 |
| Decode Semantic v0.1.2 | 0.8514 |
| Decode Semantic, engine of 2026-11-19 | 0.8513 |

- Decode Semantic indexes docs by default. The answers label code only, so a README ranked first costs NDCG; with docs turned off it scored 0.8553 on the engine of 2026-11-19 (above Semble's 0.8547). That code-only score was not re-measured on v0.1.3 or later.
- By query category (architecture / semantic / symbol), v0.1.8 scores 0.8208 / 0.8614 / 0.9705 and Python Semble 0.9.0 0.8050 / 0.8532 / 0.9494. Not re-measured on v0.1.11.
- On the benchmark's own speed mode, same run, v0.1.8 indexes a repository in 95 ms (cold, median) and answers in 0.19 ms (warm p50); Python Semble 0.9.0 takes 127 ms and 0.69 ms. The real-data speed and memory table above is from v0.1.6 against Python Semble 0.7.3; v0.1.8 changes ranking only, and v0.1.11 changes one ranking weight and was not re-timed.
- Python Semble 0.7.3's all-63 score is from the run of 2026-11-19.

## Memory ranking

Questions about the author's own memory entries, each labelled with the entry (and, where known, the lines) that answers it, scored with span-aware NDCG@10. 117 development queries, used while tuning, and 83 blind holdout queries, held back from it. The entries and questions are private.

| NDCG@10 | Decode Semantic v0.1.2 | Decode Semantic v0.1.3 | Decode Semantic v0.1.5 to v0.1.11 |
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
