@echo off
set "CARGO_HOME=x:\Desktop\doomos\.rust"
set "RUSTUP_HOME=x:\Desktop\doomos\.rustup"
set "PATH=%CARGO_HOME%\bin;%PATH%"

echo Installing GNU nightly toolchain for host build scripts...
rustup toolchain install nightly-x86_64-pc-windows-gnu
rustup component add rust-src --toolchain nightly-x86_64-pc-windows-gnu
rustup default nightly-x86_64-pc-windows-gnu
echo.
echo Done!