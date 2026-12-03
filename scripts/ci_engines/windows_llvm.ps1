# windows_llvm.ps1: clang-tidy from LLVM's release; ci_engines_windows.ps1 dot-sources it (it reads the entry's $O, $C, $T, $Tar).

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
