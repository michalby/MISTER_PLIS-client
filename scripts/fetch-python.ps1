# Put Python into the app before building it on Windows: python-build-standalone for Windows x64, checked against its
# SHA-256, unpacked into src-tauri\resources\python\x86_64\python\. (On a Mac or Linux: scripts/fetch-python.sh.)
#   powershell -ExecutionPolicy Bypass -File scripts\fetch-python.ps1
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..")

$PyVersion = "3.12.13"
$PyRelease = "20260623"
$Sha = "de3e362376859b060fa8b856c434efa81fcf6d4ede3d6e177c7e2169670cac50"
$File = "cpython-$PyVersion+$PyRelease-x86_64-pc-windows-msvc-install_only_stripped.tar.gz"
$Url = "https://github.com/astral-sh/python-build-standalone/releases/download/$PyRelease/" + $File.Replace("+", "%2B")

New-Item -ItemType Directory -Force -Path "build\python" | Out-Null
$Path = "build\python\$File"
if (-not (Test-Path $Path)) {
  Write-Host "Downloading Python $PyVersion for Windows x64..."
  Invoke-WebRequest -Uri $Url -OutFile "$Path.part"
  Move-Item "$Path.part" $Path
}
if ((Get-FileHash -Algorithm SHA256 $Path).Hash.ToLower() -ne $Sha) {
  Remove-Item $Path
  throw "The download doesn't match its checksum - deleted it; run this again."
}
$Dest = "src-tauri\resources\python\x86_64"
if (Test-Path $Dest) { Remove-Item -Recurse -Force $Dest }
New-Item -ItemType Directory -Force -Path $Dest | Out-Null
tar -xzf $Path -C $Dest   # tar comes with Windows 10 and newer
# Leave out what MISTER PLIS never uses, as on a Mac (fetch-python.sh): no Tk/IDLE windows, no 2to3, no pip of its own
# (venv brings pip from ensurepip).
$Py = "$Dest\python"
foreach ($p in @("tcl", "DLLs\_tkinter.pyd", "DLLs\tcl86t.dll", "DLLs\tk86t.dll", "Lib\idlelib", "Lib\tkinter",
                 "Lib\turtledemo", "Lib\lib2to3", "Lib\turtle.py", "Lib\site-packages\pip")) {
  if (Test-Path "$Py\$p") { Remove-Item -Recurse -Force "$Py\$p" }
}
Get-ChildItem "$Py\Lib\site-packages" -Filter "pip-*.dist-info" | Remove-Item -Recurse -Force
Write-Host "Python for Windows x64 -> $Dest\python"
