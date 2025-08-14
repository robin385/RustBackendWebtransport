Param(
    [string]$OutDir
)

if (-not $OutDir) {
    $OutDir = Join-Path (Split-Path -Parent $PSScriptRoot) "certs/dev"
}

New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
$cnf = Join-Path $OutDir "openssl.cnf"
@"
[ req ]
default_bits       = 2048
prompt             = no
default_md         = sha256
req_extensions     = v3_req
distinguished_name = dn

[ dn ]
CN = localhost

[ v3_req ]
subjectAltName = @alt_names

[ alt_names ]
DNS.1 = localhost
IP.1  = 127.0.0.1
"@ | Set-Content -Encoding ascii $cnf

Write-Host "Generating dev key and cert in $OutDir"
& openssl genrsa -out (Join-Path $OutDir 'key.pem') 2048
& openssl req -new -key (Join-Path $OutDir 'key.pem') -out (Join-Path $OutDir 'csr.pem') -config $cnf
& openssl x509 -req -in (Join-Path $OutDir 'csr.pem') -signkey (Join-Path $OutDir 'key.pem') -out (Join-Path $OutDir 'cert.pem') -days 365 -extfile $cnf -extensions v3_req
Remove-Item (Join-Path $OutDir 'csr.pem') -Force
Write-Host "Wrote: cert.pem and key.pem in $OutDir"

