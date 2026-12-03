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

# Written to the host, so a steps log lines never join the value its function returns.
function Log($m) { Write-Host "== $m" }
# Puts a folder on PATH for this script and for the workflow's later steps.
function AddPath($dir) {
  $env:Path = "$dir;$env:Path"
  if ($env:GITHUB_PATH) { Add-Content -Path $env:GITHUB_PATH -Value $dir -Encoding utf8 }
}
function GhUrl($repo, $tag, $asset) { "https://github.com/$repo/releases/download/$tag/$asset" }
# The download in the cache, fetched once; its path, or $null when the fetch failed.
function Get-Cached($name, $url) {
  $file = Join-Path $C $name
  if ((Test-Path $file) -and (Get-Item $file).Length -gt 0) { return $file }
  try {
    Invoke-WebRequest -Uri $url -OutFile "$file.part" -UseBasicParsing -MaximumRetryCount 3 -ErrorAction Stop
    Move-Item -Force "$file.part" $file -ErrorAction Stop
  } catch { return $null }
  $file
}
# An empty scratch folder for one archive.
function Fresh($dir) {
  if (Test-Path $dir) { Remove-Item -Recurse -Force $dir }
  New-Item -ItemType Directory -Path $dir | Out-Null
  $dir
}
# The zip's files in a fresh scratch folder; that folder, or $null.
function Expand-Release($name, $repo, $tag, $asset) {
  $zip = Get-Cached $name (GhUrl $repo $tag $asset)
  if (-not $zip) { return $null }
  $dir = Fresh (Join-Path $T $name)
  Expand-Archive -Force $zip $dir
  $dir
}
# The first file named $file under $dir, copied into $to (default $B).
function Copy-Found($dir, $file, $to = $B) {
  $f = Get-ChildItem $dir -Recurse -Filter $file | Select-Object -First 1
  if (-not $f) { return $false }
  Copy-Item -Force $f.FullName $to
  $true
}
# A .bat in $B that runs a Java launcher with the JAVA_HOME in effect now, since the tests run cctao with an
# environment that has no JAVA_HOME.
function Wrap-Java($name, $launcher) {
  Set-Content -Path "$B\$name.bat" -Encoding ascii `
    -Value "@echo off`r`nset `"JAVA_HOME=$env:JAVA_HOME`"`r`ncall `"$launcher`" %*"
  $true
}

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
# swiftlint.exe loads sourcekitdInProc.dll at run time, from the Swift toolchain the workflow installs (the version
# SwiftLint's release was built with). The toolchain's and its runtime's DLLs are copied beside swiftlint.exe, since
# Windows looks for a DLL in the program's own folder and the tests run cctao with a PATH that has no toolchain on it.
function Install-SwiftLint {
  $zip = Get-Cached 'swiftlint-0.65.1.zip' (GhUrl 'realm/SwiftLint' '0.65.1' 'SwiftLint.amd64.zip')
  if (-not $zip) { return $false }
  $dir = Fresh "$O\swiftlint"
  Expand-Archive -Force $zip $dir
  $exe = Get-ChildItem $dir -Recurse -Filter 'swiftlint.exe' | Select-Object -First 1
  if (-not $exe) { return $false }
  $swift = Get-Command swift -ErrorAction SilentlyContinue | Select-Object -First 1
  if (-not $swift) { Write-Host 'swiftlint: no Swift toolchain on PATH'; return $false }
  $toolchainBin = Split-Path $swift.Source
  $kit = Get-ChildItem $toolchainBin -Filter 'sourcekitdInProc.dll' | Select-Object -First 1
  if (-not $kit) { Write-Host "swiftlint: no sourcekitdInProc.dll in $toolchainBin"; return $false }
  # <root>\Toolchains\<version>\usr\bin: the runtimes sit under <root>\Runtimes.
  $root = Split-Path (Split-Path (Split-Path (Split-Path $toolchainBin)))
  $core = Get-ChildItem $root -Recurse -Filter 'swiftCore.dll' -ErrorAction SilentlyContinue |
    Where-Object { $_.DirectoryName -match 'Runtimes' } | Select-Object -First 1
  Write-Host "swiftlint: DLLs from $toolchainBin and $($core.DirectoryName)"
  Get-ChildItem $toolchainBin -Filter '*.dll' | Copy-Item -Destination $exe.DirectoryName -Force
  if ($core) { Get-ChildItem $core.DirectoryName -Filter '*.dll' | Copy-Item -Destination $exe.DirectoryName -Force }
  AddPath $exe.DirectoryName
  $true
}
# clang-tidy alone, with lib\clang (its builtin headers) and any DLL beside it, from LLVM's 900 MB archive; the cache
# keeps the extracted pieces, not the archive. Windows' tar is bsdtar, whose patterns match across folders.
function Install-ClangTidy {
  $piece = Join-Path $C 'llvm-23.1.6-clang-tidy.tar'
  if (-not (Test-Path $piece)) {
    $xz = Join-Path $T 'llvm.tar.xz'
    try {
      Invoke-WebRequest -UseBasicParsing -MaximumRetryCount 3 -OutFile $xz `
        -Uri (GhUrl 'llvm/llvm-project' 'llvmorg-23.1.6' 'clang+llvm-23.1.6-x86_64-pc-windows-msvc.tar.xz')
    } catch { return $false }
    $x = Fresh (Join-Path $T 'llvm')
    & $Tar -xf $xz -C $x --strip-components 1 '*/bin/clang-tidy.exe' '*/bin/*.dll' '*/lib/clang/*' | Out-Host
    if ($LASTEXITCODE -ne 0) { return $false }
    Remove-Item -Force $xz
    & $Tar -cf "$piece.part" -C $x . | Out-Host
    if ($LASTEXITCODE -ne 0) { return $false }
    Move-Item -Force "$piece.part" $piece
  }
  $dir = Fresh "$O\llvm"
  & $Tar -xf $piece -C $dir | Out-Host
  if ($LASTEXITCODE -ne 0) { return $false }
  AddPath "$dir\bin"
  $true
}
function Install-Dart {
  $zip = Get-Cached 'dart-3.14.1.zip' `
    'https://storage.googleapis.com/dart-archive/channels/stable/release/3.14.1/sdk/dartsdk-windows-x64-release.zip'
  if (-not $zip) { return $false }
  if (Test-Path "$O\dart-sdk") { Remove-Item -Recurse -Force "$O\dart-sdk" }
  Expand-Archive -Force $zip $O
  AddPath "$O\dart-sdk\bin"
  $true
}
function Install-Pmd {
  $zip = Get-Cached 'pmd-dist-7.29.0-bin.zip' (GhUrl 'pmd/pmd' 'pmd_releases%2F7.29.0' 'pmd-dist-7.29.0-bin.zip')
  if (-not $zip) { return $false }
  if (Test-Path "$O\pmd-bin-7.29.0") { Remove-Item -Recurse -Force "$O\pmd-bin-7.29.0" }
  Expand-Archive -Force $zip $O
  Wrap-Java 'pmd' "$O\pmd-bin-7.29.0\bin\pmd.bat"
}
function Install-Detekt {
  $zip = Get-Cached 'detekt-cli-1.23.8.zip' (GhUrl 'detekt/detekt' 'v1.23.8' 'detekt-cli-1.23.8.zip')
  if (-not $zip) { return $false }
  if (Test-Path "$O\detekt-cli-1.23.8") { Remove-Item -Recurse -Force "$O\detekt-cli-1.23.8" }
  Expand-Archive -Force $zip $O
  Wrap-Java 'detekt' "$O\detekt-cli-1.23.8\bin\detekt-cli.bat"
}
function Install-Rubocop {
  gem install --no-document rubocop -v 1.92.3 | Out-Host
  $LASTEXITCODE -eq 0
}
function Install-Phpstan {
  $f = Get-Cached 'phpstan-2.3.7.phar' (GhUrl 'phpstan/phpstan' '2.3.7' 'phpstan.phar')
  if (-not $f) { return $false }
  Copy-Item -Force $f "$B\phpstan.phar"
  Set-Content -Path "$B\phpstan.bat" -Encoding ascii -Value "@echo off`r`nphp `"%~dp0phpstan.phar`" %*"
  $true
}
# With the packages the engines crate's tests configure the engines with (typescript-eslint, stylelint-config-standard).
function Install-NpmTools {
  npm install -g eslint@10.15.0 stylelint@18.1.0 markdownlint-cli2@0.24.2 typescript@7.0.2 typescript-eslint@8.73.0 `
    stylelint-config-standard@41.1.0 | Out-Host
  if ($LASTEXITCODE -ne 0) { return $false }
  AddPath (npm prefix -g)
  $true
}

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
if (-not (Test-Path "$env:USERPROFILE\.cargo\advisory-db")) { Write-Output 'advisory-db MISSING'; $script:Failed += 'advisory-db' }
if ($script:Failed.Count -eq 0) { exit 0 }
Write-Output "ci_engines: failed or missing: $($script:Failed -join ' ')"
exit 1
