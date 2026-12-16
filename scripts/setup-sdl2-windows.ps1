# Downloads the official SDL2 development libraries for Windows (MSVC, x64).
#
# - sdl2/lib: import libraries (.lib), found by the linker through build.rs
# - SDL2.dll, SDL2_mixer.dll and libxmp.dll: copied next to Cargo.toml, where `cargo run` finds them
# - sdl2/licenses: SDL licenses, to ship with the binaries
#
# Nothing is committed: the folder and the DLLs are ignored by git.
# Usage (PowerShell, from anywhere): ./scripts/setup-sdl2-windows.ps1

$ErrorActionPreference = "Stop"

$SdlVersion = "2.32.10"
$SdlSha256 = "af347939395a58b365846aaea27391e69f9ec9d4dd650d6ac40802159b418a6e"
$MixerVersion = "2.8.2"
$MixerSha256 = "13d7def40e7e3400c930c0d45df5b14e70c5ca75817232812f24b6e85577b37b"

$ProjectDir = Split-Path -Parent $PSScriptRoot
$SdlDir = Join-Path $ProjectDir "sdl2"
$LibDir = Join-Path $SdlDir "lib"
$LicenseDir = Join-Path $SdlDir "licenses"
New-Item -ItemType Directory -Force $LibDir, $LicenseDir | Out-Null

# Download an archive, check its SHA-256 and extract it into sdl2/
function Get-SdlArchive([string]$Name, [string]$Url, [string]$Sha256) {
    $zip = Join-Path $SdlDir "$Name.zip"
    Write-Host "Downloading $Url"
    Invoke-WebRequest -Uri $Url -OutFile $zip
    $hash = (Get-FileHash -Algorithm SHA256 $zip).Hash.ToLower()
    if ($hash -ne $Sha256) {
        throw "$Name.zip: unexpected SHA-256 $hash"
    }
    Expand-Archive -Force $zip $SdlDir
    Remove-Item $zip
}

# SDL2
Get-SdlArchive "SDL2" "https://github.com/libsdl-org/SDL/releases/download/release-$SdlVersion/SDL2-devel-$SdlVersion-VC.zip" $SdlSha256
$sdl = Join-Path $SdlDir "SDL2-$SdlVersion"
Copy-Item "$sdl/lib/x64/SDL2.lib" $LibDir
Copy-Item "$sdl/lib/x64/SDL2.dll" $ProjectDir
Copy-Item "$sdl/LICENSE.txt" (Join-Path $LicenseDir "LICENSE.SDL2.txt")

# SDL2_mixer, with libxmp for the XM music
Get-SdlArchive "SDL2_mixer" "https://github.com/libsdl-org/SDL_mixer/releases/download/release-$MixerVersion/SDL2_mixer-devel-$MixerVersion-VC.zip" $MixerSha256
$mixer = Join-Path $SdlDir "SDL2_mixer-$MixerVersion"
Copy-Item "$mixer/lib/x64/SDL2_mixer.lib" $LibDir
Copy-Item "$mixer/lib/x64/SDL2_mixer.dll" $ProjectDir
Copy-Item "$mixer/lib/x64/optional/libxmp.dll" $ProjectDir
Copy-Item "$mixer/LICENSE.txt" (Join-Path $LicenseDir "LICENSE.SDL2_mixer.txt")
Copy-Item "$mixer/lib/x64/optional/LICENSE.xmp.txt" (Join-Path $LicenseDir "LICENSE.libxmp.txt")

Write-Host "SDL2 ready: you can run 'cargo build' / 'cargo run'"
