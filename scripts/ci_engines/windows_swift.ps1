# windows_swift.ps1: SwiftLint and the Swift DLLs it loads; ci_engines_windows.ps1 dot-sources it (it reads the entry's $O).

# swiftlint.exe loads sourcekitdInProc.dll at run time, from the Swift toolchain the workflow installs (the version
# SwiftLint's release was built with). The toolchain's and its runtime's DLLs are copied beside swiftlint.exe, since
# Windows looks for a DLL in the program's own folder and the SwiftLint tests run cctao with a PATH that has no
# toolchain on it (only the swift-package tests put the toolchain there: SwiftInstall::find, swift_install_find.rs).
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
