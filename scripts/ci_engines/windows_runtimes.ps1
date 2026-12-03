# windows_runtimes.ps1: Dart and the engines that run on Java, Ruby, PHP or node; ci_engines_windows.ps1 dot-sources it (it reads the entry's $B, $O).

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
