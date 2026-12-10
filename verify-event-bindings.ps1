<#
    .SYNOPSIS
    Builds and runs the event bindings' tests - C, C++, Java and Python -
    against the runtime's built library.

    .DESCRIPTION
    Each binding of xmip_operate.h section 11 (ADR-0065) has one test that
    proves a program subscribing names no Party of its own: the subscriber
    is the account the process runs as, resolved through the Parties of the
    node serving in it (ADR-0019, amendment 2026-11-11), and no node serves
    in a test's process, so subscribe and listen are refused XMIP_E_AUTH
    with the sentence; publish through xmip_event_publish_v1, the policy and
    who is unheard cross. C's example runs too, and says the refusal where
    no node serves. C and C++ build
    with the compiler Rust's toolchain already requires (prerequisite.toml,
    linker): the MSVC build tools' cl.exe on Windows, cc and c++ elsewhere.
    Java builds with the JDK's javac (--release 27, where FFM is final),
    Python 3.15 runs with python. Build output goes to build/, which git
    ignores; each test audits into a fresh folder under the system's
    temporary directory, removed afterwards, never the operating system's
    log. Exit 0 when every test that ran passed.

    Every language but Rust is optional for Xmip itself (the owner,
    2026-10-20: *every language except Rust is optional*), so each tool is
    an optional prerequisite (prerequisite.toml): a binding whose tool is
    absent here, or older than its floor, is SKIPPED and said so in words —
    "SKIPPED: Java not installed; the Java Event binding is not verified" —
    and fails nothing.

    .PARAMETER Library
    The runtime's library, xmip_core_operate. Defaults to
    XMIP_RUNTIME_LIBRARY, then to the estate's build of
    module/core/operation/operate, whichever of release and debug was built
    last.

    .PARAMETER Language
    Which bindings to test; all four by default.

    .EXAMPLE
    ./verify-event-bindings.ps1 -Language C, Python
#>
using namespace System.Collections.Generic

[CmdletBinding()]
param(
    [Parameter()]
    [string] $Library = $env:XMIP_RUNTIME_LIBRARY,

    [Parameter()]
    [ValidateSet('C', 'Cpp', 'Java', 'Python')]
    [string[]] $Language = @('C', 'Cpp', 'Java', 'Python')
)

Set-StrictMode -Version 3.0
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true

$script:XmipCompilerEnvironment = $null

function Find-XmipRuntimeLibrary {
    [CmdletBinding()]
    [OutputType([string])]
    param()

    # The library the estate's landing built, named by XMIP_RUNTIME_LIBRARY
    # (Build-XmipLandingLibrary): where it is, is the estate's one rule, read
    # there and nowhere here.
    if ($env:XMIP_RUNTIME_LIBRARY -and (Test-Path -LiteralPath $env:XMIP_RUNTIME_LIBRARY)) {
        return $env:XMIP_RUNTIME_LIBRARY
    }
    return ''
}

function Get-XmipCompilerEnvironment {
    <#
        .SYNOPSIS
        The environment cl.exe compiles in, read once from the MSVC build
        tools Rust's msvc target links with; empty when they are absent.

        .DESCRIPTION
        vswhere.exe, at the path the Visual Studio Installer documents, names
        the newest installation with the C and C++ tools for this machine;
        its VsDevCmd.bat sets PATH, INCLUDE and LIB for its tools and Windows
        SDK, without which cl.exe finds no header. VsDevCmd calls vswhere by
        name, so its folder goes on the path VsDevCmd runs with.
    #>
    [CmdletBinding()]
    [OutputType([hashtable])]
    param()

    if ($null -ne $script:XmipCompilerEnvironment) {
        return $script:XmipCompilerEnvironment
    }
    # No installation and a failed VsDevCmd are answers: the tools are absent.
    $PSNativeCommandUseErrorActionPreference = $false
    $script:XmipCompilerEnvironment = @{}
    [string] $installer =
    Join-Path -Path ${env:ProgramFiles(x86)} -ChildPath 'Microsoft Visual Studio', 'Installer'
    [bool] $arm = [System.Runtime.InteropServices.RuntimeInformation]::OSArchitecture -eq 'Arm64'
    [string] $arch = $arm ? 'arm64' : 'amd64'
    [string[]] $find = @('-latest', '-products', '*', '-property', 'installationPath', '-requires',
        "Microsoft.VisualStudio.Component.VC.Tools.$($arm ? 'ARM64' : 'x86.x64')")
    [string] $install = ''
    if (Test-Path -LiteralPath (Join-Path -Path $installer -ChildPath 'vswhere.exe')) {
        $install = & (Join-Path -Path $installer -ChildPath 'vswhere.exe') @find
    }
    if ($install) {
        [string] $devcmd =
        "`"$(Join-Path -Path $install -ChildPath 'Common7', 'Tools', 'VsDevCmd.bat')`" -no_logo"
        [string] $setup = "$devcmd -arch=$arch -host_arch=$arch >nul && set"
        foreach ($line in (& cmd.exe /d /c "set `"PATH=$installer;%PATH%`" && $setup")) {
            if ($LASTEXITCODE -eq 0 -and $line -match '^([^=]+)=(.*)$') {
                $script:XmipCompilerEnvironment[$Matches[1]] = $Matches[2]
            }
        }
    }
    return $script:XmipCompilerEnvironment
}

