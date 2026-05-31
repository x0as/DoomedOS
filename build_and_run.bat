@echo off
set "CARGO_HOME=x:\Desktop\doomos\.rust"
set "RUSTUP_HOME=x:\Desktop\doomos\.rustup"
set "PATH=%CARGO_HOME%\bin;X:\msys64\usr\bin;%PATH%"
set "QEMU=C:\Program Files\qemu"
set "LIMINE=X:\Desktop\doomos\limine-binary\limine-binary"

call "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvarsall.bat" amd64 >nul 2>&1

echo [DoomedOS] Building kernel...
cd /d x:\Desktop\doomos
cargo +nightly build 2>&1
if %errorlevel% neq 0 (
    echo BUILD FAILED!
    pause
    exit /b 1
)

echo.
echo Creating bootable ISO with Limine...
if exist isodir rmdir /s /q isodir
if exist doomos.iso del /f doomos.iso 2>nul

mkdir isodir\boot
mkdir isodir\boot\limine
copy target\x86_64-unknown-none\debug\doomos isodir\boot\doomos.bin >nul
copy limine.conf isodir\limine.conf >nul
copy "%LIMINE%\limine-bios-cd.bin" isodir\boot\limine-bios-cd.bin >nul
copy "%LIMINE%\limine-bios.sys" isodir\limine-bios.sys >nul

xorriso -as mkisofs -R -r -J -b boot/limine-bios-cd.bin -no-emul-boot -boot-load-size 4 -boot-info-table --protective-msdos-label isodir -o doomos.iso 2>&1

echo.
echo Launching QEMU...
"%QEMU%\qemu-system-x86_64.exe" -cdrom doomos.iso -serial stdio -m 128M