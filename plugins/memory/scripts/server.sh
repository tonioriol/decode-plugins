#!/usr/bin/env bash
# Memory search over memory/. The index and model live in the data folder Decode's own memory search
# uses, so Decode and every harness share one memory index.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
data=${DECODE_PLUGINS_DATA:-$HOME/.decode/plugin-data}
args=(serve --storage "$data/memory" --project "${CLAUDE_PROJECT_DIR:-$PWD}" --folder memory --docs-only --tool search --description 'Search memory entries (memory/) by meaning for what, why, and status questions. When you know the folder or file, pass path to rank only its contents. By default only the current project is indexed; with scan roots configured, pass workspace to boost its project or project to restrict the search. Frontmatter terms such as status: active or a tag influence ranking, not filtering. Ranked results give project and file:lines; use rg for exact patterns or complete lists. If the entries do not fully answer the question, also search past chats before answering.')
for root in "${DECODE_PLUGINS_SCAN_ROOT:-}" "${DECODE_PLUGINS_SCAN_ROOT_2:-}"; do
  [[ -z $root ]] || args+=(--scan "$root")
done
exec "$here/decode-semantic.sh" "${args[@]}" "$@"