function Invoke-XmipCompiler {
    <#
        .SYNOPSIS
        Compiles one C or C++ source into a program with the compiler Rust
        requires, cl.exe on Windows, cc and c++ elsewhere: the binding's
        standard, optimized, every warning in its own code an error.

        .DESCRIPTION
        The binding's standard is C23 and C++23. cl takes C23 as
        /std:clatest, in the part of it the C binding keeps to, and C++23 as
        /std:c++23 from MSVC Build Tools 14.52; cc takes C23 as -std=c2x,
        the spelling GCC 13 and every later GCC and Clang accept.
        /W4 is cl's -Wall -Wextra, /external:W0 leaves the system headers'
        warnings out as cc does; C++ needs /EHsc, and _CRT_SECURE_NO_WARNINGS
        keeps the standard getenv from being an error.
    #>
    [CmdletBinding()]
    param(
        [Parameter(Mandatory)]
        [ValidateSet('C', 'Cpp')]
        [string] $Name,

        [Parameter(Mandatory)]
        [string] $Source,

        [Parameter(Mandatory)]
        [string] $Directory,

        [Parameter()]
        [string[]] $Include = @()
    )

    # The compiler's exit code is the verdict the caller reads.
    $PSNativeCommandUseErrorActionPreference = $false
    [bool] $c = $Name -eq 'C'
    [string] $output = Join-Path -Path $Directory -ChildPath (Split-Path -Path $Source -LeafBase)
    [string] $option = $IsWindows ? '/I' : '-I'
    [string[]] $paths = @('include') + $Include | ForEach-Object { $option, $_ }
    if (-not $IsWindows) {
        [string[]] $flags = @('-O2', '-Wall', '-Wextra', '-Werror', '-pthread')
        [string] $standard = $c ? '-std=c2x' : '-std=c++23'
        [string] $compiler = $c ? 'cc' : 'c++'
        & $compiler $standard @flags @paths $Source '-o' $output
        return
    }
    [string[]] $flags = @('/nologo', '/O2', '/W4', '/WX', '/external:anglebrackets',
        '/external:W0', '/D_CRT_SECURE_NO_WARNINGS')
    [string[]] $dialect = $c ? @('/std:clatest') : @('/std:c++23', '/EHsc')
    [hashtable] $environment = Get-XmipCompilerEnvironment
    [hashtable] $saved = @{}
    foreach ($key in $environment.Keys) {
        $saved[$key] = [Environment]::GetEnvironmentVariable($key)
        [Environment]::SetEnvironmentVariable($key, $environment[$key])
    }
    try {
        & cl.exe @flags @dialect @paths $Source "/Fo$output.obj" "/Fe$output.exe"
    }
    finally {
        foreach ($key in $saved.Keys) { [Environment]::SetEnvironmentVariable($key, $saved[$key]) }
    }
}

