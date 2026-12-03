# windows_python.ps1: the Python engines, installed with uv; ci_engines_windows.ps1 dot-sources it (it reads the entry's $B).

function Install-UvTools {
  $env:UV_TOOL_BIN_DIR = $B
  $ok = $true
  foreach ($p in 'ruff==0.17.4', 'pylint==4.1.4', 'mypy==2.4.1', 'vulture==2.16', 'yamllint==1.38.0', 'sqlfluff==4.5.0') {
    Log "uv $p"
    uv tool install --force $p | Out-Host
    if ($LASTEXITCODE -ne 0) { Write-Host "!! $p failed"; $ok = $false }
  }
  $ok
}
