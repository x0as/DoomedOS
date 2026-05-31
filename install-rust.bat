@echo off
set "CARGO_HOME=x:\Desktop\doomos\.rust"
set "RUSTUP_HOME=x:\Desktop\doomos\.rustup"
echo Installing Rust to x: drive...
echo CARGO_HOME=%CARGO_HOME%
echo RUSTUP_HOME=%RUSTUP_HOME%
"%TEMP%\rustup-init.exe" -y --default-toolchain none --no-update-default-toolchain
echo.
echo Done. Run this batch file's environment or set these env vars before using cargo.