# Builds swell.exe, signs it, and writes swell.update, which tells running copies about it. Publishes nothing.
# Both files go into one GitHub release named v<version>. Running copies accept only what this certificate signed.
# notes.md is the text for the release, from CHANGELOG.md.
param([string]$To = "$PSScriptRoot\..\target\ship")
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [Text.UTF8Encoding]::new($false) # what node prints
$here = (Resolve-Path "$PSScriptRoot\..").Path
Set-Location $here

# The certificate whose public key is in the program.
$key = [Convert]::ToBase64String([IO.File]::ReadAllBytes("$here\assets\update.key"))
function Get-Rsa($cert) { [Security.Cryptography.X509Certificates.RSACertificateExtensions]::GetRSAPrivateKey($cert) }
$cert = Get-ChildItem Cert:\CurrentUser\My -CodeSigningCert | Where-Object {
    $rsa = Get-Rsa $_
    $rsa -is [Security.Cryptography.RSACng] -and [Convert]::ToBase64String($rsa.Key.Export('RSAPUBLICBLOB')) -eq $key
} | Select-Object -First 1
if (-not $cert) { throw 'The signing certificate is not on this computer. Import its backup first.' }

# The changelog is the text of the release and a page of the website. Nothing is built while it lacks this version.
$version = [regex]::Match([IO.File]::ReadAllText("$here\Cargo.toml"), '(?m)^version = "(.+?)"').Groups[1].Value
node tools\changelog.mjs --check
if ($LASTEXITCODE) { throw 'The changelog page is not up to date.' }
$notes = (node tools\changelog.mjs --notes $version) -join "`n"
if ($LASTEXITCODE) { throw "Write a part for $version in CHANGELOG.md first." }

# No folder names of this computer in the program.
# As --config, because RUSTFLAGS would switch off what .cargo\config.toml asks for.
$names = "target.x86_64-pc-windows-msvc.rustflags=['--remap-path-prefix=$here=swell','--remap-path-prefix=$env:USERPROFILE=home']"
cargo build --release --locked --target-dir target\rel --config $names
if ($LASTEXITCODE) { throw 'The build failed.' }
New-Item -ItemType Directory -Force $To | Out-Null
Copy-Item target\rel\release\swell.exe "$To\swell.exe" -Force

$tool = (Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\signtool.exe" | Sort-Object FullName | Select-Object -Last 1).FullName
& $tool sign /q /sha1 $cert.Thumbprint /fd SHA256 /tr http://timestamp.digicert.com /td SHA256 /d Swell /du https://swell.bohuvuj.com "$To\swell.exe"
if ($LASTEXITCODE) { throw 'Signing failed.' }

$sum = (Get-FileHash "$To\swell.exe" -Algorithm SHA256).Hash.ToLower()
# The program shows what is new before it updates. Versions before 0.2.4 read only 4096 bytes, signature included.
$said = "swell $version`nsize $((Get-Item "$To\swell.exe").Length)`nsha256 $sum`n"
$utf8 = [Text.UTF8Encoding]::new($false)
foreach ($line in (node tools\changelog.mjs --signed $version)) {
    if ($utf8.GetByteCount("$said$line`n") + 1100 -gt 4096) { Write-Warning "Too long for swell.update, left out from: $line"; break }
    $said += "$line`n"
}
$sign = (Get-Rsa $cert).SignData($utf8.GetBytes($said), 'SHA256', [Security.Cryptography.RSASignaturePadding]::Pkcs1)
[IO.File]::WriteAllText("$To\swell.update", "${said}sign $(-join ($sign | ForEach-Object { $_.ToString('x2') }))`n", $utf8)
[IO.File]::WriteAllText("$To\notes.md", "$notes`n`nSHA-256 of ``swell.exe``: ``$sum```n")
"Swell $version, SHA-256 $sum, signed by $($cert.Subject)"
