# st-rust (branch `wqx-d2-rust`)

no_std Rust rewrite of the WQX D2 terminal (`st` / st-sdl).

Build:

```sh
make st-rust        # device: static mipsel-unknown-linux-musl, ~164 KB
make st-rust-host   # host test binary
./rust/target/x86_64-unknown-linux-gnu/release/st-rust --selftest /tmp/out.bmp
```

Implemented so far:

- 100x30 grid (8x16 cells) rendered to the 800x480 RGB565 framebuffer
  (/dev/fb0 mmap, dirty-cell rendering + per-row flush), KD_GRAPHICS console
  handoff and restore on exit
- GNU Unifont `.hex` loader (`-f`, `ST_FONT`, `<exe dir>/fonts/unifont.hex`),
  UTF-8 decoder, wide CJK cells, DEC special graphics charset (ESC ( 0)
- VT emulator: cursor movement/erase/insert/delete, scroll regions,
  IL/DL/ICH/DCH/ECH, main/alternate screen (?47/?1047/?1049), save/restore
  cursor, DEC modes (?1/?5/?25/?1000/?2004...), tabs (4), SGR 8/16/256
  colors, bold/reverse/underline, 24-bit truecolor (nearest 256-color),
  DSR 6n/5n, DA, OSC 4 / OSC 10/11 color query replies, OSC ignore
- PTY shell (posix_openpt + fork/exec, TERM=st-256color, TERM winsize
  100x30, HOME/SHELL/LOGNAME/PS1 like the C version), `-e command`, `-o file`
- D2 Keyboard evdev input (US layout, Shift/Ctrl/Alt, Caps, arrows in normal/
  application mode, Home/End/PgUp/PgDn/Ins/Del/F1-F12, Alt+<key> ESC prefix)
- Pinyin IME: links the soft-float libgooglepinyin C++ engine from the C
  build (`.build/d2/libpinyin.a`, 0 FPU/R2 instructions) via `build.rs`;
  Shift tap / Ctrl+Space toggle, Ctrl+. punctuation, candidate window
  (5/page, arrows/Tab/1-5/Space/-=), preedit caret, Enter commits raw
  pinyin, Esc cancels, Ctrl+C/[ disables; needs musl `__assert` shim and a
  soft-float `log()` (musl-cross libm is hard-float)
- Startup help page (F1 toggles, any key closes), same text/colors as C
- `--selftest BMP`, `--selftest-help BMP`, `--selftest-ime BMP` render
  scripted screens to 24-bit BMP; host and device output are byte-identical
- `--pinyin-test` opens the dictionary and prints candidates for "nihao"
  (device: total=62, 0 你好 1 你 2 拟 3 尼 4 呢)

- Font switching (Ctrl+Alt+F): unicode 8x16 (100x30) <-> console 6x11
  (133x43) <-> embedded 6x8 (133x60); dynamic grid resize preserving
  content, PTY winsize update, overlays use the active font
- libst-preload.so handoff: SysV message queue (key from ftok("/tmp/st-sdl",1),
  the same marker file is created by st and used by the rebuilt preload
  library) so an SDL child launched inside the terminal can ask it to
  release the framebuffer and restore it afterwards; LD_PRELOAD is set for
  children
- `--selftest-font BMP` renders the console 6x11 font test page

The GMenuNX "终端" entry now runs `st-rust`; the C `st` binary (rebuilt with
the fixed preload queue path) is kept as a fallback.

Recent fixes:

- OSC buffer 1024 bytes; overlong OSC payloads are swallowed until BEL/ST
  instead of leaking to the screen (systemd OSC 3008 prompt context, OSC 7)
- OSC/Str terminator bytes (BEL, ESC \\) are consumed, not printed (no stray
  backslash before shell prompts)
- Software key auto-repeat (250 ms delay / 33 ms interval; d2kbd has none)
- Outer tty (launcher/GMenuNX VT) put in raw mode with ISIG/IEXTEN cleared,
  restored on exit (Ctrl+C/Z only reach the PTY child)
- xterm modifier parameter fixed (Ctrl+Left sends ESC[1;5D, Alt+Left 1;3D);
  st-256color terminfo on the device extended with kLFT5/kRFT5/... for vim

Not ported yet:

- Mouse/touch selection (copy only; the C version's paste is TODO too),
  on-screen keyboard (physical D2 keyboard is used)
