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
- `--selftest BMP` renders a scripted screen to a 24-bit BMP; host and
  device output are byte-identical.

Not ported yet:

- Pinyin IME (Google Pinyin engine + candidate window), startup help page
- Mouse/touch selection & clipboard, font switching, on-screen keyboard
- libst-preload.so handoff message queue
