# compiles MultiBatch-V2 in release mode
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $MyInvocation.MyCommand.Path
Set-Location $root

if (-not (Test-Path "Cargo.toml")) {
    Write-Host "[!] Cargo.toml not found in $root" -ForegroundColor Red
    exit 1
}

# --- check toolchain -------------------------------------------------------
$cargo = Get-Command cargo -ErrorAction SilentlyContinue
if (-not $cargo) {
    Write-Host "[!] Rust toolchain not found. Install it from https://rustup.rs" -ForegroundColor Red
    exit 1
}

# --- warn about Npcap SDK --------------------------------------------------
$wpcap = Join-Path $root "vendor\npcap\x64\wpcap.lib"
$packet = Join-Path $root "vendor\npcap\x64\Packet.lib"
if (-not (Test-Path $wpcap) -or -not (Test-Path $packet)) {
    Write-Host "[!] Npcap SDK libraries not found in vendor\npcap\x64\" -ForegroundColor Yellow
    Write-Host "    Option 15 (STUN IP Puller) needs wpcap.lib and Packet.lib there." -ForegroundColor Yellow
    Write-Host "    Continuing anyway..." -ForegroundColor Yellow
}

# --- clean + build ---------------------------------------------------------
Write-Host "`n> cargo clean" -ForegroundColor Cyan
& cargo clean
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Write-Host "> cargo build --release" -ForegroundColor Cyan
& cargo build --release
if ($LASTEXITCODE -ne 0) {
    Write-Host "`n[!] Build failed." -ForegroundColor Red
    exit $LASTEXITCODE
}

# --- report result ---------------------------------------------------------
$exe = Join-Path $root "target\release\MultiBatch-V2.exe"
if (Test-Path $exe) {
    $size = "{0:N0} KB" -f ((Get-Item $exe).Length / 1KB)
    Write-Host "`n[+] Built: $exe ($size)" -ForegroundColor Green
} else {
    Write-Host "`n[!] Build finished but exe not found at $exe" -ForegroundColor Yellow
    exit 1
}
