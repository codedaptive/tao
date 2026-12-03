# ci_engines_windows.ps1: installs the engines Code Chi Tao's suite runs, at the versions 0.5.0 was accepted with
# (docs/reference/ENGINES.md), on a GitHub Windows (x64) runner, in user scope. Programs and wrappers go into
# %USERPROFILE%\.local\bin, big trees into %USERPROFILE%\.local\opt; each folder a program runs from is appended to
# $env:GITHUB_PATH, so the steps after this one find it. Downloads are kept in %USERPROFILE%\.cache\tao-engines and not
# fetched again when present, so the workflow can cache them. The runtimes (node, go, java, ruby, php, uv, rustup's
# clippy) come from the workflow. Each step logs and the next runs when one fails; the summary prints each engine's
# path and version, or MISSING. Exit 0 when every engine is there, 1 when one is not. Periphery is macOS only.
$ErrorActionPreference = 'Continue'
$ProgressPreference = 'SilentlyContinue'
$B = "$env:USERPROFILE\.local\bin"
$O = "$env:USERPROFILE\.local\opt"
$C = "$env:USERPROFILE\.cache\tao-engines"
$T = Join-Path $env:RUNNER_TEMP 'tao-engines'
$CargoBin = "$env:USERPROFILE\.cargo\bin"
# Windows' own tar (bsdtar), which reads .xz; Git's GNU tar takes a drive letter for a remote host.
$Tar = "$env:SystemRoot\System32\tar.exe"
New-Item -ItemType Directory -Force -Path $B, $O, $C, $T, $CargoBin | Out-Null
$script:Failed = @()

# The installers, one file per engine family, dot-sourced at script scope so they read the folders above; the helpers
# first, since every installer calls them.
. (Join-Path $PSScriptRoot 'ci_engines\windows_common.ps1')
. (Join-Path $PSScriptRoot 'ci_engines\windows_python.ps1')
. (Join-Path $PSScriptRoot 'ci_engines\windows_releases.ps1')
. (Join-Path $PSScriptRoot 'ci_engines\windows_swift.ps1')
. (Join-Path $PSScriptRoot 'ci_engines\windows_llvm.ps1')
. (Join-Path $PSScriptRoot 'ci_engines\windows_runtimes.ps1')

AddPath $CargoBin
AddPath $B
$steps = 'UvTools', 'AstGrep', 'CargoAudit', 'Gitleaks', 'Hadolint', 'Vale', 'Shellcheck', 'Actionlint', 'GolangciLint',
  'SwiftLint', 'ClangTidy', 'Dart', 'Pmd', 'Detekt', 'Rubocop', 'Phpstan', 'NpmTools'
foreach ($s in $steps) {
  Log $s
  $ok = & "Install-$s"
  if (-not $ok) { Write-Output "!! $s failed"; $script:Failed += $s }
}

Log 'SUMMARY'
$engines = 'cargo-clippy', 'ruff', 'pylint', 'mypy', 'vulture', 'yamllint', 'sqlfluff', 'ast-grep', 'cargo-audit',
  'gitleaks', 'hadolint', 'vale', 'shellcheck', 'actionlint', 'golangci-lint', 'swiftlint', 'clang-tidy', 'dart', 'pmd',
  'detekt', 'rubocop', 'phpstan', 'eslint', 'stylelint', 'markdownlint-cli2'
foreach ($t in $engines + 'git', 'cargo', 'go', 'node', 'java', 'ruby', 'php') {
  $c = Get-Command $t -ErrorAction SilentlyContinue | Select-Object -First 1
  if (-not $c) { Write-Output "$t`tMISSING"; $script:Failed += $t; continue }
  $arg = if ($t -eq 'go') { 'version' } else { '--version' }
  $v = (& $c.Source $arg 2>&1 | Out-String) -split "`n" | Where-Object { $_ -match '\d+\.\d+' } | Select-Object -First 1
  Write-Output "$t`t$($c.Source)`t$v"
}
# The tests read the fetched database through TAO_TEST_ADVISORY_DB (SPEC-platforms, The home folder).
$adb = "$env:USERPROFILE\.cargo\advisory-db"
if (Test-Path $adb) {
  if ($env:GITHUB_ENV) { Add-Content -Path $env:GITHUB_ENV -Value "TAO_TEST_ADVISORY_DB=$adb" -Encoding utf8 }
} else { Write-Output 'advisory-db MISSING'; $script:Failed += 'advisory-db' }
if ($script:Failed.Count -eq 0) { exit 0 }
Write-Output "ci_engines: failed or missing: $($script:Failed -join ' ')"
exit 1
