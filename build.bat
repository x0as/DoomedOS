@echo off
set "CARGO_HOME=x:\Desktop\doomos\.rust"
set "RUSTUP_HOME=x:\Desktop\doomos\.rustup"
set "PATH=%CARGO_HOME%\bin;%PATH%"

REM Set up MSVC build environment
call "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvarsall.bat" amd64
if %errorlevel% neq 0 (
    echo ERROR: Could not find MSVC Build Tools!
    echo Please install Visual Studio 2022 Build Tools.
    exit /b 1
)

echo [DoomOS Build Script]
echo.

if "%1"=="" goto :build
if "%1"=="install" goto :install
if "%1"=="run" goto :run
if "%1"=="clean" goto :clean
goto :build

:install
echo Installing nightly toolchain and components...
rustup toolchain install nightly
rustup component add rust-src --toolchain nightly
rustup component add llvm-tools-preview --toolchain nightly
echo.
echo Done! Toolchain installed.
goto :eof

:build
echo Building kernel...
cd /d x:\Desktop\doomos
cargo +nightly build 2>&1
goto :eof

:run
echo Building ISO and launching QEMU...
cd /d x:\Desktop\doomos
call :build
if %errorlevel% neq 0 (
    echo Build failed!
    goto :eof
)
if not exist isodir mkdir isodir\boot\grub
copy target\x86_64-unknown-none\debug\doomos isodir\boot\doomos.bin
copy grub.cfg isodir\boot\grub\grub.cfg
grub-mkrescue -o doomos.iso isodir 2>&1
if %errorlevel% neq 0 (
    echo ISO creation failed! Make sure grub-mkrescue and xorriso are installed.
    goto :eof
)
echo ISO created. Launching QEMU...
qemu-system-x86_64 -cdrom doomos.iso -serial stdio -m 128M
goto :eof

:clean
cargo +nightly clean
if exist isodir rmdir /s /q isodir
if exist doomos.iso del doomos.iso
echo Cleaned.
goto :eof