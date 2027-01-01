param([switch]$Play, [switch]$CreateUploadKey, [switch]$Offline)
$ErrorActionPreference='Stop'
$project=$PSScriptRoot
$cache=Join-Path $env:LOCALAPPDATA 'MesDepensesBuild'
$ndk=if ($env:ANDROID_NDK_HOME) {$env:ANDROID_NDK_HOME} else {"$cache\android-ndk-r28c"}
$toolchain="$ndk\toolchains\llvm\prebuilt\windows-x86_64\bin"
if(Test-Path "$cache\cargo\bin\cargo.exe") {
  $env:RUSTUP_HOME="$cache\rustup"
  $env:CARGO_HOME="$cache\cargo"
  $env:Path="$cache\cargo\bin;$env:Path"
}
$env:CARGO_TARGET_DIR="$cache\target"
function Assert-Success {if ($LASTEXITCODE -ne 0) {throw "Command failed with exit code $LASTEXITCODE"}}
$targets=@{
    'aarch64-linux-android'='arm64-v8a'
    'armv7-linux-androideabi'='armeabi-v7a'
    'x86_64-linux-android'='x86_64'
}
foreach ($target in $targets.Keys) {
    $triple=$target.Replace('armv7-','armv7a-')
    $key='CARGO_TARGET_'+$target.ToUpper().Replace('-','_')+'_LINKER'
    Set-Item "Env:$key" "$toolchain\${triple}24-clang.cmd"
}
# Keep local paths out of Rust diagnostics embedded in the shipped libraries.
# Cargo's encoded form keeps paths containing spaces together as one argument.
$env:CARGO_ENCODED_RUSTFLAGS=@(
    '-C','link-arg=-Wl,-z,max-page-size=16384',
    "--remap-path-prefix=$env:USERPROFILE=/build",
    "--remap-path-prefix=$env:CARGO_HOME=/cargo",
    "--remap-path-prefix=$project=/app"
) -join [char]31
$env:MY_EXPENSES_STORE_BUILD=if($Play){'yes'}else{'no'}
cargo build --manifest-path "$project\Cargo.toml" --locked --release --target aarch64-linux-android --target armv7-linux-androideabi --target x86_64-linux-android
Assert-Success

$jdk=if($env:JAVA_HOME){$env:JAVA_HOME}else{(Get-ChildItem $cache -Directory -Filter 'jdk-17*' | Select-Object -First 1).FullName}
$env:JAVA_HOME=$jdk
if(!$env:ANDROID_HOME){$env:ANDROID_HOME="$cache\sdk"}
$tools="$env:ANDROID_HOME\build-tools\36.0.0"
$env:GRADLE_USER_HOME="$cache\gradle-home"
$gradle=if(Test-Path "$cache\gradle-8.11.1\bin\gradle.bat"){"$cache\gradle-8.11.1\bin\gradle.bat"}else{"gradle.bat"}
$work="$cache\rust-app"
$base=Split-Path $project -Parent
New-Item -Force -ItemType Directory -Path "$work\classes" | Out-Null
rustc --edition=2021 "$project\activity.rs" -o "$work\activity.exe"
Assert-Success
& "$work\activity.exe" "$work\classes"
Assert-Success
& "$jdk\bin\jar.exe" cf "$work\activity.jar" -C "$work\classes" app/myexpenses/MainActivity.class -C "$work\classes" app/myexpenses/UpdateJob.class -C "$work\classes" app/myexpenses/BalanceWidget.class -C "$work\classes" app/myexpenses/ExpenseTile.class -C "$work\classes" app/myexpenses/Unlock.class -C "$work\classes" app/myexpenses/BillAlarm.class
Assert-Success
Copy-Item -LiteralPath "$project\AndroidManifest.xml","$project\build.gradle","$project\settings.gradle","$project\gradle.properties" -Destination $work -Force
if ($Play) {
    # Only the sideloaded APK requests installation of updates.
    $manifest=Join-Path $work 'AndroidManifest.xml'
    $xml=[IO.File]::ReadAllText($manifest)
    [IO.File]::WriteAllText($manifest,$xml.Replace('<uses-permission android:name="android.permission.REQUEST_INSTALL_PACKAGES"/>',''))
}
foreach($folder in @("res","assets")){
    Copy-Item -LiteralPath "$project\$folder" -Destination $work -Recurse -Force
}
foreach($target in $targets.Keys){
    $arch=$targets[$target]
    New-Item -ItemType Directory -Path "$work\jniLibs\$arch" -Force | Out-Null
    Copy-Item -LiteralPath "$env:CARGO_TARGET_DIR\$target\release\libexpenses.so" -Destination "$work\jniLibs\$arch" -Force
}
$gradleArgs=@('-p',$work,'--max-workers=2')
if ($Offline) { $gradleArgs+='--offline' }
if ($Play) {
    & $gradle @gradleArgs bundleRelease
    Assert-Success
    & "$project\sign-play.ps1" -Work $work -CreateUploadKey:$CreateUploadKey
    return
}
& $gradle @gradleArgs assembleRelease
Assert-Success
$keyStore=$env:EXPENSES_KEYSTORE
$signer="$tools\lib\apksigner.jar"
$unsigned=(Get-ChildItem "$work\build\outputs\apk\release\*-unsigned.apk" | Select-Object -First 1).FullName
if (!$keyStore) {
    Write-Host "Unsigned release APK built at $unsigned"
    Write-Host 'To sign locally set EXPENSES_KEYSTORE to your private keystore path and rerun.'
    return
}
if(!(Test-Path -LiteralPath $keyStore -PathType Leaf)){throw 'Signing keystore not found.'}
# apksigner prompts for passwords locally. Never pass credentials on the command line.
& "$jdk\bin\java.exe" -jar $signer sign --ks $keyStore --v4-signing-enabled false --out "$work\signed.apk" $unsigned
Assert-Success
& "$jdk\bin\java.exe" -jar $signer verify --verbose --print-certs "$work\signed.apk"
Assert-Success
& "$tools\zipalign.exe" -c -P 16 4 "$work\signed.apk"
Assert-Success
Copy-Item -LiteralPath "$work\signed.apk" -Destination "$base\My Expenses.apk" -Force
Write-Host "Verified $base\My Expenses.apk"
