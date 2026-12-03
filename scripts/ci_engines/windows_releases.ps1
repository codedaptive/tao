# windows_releases.ps1: the engines shipped as one GitHub release file; ci_engines_windows.ps1 dot-sources it (it reads the entry's $B, $CargoBin).

function Install-AstGrep {
  $d = Expand-Release 'ast-grep-0.51.1.zip' 'ast-grep/ast-grep' '0.51.1' 'app-x86_64-pc-windows-msvc.zip'
  $d -and (Copy-Found $d 'ast-grep.exe') -and (Copy-Found $d 'sg.exe')
}
function Install-CargoAudit {
  $d = Expand-Release 'cargo-audit-0.23.0.zip' 'rustsec/rustsec' 'cargo-audit%2Fv0.23.0' `
    'cargo-audit-x86_64-pc-windows-msvc-v0.23.0.zip'
  if (-not ($d -and (Copy-Found $d 'cargo-audit.exe' $CargoBin))) { return $false }
  cargo audit update-db | Out-Host
  $LASTEXITCODE -eq 0
}
function Install-Gitleaks {
  $d = Expand-Release 'gitleaks-8.30.1.zip' 'gitleaks/gitleaks' 'v8.30.1' 'gitleaks_8.30.1_windows_x64.zip'
  $d -and (Copy-Found $d 'gitleaks.exe')
}
function Install-Hadolint {
  $f = Get-Cached 'hadolint-2.15.1.exe' (GhUrl 'hadolint/hadolint' 'v2.15.1' 'hadolint-windows-x86_64.exe')
  if (-not $f) { return $false }
  Copy-Item -Force $f "$B\hadolint.exe"
  $true
}
function Install-Vale {
  $d = Expand-Release 'vale-3.28.1.zip' 'errata-ai/vale' 'v3.28.1' 'vale_3.28.1_Windows_64-bit.zip'
  $d -and (Copy-Found $d 'vale.exe')
}
function Install-Shellcheck {
  $d = Expand-Release 'shellcheck-0.11.0.zip' 'koalaman/shellcheck' 'v0.11.0' 'shellcheck-v0.11.0.zip'
  $d -and (Copy-Found $d 'shellcheck.exe')
}
function Install-Actionlint {
  $d = Expand-Release 'actionlint-1.7.12.zip' 'rhysd/actionlint' 'v1.7.12' 'actionlint_1.7.12_windows_amd64.zip'
  $d -and (Copy-Found $d 'actionlint.exe')
}
function Install-GolangciLint {
  $d = Expand-Release 'golangci-lint-2.15.0.zip' 'golangci/golangci-lint' 'v2.15.0' 'golangci-lint-2.15.0-windows-amd64.zip'
  $d -and (Copy-Found $d 'golangci-lint.exe')
}