function Get-XmipBindingAbsence {
    <#
        .SYNOPSIS
        Why a binding's tool is not here, in words; empty when it is.
    #>
    [CmdletBinding()]
    [OutputType([string])]
    param(
        [Parameter(Mandatory)]
        [ValidateSet('C', 'Cpp', 'Java', 'Python')]
        [string] $Name,

        [Parameter(Mandatory)]
        [AllowEmptyString()]
        [string] $Javac
    )

    # A tool's version and exit code are the answer read here, never a failure.
    $PSNativeCommandUseErrorActionPreference = $false
    switch ($Name) {
        { $_ -in 'C', 'Cpp' } {
            [string] $compiler = ($Name -eq 'C') ? 'cc' : 'c++'
            if ($IsWindows -and (Get-XmipCompilerEnvironment).Count -eq 0) {
                return 'the MSVC build tools not installed (prerequisite.toml, linker)'
            }
            if (-not ($IsWindows -or (Get-Command -Name $compiler -ErrorAction Ignore))) {
                return "$compiler not installed"
            }
        }
        'Java' {
            if (-not (Get-Command -Name $Javac -ErrorAction Ignore)) {
                return 'Java not installed'
            }
            [string] $said = "$(& $Javac -version 2>&1)"
            if ($said -notmatch '(\d+)' -or [int] $Matches[1] -lt 27) {
                return "Java 27 not installed ($said found)"
            }
        }
        'Python' {
            if (-not (Get-Command -Name 'python' -ErrorAction Ignore)) {
                return 'Python not installed'
            }
            $null = & python -c 'import sys; sys.exit(sys.version_info < (3, 15))' 2>&1
            if ($LASTEXITCODE -ne 0) {
                return "Python 3.15 not installed ($(& python --version 2>&1) found)"
            }
        }
    }
    return ''
}

function Invoke-XmipBindingTest {
    [CmdletBinding()]
    [OutputType([bool])]
    param(
        [Parameter(Mandatory)]
        [string] $Name,

        [Parameter(Mandatory)]
        [scriptblock] $Build,

        [Parameter(Mandatory)]
        [scriptblock] $Run
    )

    # Each build's and run's exit code is the verdict, read here; the blocks
    # run in this scope's children and see the same preference.
    $PSNativeCommandUseErrorActionPreference = $false
    Write-Host -Object "== $Name"
    & $Build 2>&1 | ForEach-Object { Write-Host -Object $_ }
    if ($LASTEXITCODE -ne 0) {
        Write-Host -Object "FAILED. $Name did not build."
        return $false
    }
    # A fresh, empty folder for this binding's audit records.
    [string] $audit = (New-TemporaryDirectory).FullName
    try {
        [System.Diagnostics.Stopwatch] $clock = [System.Diagnostics.Stopwatch]::StartNew()
        & $Run $audit | ForEach-Object { Write-Host -Object $_ }
        [int] $code = $LASTEXITCODE
        Write-Host -Object "   ($Name ran in $($clock.ElapsedMilliseconds) ms)"
    }
    finally {
        Remove-Item -LiteralPath $audit -Recurse -Force -ErrorAction Ignore
    }
    if ($code -ne 0) {
        Write-Host -Object "FAILED. $Name exited $code."
        return $false
    }
    Write-Host -Object "OK. $Name"
    return $true
}

if ([string]::IsNullOrWhiteSpace($Library)) {
    $Library = Find-XmipRuntimeLibrary
}
if ([string]::IsNullOrWhiteSpace($Library) -or -not (Test-Path -LiteralPath $Library)) {
    Write-Host -Object 'FAILED. No runtime library; set XMIP_RUNTIME_LIBRARY or pass -Library.'
    exit 2
}
$Library = (Resolve-Path -LiteralPath $Library).Path
Write-Host -Object "   runtime library: $Library"

Set-Location -LiteralPath $PSScriptRoot
[string] $include = Join-Path -Path $PSScriptRoot -ChildPath 'include'
[string] $build = Join-Path -Path $PSScriptRoot -ChildPath 'build'
[string] $exe = $IsWindows ? '.exe' : ''
[List[string]] $failed = [List[string]]::new()

[string] $bin = ''
if ($env:JAVA_HOME -and (Test-Path -LiteralPath $env:JAVA_HOME)) {
    $bin = Join-Path -Path $env:JAVA_HOME -ChildPath 'bin'
}
[string] $javac = $bin ? (Join-Path -Path $bin -ChildPath 'javac') : 'javac'
[string] $java = $bin ? (Join-Path -Path $bin -ChildPath 'java') : 'java'

