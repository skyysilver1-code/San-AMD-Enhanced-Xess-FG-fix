# Run from a Windows x64 Developer PowerShell with the C++ and Windows SDK tools.
$ErrorActionPreference = 'Stop'
Push-Location $PSScriptRoot
try {
    $env:LARP_BUILD = "san-1.5.4-framewarp-test1"
    if ($env:GITHUB_SHA) { $env:LARP_COMMIT = $env:GITHUB_SHA }
    cargo build --locked --release -p larp
    if ($LASTEXITCODE -ne 0) { throw "Rust build failed" }
    $stage = "target\frame-warp"
    New-Item -Force -ItemType Directory -Path "$stage\bin\shader-replace" | Out-Null
$fw = "C:\Windows\Microsoft.NET\Framework64\v4.0.30319"
$csc = "$fw\csc.exe"
$wpf = "$fw\WPF"
& $csc /nologo /target:winexe /platform:x64 /optimize+ /warnaserror /utf8output `
  /win32icon:"launcher\app.ico" `
  /out:"$stage\SanLauncher.exe" `
  /r:System.dll /r:System.Core.dll /r:"$fw\System.Drawing.dll" /r:System.Windows.Forms.dll `
  /r:System.IO.Compression.dll /r:System.IO.Compression.FileSystem.dll /r:System.Web.Extensions.dll `
  /r:"$wpf\WindowsBase.dll" /r:"$wpf\PresentationCore.dll" /r:"$wpf\PresentationFramework.dll" /r:System.Xaml.dll `
  "launcher\SanLauncher.cs"
if ($LASTEXITCODE -ne 0) { throw "csc.exe failed with exit code $LASTEXITCODE" }

Copy-Item "target\release\larp.exe" "$stage\bin\larp.exe" -Force
Copy-Item "target\shader-replace\*" "$stage\bin\shader-replace\" -Recurse -Force

    Write-Host "Built update files in $stage. Use with a matching San installation."
} finally {
    Pop-Location
}
