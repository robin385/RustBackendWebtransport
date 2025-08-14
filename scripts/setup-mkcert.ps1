Param(
    [string]$Hosts = "127.0.0.1,localhost",
    [string]$OutDir
)

if (-not $OutDir) {
    $OutDir = Join-Path (Split-Path -Parent $PSScriptRoot) "certs\mkcert"
}

New-Item -ItemType Directory -Force -Path $OutDir | Out-Null

function Ensure-MkcertInstalled {
    if (Get-Command mkcert -ErrorAction SilentlyContinue) { return }
    if (Get-Command choco -ErrorAction SilentlyContinue) {
        Write-Host "mkcert not found; installing with Chocolatey..." -ForegroundColor Yellow
        choco install mkcert -y | Out-Null
    } else {
        Write-Error "mkcert not found. Install it (e.g., 'choco install mkcert -y') and rerun."
        exit 1
    }
}

Ensure-MkcertInstalled

Write-Host "Installing mkcert local CA (if not already installed)..." -ForegroundColor Cyan
& mkcert -install | Out-Null

$hostList = $Hosts.Split(',') | ForEach-Object { $_.Trim() } | Where-Object { $_ }
if ($hostList.Count -eq 0) { $hostList = @('127.0.0.1','localhost') }

$certPath = Join-Path $OutDir 'dev.pem'
$keyPath  = Join-Path $OutDir 'dev-key.pem'

Write-Host "Generating certificate for: $($hostList -join ', ')" -ForegroundColor Cyan
& mkcert -key-file $keyPath -cert-file $certPath @hostList | Out-Null

Write-Host "Wrote cert: $certPath" -ForegroundColor Green
Write-Host "Wrote key : $keyPath" -ForegroundColor Green

Write-Host "";
Write-Host "To run the WebTransport server with these certs:" -ForegroundColor Cyan
$cmd = '$env:WT_CERT="{0}"; $env:WT_KEY="{1}"; $env:WT_ADDR="127.0.0.1:4433"; cargo run --features webtransport' -f $certPath, $keyPath
Write-Host $cmd
