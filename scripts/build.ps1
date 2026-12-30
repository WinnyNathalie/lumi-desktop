$ErrorActionPreference = 'Stop'
Push-Location (Split-Path $PSScriptRoot)
try {
  function Invoke-LumiCargo {
    & cargo @args
    if ($LASTEXITCODE -ne 0) { throw "cargo $args gagal" }
  }
  Invoke-LumiCargo fmt --check
  Invoke-LumiCargo test --locked
  Invoke-LumiCargo clippy --locked --all-targets -- -D warnings
  Invoke-LumiCargo build --release --locked --target x86_64-pc-windows-msvc
  New-Item -ItemType Directory -Force dist | Out-Null
  Copy-Item target/x86_64-pc-windows-msvc/release/lumi.exe dist/Lumi.exe
  Copy-Item README.md,THIRD-PARTY.txt dist/
  Compress-Archive -Force -Path dist/Lumi.exe,dist/README.md,dist/THIRD-PARTY.txt -DestinationPath Lumi-Windows-x64.zip
  Get-FileHash dist/Lumi.exe
} finally {Pop-Location}