# A binding whose tool is absent is said and left out; it fails nothing.
[hashtable] $spoken = @{ C = 'C'; Cpp = 'C++'; Java = 'Java'; Python = 'Python' }
[string[]] $absent = @(
    foreach ($name in $Language) {
        [string] $why = Get-XmipBindingAbsence -Name $name -Javac $javac
        if ($why) {
            Write-Host -Object "SKIPPED: $why; the $($spoken[$name]) Event binding is not verified"
            $name
        }
    }
)
[string[]] $present = @($Language | Where-Object { $_ -notin $absent })

if ($present -contains 'C') {
    [string] $out = Join-Path -Path $build -ChildPath 'c'
    [bool] $ok = Invoke-XmipBindingTest -Name 'C' -Build {
        $null = New-Item -ItemType Directory -Force -Path $out
        foreach ($program in 'xmip_event_test', 'xmip_event_example') {
            Invoke-XmipCompiler -Name C -Source "c/$program.c" -Directory $out -Include 'c'
            if ($LASTEXITCODE -ne 0) {
                break
            }
        }
    } -Run {
        param($audit)
        & (Join-Path -Path $out -ChildPath "xmip_event_example$exe") $Library $audit
        if ($LASTEXITCODE -eq 0) {
            & (Join-Path -Path $out -ChildPath "xmip_event_test$exe") $Library $audit
        }
    }
    if (-not $ok) {
        $failed.Add('C')
    }
}

if ($present -contains 'Cpp') {
    [string] $out = Join-Path -Path $build -ChildPath 'cpp'
    [bool] $ok = Invoke-XmipBindingTest -Name 'Cpp' -Build {
        $null = New-Item -ItemType Directory -Force -Path $out
        Invoke-XmipCompiler -Name Cpp -Source 'cpp/xmip_event_test.cpp' -Directory $out
    } -Run {
        param($audit)
        & (Join-Path -Path $out -ChildPath "xmip_event_test$exe") $Library $audit
    }
    if (-not $ok) {
        $failed.Add('Cpp')
    }
}

if ($present -contains 'Java') {
    [string] $out = Join-Path -Path $build -ChildPath 'java'
    [bool] $ok = Invoke-XmipBindingTest -Name 'Java' -Build {
        Remove-Item -LiteralPath $out -Recurse -Force -ErrorAction Ignore
        [string[]] $sources = @(Get-ChildItem -LiteralPath java -Recurse -Filter '*.java' |
                ForEach-Object -MemberName FullName)
        # Every restricted method is the binding's purpose, and the run grants
        # it by --enable-native-access, so that one lint is off.
        & $javac --release 27 '-Xlint:all,-restricted' -Werror -d $out @sources
    } -Run {
        param($audit)
        & $java --enable-native-access=ALL-UNNAMED -cp $out se.xmip.event.EventBindingTest $Library $audit $include
    }
    if (-not $ok) {
        $failed.Add('Java')
    }
}

if ($present -contains 'Python') {
    [bool] $ok = Invoke-XmipBindingTest -Name 'Python' -Build {
        & python -c 'import sys; sys.exit(sys.version_info < (3, 15))'
    } -Run {
        param($audit)
        $env:XMIP_RUNTIME_LIBRARY = $Library
        $env:XMIP_EVENT_AUDIT_DIRECTORY = $audit
        $env:PYTHONDONTWRITEBYTECODE = '1'
        Push-Location -LiteralPath (Join-Path -Path $PSScriptRoot -ChildPath 'python')
        try {
            & python -m unittest -v test_xmip_event 2>&1
        }
        finally {
            Pop-Location
        }
    }
    if (-not $ok) {
        $failed.Add('Python')
    }
}

if ($failed.Count -gt 0) {
    Write-Host -Object "FAILED. $($failed -join ', ')"
    exit 1
}
if ($present.Count -eq 0) {
    Write-Host -Object 'OK. No binding verified here: every tool is absent, as said above.'
    exit 0
}
Write-Host -Object "OK. $($present -join ', ')"
exit 0
