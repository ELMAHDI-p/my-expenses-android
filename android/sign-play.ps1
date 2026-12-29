param([Parameter(Mandatory=$true)][string]$Work, [switch]$CreateUploadKey)
$ErrorActionPreference='Stop'
$cache=Join-Path $env:LOCALAPPDATA 'MesDepensesBuild'
$keyDir=Join-Path $cache 'play-signing'
$key=Join-Path $keyDir 'my-expenses-upload.p12'
$secret=Join-Path $keyDir 'password.dpapi'
$dest=Join-Path (Split-Path $PSScriptRoot -Parent) 'Play Store'
$bin="$env:JAVA_HOME\bin"
$bundletool="$cache\bundletool-all-1.18.3.jar"
if ((Get-FileHash $bundletool).Hash -ne 'A099CFA1543F55593BC2ED16A70A7C67FE54B1747BB7301F37FDFD6D91028E29') {throw 'Check bundletool download'}
function Confirm-Result {if ($LASTEXITCODE -ne 0) {throw "Tool failed with exit code $LASTEXITCODE"}}
$bundles=@(Get-ChildItem "$Work\build\outputs\bundle\release\*.aab")
if ($bundles.Count -ne 1) {throw 'Expected exactly one Gradle bundle'}
New-Item -ItemType Directory -Path $dest -Force | Out-Null
if ($CreateUploadKey) {
    if (Test-Path $keyDir) {throw 'Signing directory exists. Use -Play without -CreateUploadKey.'}
    New-Item -ItemType Directory -Path $keyDir | Out-Null
    $rng=[Security.Cryptography.RandomNumberGenerator]::Create()
    $bytes=New-Object byte[] 32
    $rng.GetBytes($bytes)
    $rng.Dispose()
    $password=ConvertTo-SecureString ([Convert]::ToBase64String($bytes)) -AsPlainText -Force
    ConvertFrom-SecureString $password | Set-Content -LiteralPath $secret -Encoding ascii
}
if (!(Test-Path $secret)) {throw 'Missing Windows-protected upload password'}
$password=Get-Content -LiteralPath $secret | ConvertTo-SecureString
try {
    $env:EXPENSES_UPLOAD_PASSWORD=[Net.NetworkCredential]::new('upload',$password).Password
    if ($CreateUploadKey) {
        & "$bin\keytool.exe" -genkeypair -keystore $key -storetype PKCS12 -storepass:env EXPENSES_UPLOAD_PASSWORD -keyalg RSA -keysize 3072 -validity 10000 -alias upload -dname 'CN=My Expenses Upload'
        Confirm-Result
        & "$bin\keytool.exe" -exportcert -rfc -keystore $key -storepass:env EXPENSES_UPLOAD_PASSWORD -alias upload -file "$keyDir\upload-cert.pem"
        Confirm-Result
    }
    $signed="$Work\play-signed.aab"
    & "$bin\jarsigner.exe" -keystore $key -storepass:env EXPENSES_UPLOAD_PASSWORD -signedjar $signed $bundles[0].FullName upload
    Confirm-Result
    & "$bin\jarsigner.exe" '-J-Duser.language=en' -verify -strict -keystore $key -storepass:env EXPENSES_UPLOAD_PASSWORD $signed upload
    Confirm-Result
} finally {
    Remove-Item Env:EXPENSES_UPLOAD_PASSWORD -ErrorAction SilentlyContinue
    $password.Dispose()
}
& "$bin\java.exe" -jar $bundletool validate "--bundle=$signed"
Confirm-Result
Copy-Item -LiteralPath $signed -Destination "$dest\My Expenses.aab" -Force
Get-FileHash "$dest\My Expenses.aab" | Format-List
