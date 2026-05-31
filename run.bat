@echo off
setlocal
set "CARGO_HOME=x:\Desktop\doomos\.rust"
set "RUSTUP_HOME=x:\Desktop\doomos\.rustup"
set "CARGO=x:\Desktop\doomos\.rust\bin\cargo.exe"
set "QEMU=C:\Program Files\qemu\qemu-system-x86_64.exe"
set "LIMINE=X:\Desktop\doomos\limine-binary\limine-binary"
set "XORRISO=X:\msys64\usr\bin\xorriso.exe"

set "PATH=C:\WINDOWS\system32;C:\WINDOWS"

call "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvarsall.bat" amd64
if %errorlevel% neq 0 (
    echo WARNING: vcvarsall.bat failed, build may fail.
)

set "PATH=%CARGO_HOME%\bin;%PATH%"

cd /d x:\Desktop\doomos

echo.
echo [DoomedOS] Building kernel...
"%CARGO%" +nightly build
if %errorlevel% neq 0 (
    echo BUILD FAILED!
    pause
    exit /b 1
)
echo Build OK.

echo.
echo [DoomedOS] Creating bootable ISO with Limine...
if exist isodir rmdir /s /q isodir
if exist doomos.iso del /f doomos.iso 2>nul

mkdir isodir\boot
mkdir isodir\boot\limine
copy target\x86_64-unknown-none\debug\doomos isodir\boot\doomos.bin
copy limine.conf isodir\limine.conf
copy "%LIMINE%\limine-bios-cd.bin" isodir\boot\limine-bios-cd.bin
copy "%LIMINE%\limine-bios.sys" isodir\boot\limine-bios.sys

echo Creating ISO...
"%XORRISO%" -as mkisofs -R -r -J -b boot/limine-bios-cd.bin -no-emul-boot -boot-load-size 4 -boot-info-table --protective-msdos-label isodir -o doomos.iso
if %errorlevel% neq 0 (
    echo ISO CREATION FAILED!
    pause
    exit /b 1
)

echo.
echo [DoomedOS] ISO created. Launching QEMU...
"%QEMU%" -cdrom doomos.iso -serial stdio -m 128M