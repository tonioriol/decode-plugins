#!/usr/bin/env bash
# Memory search over memory/. The index and model live in the data folder Decode's own memory search
# uses, so Decode and every harness share one memory index.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
data=${DECODE_PLUGINS_DATA:-$HOME/.decode/plugin-data}
cwd=${CLAUDE_PROJECT_DIR:-$PWD}
project=$(git -C "$cwd" rev-parse --show-toplevel 2>/dev/null) || project=$cwd
args=(serve --storage "$data/memory" --project "$project" --folder memory --docs-only --tool search --description 'Search memory entries (memory/) by meaning for what, why, and status questions. When you know the folder or file, pass path to rank only its contents. Pass workspace to boost its project or project to restrict the search to one known project. Frontmatter terms such as status: active or a tag influence ranking, not filtering. Ranked results give project and file:lines; use rg for exact patterns or complete lists. If the entries do not fully answer the question, also search past chats before answering.')
config=
case ${DECODE_PLUGINS_HARNESS:-} in
  claude) config=${CLAUDE_CONFIG_DIR:-$HOME/.claude}; args+=(--claude-projects "$config/projects") ;;
  codex)  config=${CODEX_HOME:-$HOME/.codex}; args+=(--codex-sessions "$config/sessions") ;;
esac
# The client's own list of extra projects: each line holding an absolute path, taken literally, adds that project.
if [[ -n $config && -f $config/memory-projects.txt ]]; then
  while IFS= read -r line || [[ -n $line ]]; do
    if [[ $line == /* ]]; then args+=(--project "$line"); fi
  done < "$config/memory-projects.txt"
fi
exec "$here/decode-semantic.sh" "${args[@]}" "$@"
