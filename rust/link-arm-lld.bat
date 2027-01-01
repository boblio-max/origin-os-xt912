@echo off
setlocal
for /f "delims=" %%i in ('rustc --print sysroot') do set "SYSROOT=%%i"
"%SYSROOT%\lib\rustlib\x86_64-pc-windows-msvc\bin\rust-lld.exe" -flavor gnu -m armelf_linux_eabi -static -e _start %*
exit /b %ERRORLEVEL%
