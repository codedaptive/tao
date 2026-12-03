# unix_python.sh: the Python engines, installed with the uv the workflow provides; ci_engines_unix.sh sources it.
# Reads the entry's B and adds to its failed (through fail).
# shellcheck shell=bash

install_uv_tools() {
  for p in ruff==0.17.4 pylint==4.1.4 mypy==2.4.1 vulture==2.16 yamllint==1.38.0 sqlfluff==4.5.0; do
    log "uv $p"
    UV_TOOL_BIN_DIR="$B" uv tool install --force "$p" || fail "$p"
  done
}
