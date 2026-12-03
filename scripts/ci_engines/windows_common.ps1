# windows_common.ps1: the helpers every installer uses; ci_engines_windows.ps1 dot-sources it (it reads the entry's $B, $C, $T).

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
