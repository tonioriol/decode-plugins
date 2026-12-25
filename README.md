# Decode Semantic

[MinishLab Semble](https://github.com/MinishLab/semble), ported to Rust: code search by meaning for coding agents, as a plugin for Claude Code, Codex, OpenCode and Cursor. The search engine is one Rust binary. Searches stay on your machine, with no GPU or API key. The launcher uses Python 3.

The `semantic-search` plugin gives the agent a `project_search` tool that finds code by meaning and returns file, line and snippet. Decode Semantic v0.1.14 against Python Semble 0.9.2 with its default models, on a real repository (6,968 files, 107 MB; about 3,200 of the files, 37 MB of code and docs, are indexed), both run as MCP servers:

| | Python Semble 0.9.2 | Decode Semantic | |
|---|---:|---:|---:|
| Idle memory after 150 searches | 830 MB | 231 MB | 3.6× less |
| Peak memory | 1,391 MB | 436 MB | 3.2× less |
| Cold index to first answer | 6.0 s | 4.3 s | 1.4× faster |
| Warm search, median | 5.65 ms | 1.11 ms | 5.1× faster |
| Index on disk | 216 MB | 84 MB | 2.6× smaller |

On 442 MB of past chats, idle memory drops from 7,596 to 2,119 MB (3.6×). Ranking on Semble's own benchmark, NDCG@10: 0.8752 against 0.8677 on 21 repositories not used for tuning, 0.8663 against 0.8496 on the 42 used while tuning. With the same embedding model as Decode Semantic, Python Semble scores 0.8744 on those 21. [Benchmark and method](bench/semantic).

Also on the same engine:

- **Memory** (optional): a memory entry is a topic folder of Markdown files in your project where your assistant records what it did and why. The plugin finds relevant entries in later sessions, reminds the assistant to update them, and can search saved chats separately. In a [30-question test](bench/memory), the assistant answered 25 questions correctly using memory entries versus 17 reading full chats, with 2.5× fewer input tokens. Since v0.1.3, the entry search also ranks relevant results higher: NDCG@10 rose from 0.68 to 0.80 on our test questions and from 0.78 to 0.86 on questions kept aside ([method](bench/semantic#memory-ranking)).

Overview: [tonioriol.github.io/decode-semantic](https://tonioriol.github.io/decode-semantic/).

## Requirements

- macOS (Apple Silicon, Intel) or Linux (x86_64, aarch64). Windows only through WSL.
- Bash, curl and Python 3. The memory hooks also need Git, jq and ripgrep.

The first search downloads the pinned engine release and checks its SHA-256, then downloads the `minishlab/potion-code-16M-v2` model from Hugging Face. Indexes stay on your machine.

## Claude Code

```text
/plugin marketplace add tonioriol/decode-plugins
/plugin install semantic-search@decode-plugins
```

For memory entries too, add `/plugin install memory@decode-plugins` (it pulls in `semantic-search`).

## Codex

```sh
codex plugin marketplace add tonioriol/decode-plugins
codex plugin add semantic-search@decode-plugins
```

For memory entries too, add `codex plugin add memory@decode-plugins`. The search tools are pre-approved. The memory hooks need trust: run `/hooks`, review the memory handlers for SessionStart, Stop and PreCompact, and press `t` on each.

## OpenCode

```sh
git clone --branch v0.1.14 https://github.com/tonioriol/decode-plugins.git "$HOME/decode-plugins"
```

1. Merge [opencode-v1.json](clients/opencode/opencode-v1.json) (OpenCode 1.x) or [opencode-v2.json](clients/opencode/opencode-v2.json) (2.x) into `~/.config/opencode/opencode.json`, or `opencode.json` in the project. Replace `/absolute/path/to/decode-plugins` with the clone path.
2. Copy the skill:
   ```sh
   dest=.opencode   # or "${XDG_CONFIG_HOME:-$HOME/.config}/opencode" for all projects
   mkdir -p "$dest/skills/memory"
   cp "$HOME/decode-plugins/plugins/memory/skills/memory/SKILL.md" "$dest/skills/memory/"
   ```
3. Restart OpenCode. `opencode mcp list` shows both servers.

On 1.x a small plugin adds the matching memory entries on the first message of a new session. 2.x gets the tools and the skill only. Neither gets the Stop or PreCompact reminders.

## Cursor

Use the same clone. Pick `~/.cursor/` for all projects or `.cursor/` in one project:

1. Merge [mcp.json](clients/cursor/mcp.json) into `mcp.json` there. Replace the clone path; keep `${workspaceFolder}`.
2. Merge [hooks.json](clients/cursor/hooks.json) into `hooks.json` there. Replace the clone path.
3. Copy `plugins/memory/skills/memory/SKILL.md` to `skills/memory/SKILL.md` there.
4. Reload Cursor and check both servers under **Customize → MCP**.

Only the session-start hook is wired up; Cursor's stop and compaction hooks can't run the reminders. Use a single-folder workspace.

## Configuration

**Memory projects.** The current repository is always included. Claude Code and Codex also use their own session history, treating subdirectories of one checkout as the same project. Other clients use only the current project. A project is searched only if it exists and has a `memory/` directory; the plugin does not scan parent directories to find more.

To add projects to one client, list their absolute paths, one per line, in `~/.claude/memory-projects.txt` or `~/.codex/memory-projects.txt` (`CLAUDE_CONFIG_DIR` and `CODEX_HOME` overrides apply). Each line is used exactly as written, spaces included; lines that don't start with `/` are ignored. The file may be a symlink, so several clients can share one list. Restart the MCP server after editing.

**Upgrading from v0.1.12:** the `@decode` line no longer reads Decode's project list; it is now ignored, so projects that came only from Decode drop out of search. To keep any of them, write their absolute paths into the list.

Code search defaults to the current project. To index more source code, set `scan_root` and `scan_root_2` in the semantic-search plugin's Claude Code settings, or `DECODE_PLUGINS_SCAN_ROOT` and `DECODE_PLUGINS_SCAN_ROOT_2` elsewhere. Large roots take more time and disk space on the first run.

**Past sessions.** On Claude Code and Codex, memory's `search_chats` searches that harness's own past sessions (`~/.claude/projects` or `~/.codex/sessions`). Only user and assistant text is indexed: no tool calls, tool output or reasoning. The text extract and its index live in the plugin's data folder, about twice the size of that text, and refresh every 30 seconds while a session runs. Measured on 14,562 of the author's sessions (429 MB of text) with a build just before v0.1.2: the first search, which builds the index, takes 56 s; later ones about 2.6 ms; 550 MB of memory when idle.

**Data** lives in `~/.decode/plugin-data` (override with `DECODE_PLUGINS_DATA`): the engine binary, the memory entry index and, without Decode installed, the code index. With Decode installed, semantic-search shares Decode's own code index.

## Hooks

Hooks run only in top-level sessions of projects that have a `memory/` folder in a Git repository:

- **SessionStart** (startup, resume, after compaction): instructions for keeping memory entries, up to ten open features and up to three entries matching the opening prompt or the latest messages.
- **Stop**: one reminder when work was done but no memory entry was committed.
- **PreCompact**: holds compaction until the entry is committed.

Invoke `/memory:memory` to create, find or update memory entries. The workflow is in [SKILL.md](plugins/memory/skills/memory/SKILL.md).

## Development

```sh
python3 scripts/sync-launchers.py --check
python3 scripts/audit.py
python3 -m unittest discover -s tests
bash plugins/memory/hooks/test-hooks.sh
bash plugins/memory/hooks/test-native-hooks.sh
claude plugin validate . --strict
```

[scripts/decode-semantic.sh](scripts/decode-semantic.sh) is the launcher source; run `python3 scripts/sync-launchers.py` after editing it. Engine source, builds and releases: [docs/building.md](docs/building.md).
