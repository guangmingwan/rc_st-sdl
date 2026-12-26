/*
 * st-rust: no_std Rust rewrite of the WQX D2 terminal (st-sdl).
 *
 * Terminal emulator + 800x480 RGB565 framebuffer backend + D2 Keyboard
 * evdev input + PTY shell, using GNU Unifont (.hex) like the C version.
 * Branch wqx-d2-rust.
 */

#![no_std]
#![no_main]

use core::panic::PanicInfo;
use core::ptr;
use libc::{c_char, c_int, c_uint, c_void};

const MAX_COLS: usize = 133;
const MAX_ROWS: usize = 60;
const FB_W: usize = 800;
const FB_H: usize = 480;

/* Font kinds (same order as C font.h). */
const FONT_EMBEDDED: u8 = 0;
const FONT_CONSOLE: u8 = 1;
const FONT_UNICODE: u8 = 2;

mod tables;

/* Glyph mode bits (same as C). */
const ATTR_REVERSE: u16 = 1;
const ATTR_UNDERLINE: u16 = 2;
const ATTR_BOLD: u16 = 4;
const ATTR_GFX: u16 = 8;
const ATTR_ITALIC: u16 = 16;
const ATTR_BLINK: u16 = 32;
const ATTR_WIDE: u16 = 64;
const ATTR_WDUMMY: u16 = 128;

const DEFAULT_FG: u16 = 7;
const DEFAULT_BG: u16 = 0;
const DEFAULT_CS: u16 = 256;
const DEFAULT_UCS: u16 = 257;

const TABSPACES: usize = 4;
const REPEAT_DELAY_MS: i64 = 250;
const REPEAT_INTERVAL_MS: i64 = 33;

const FBIOGET_VSCREENINFO: u32 = 0x4600;
const FBIOGET_FSCREENINFO: u32 = 0x4602;
const KDSETMODE: u32 = 0x4B3A;
const KD_TEXT: u32 = 0;
const KD_GRAPHICS: u32 = 1;

const EV_KEY: u16 = 1;

/* Linux key codes (linux/input-event-codes.h). */
const KEY_ESC: u16 = 1;
const KEY_1: u16 = 2;
const KEY_2: u16 = 3;
const KEY_3: u16 = 4;
const KEY_4: u16 = 5;
const KEY_5: u16 = 6;
const KEY_6: u16 = 7;
const KEY_7: u16 = 8;
const KEY_8: u16 = 9;
const KEY_9: u16 = 10;
const KEY_0: u16 = 11;
const KEY_MINUS: u16 = 12;
const KEY_EQUAL: u16 = 13;
const KEY_BACKSPACE: u16 = 14;
const KEY_TAB: u16 = 15;
const KEY_Q: u16 = 16;
const KEY_W: u16 = 17;
const KEY_E: u16 = 18;
const KEY_R: u16 = 19;
const KEY_T: u16 = 20;
const KEY_Y: u16 = 21;
const KEY_U: u16 = 22;
const KEY_I: u16 = 23;
const KEY_O: u16 = 24;
const KEY_P: u16 = 25;
const KEY_LEFTBRACE: u16 = 26;
const KEY_RIGHTBRACE: u16 = 27;
const KEY_ENTER: u16 = 28;
const KEY_LEFTCTRL: u16 = 29;
const KEY_A: u16 = 30;
const KEY_S: u16 = 31;
const KEY_D: u16 = 32;
const KEY_F: u16 = 33;
const KEY_G: u16 = 34;
const KEY_H: u16 = 35;
const KEY_J: u16 = 36;
const KEY_K: u16 = 37;
const KEY_L: u16 = 38;
const KEY_SEMICOLON: u16 = 39;
const KEY_APOSTROPHE: u16 = 40;
const KEY_GRAVE: u16 = 41;
const KEY_LEFTSHIFT: u16 = 42;
const KEY_BACKSLASH: u16 = 43;
const KEY_Z: u16 = 44;
const KEY_X: u16 = 45;
const KEY_C: u16 = 46;
const KEY_V: u16 = 47;
const KEY_B: u16 = 48;
const KEY_N: u16 = 49;
const KEY_M: u16 = 50;
const KEY_COMMA: u16 = 51;
const KEY_DOT: u16 = 52;
const KEY_SLASH: u16 = 53;
const KEY_RIGHTSHIFT: u16 = 54;
const KEY_KPASTERISK: u16 = 55;
const KEY_LEFTALT: u16 = 56;
const KEY_SPACE: u16 = 57;
const KEY_CAPSLOCK: u16 = 58;
const KEY_F1: u16 = 59;
const KEY_F2: u16 = 60;
const KEY_F3: u16 = 61;
const KEY_F4: u16 = 62;
const KEY_F5: u16 = 63;
const KEY_F6: u16 = 64;
const KEY_F7: u16 = 65;
const KEY_F8: u16 = 66;
const KEY_F9: u16 = 67;
const KEY_F10: u16 = 68;
const KEY_NUMLOCK: u16 = 69;
const KEY_KP7: u16 = 71;
const KEY_KP8: u16 = 72;
const KEY_KP9: u16 = 73;
const KEY_KPMINUS: u16 = 74;
const KEY_KP4: u16 = 75;
const KEY_KP5: u16 = 76;
const KEY_KP6: u16 = 77;
const KEY_KPPLUS: u16 = 78;
const KEY_KP1: u16 = 79;
const KEY_KP2: u16 = 80;
const KEY_KP3: u16 = 81;
const KEY_KP0: u16 = 82;
const KEY_KPDOT: u16 = 83;
const KEY_F11: u16 = 87;
const KEY_F12: u16 = 88;
const KEY_KPENTER: u16 = 96;
const KEY_RIGHTCTRL: u16 = 97;
const KEY_KPSLASH: u16 = 98;
const KEY_RIGHTALT: u16 = 100;
const KEY_HOME: u16 = 102;
const KEY_UP: u16 = 103;
const KEY_PAGEUP: u16 = 104;
const KEY_LEFT: u16 = 105;
const KEY_RIGHT: u16 = 106;
const KEY_END: u16 = 107;
const KEY_DOWN: u16 = 108;
const KEY_PAGEDOWN: u16 = 109;
const KEY_INSERT: u16 = 110;
const KEY_DELETE: u16 = 111;

/* ------------------------------------------------------------------ */
/* Cells / statics                                                     */
/* ------------------------------------------------------------------ */

#[repr(C)]
#[derive(Copy, Clone)]
struct Cell {
    ch: u32,
    mode: u16,
    fg: u16,
    bg: u16,
}

const BLANK: Cell = Cell {
    ch: 0x20,
    mode: 0,
    fg: DEFAULT_FG,
    bg: DEFAULT_BG,
};

static mut MAIN: [[Cell; MAX_COLS]; MAX_ROWS] = [[BLANK; MAX_COLS]; MAX_ROWS];
static mut ALT: [[Cell; MAX_COLS]; MAX_ROWS] = [[BLANK; MAX_COLS]; MAX_ROWS];
static mut DIRTY: [[bool; MAX_COLS]; MAX_ROWS] = [[false; MAX_COLS]; MAX_ROWS];
static mut CANVAS: [u16; FB_W * FB_H] = [0; FB_W * FB_H];
static mut PAL565: [u16; 258] = [0; 258];

struct Font {
    bmp: *mut u8,   /* 65536 * 32 bytes */
    width: *mut u8, /* 8 or 16 (or 0 missing) */
}
static mut FONT: Font = Font {
    bmp: ptr::null_mut(),
    width: ptr::null_mut(),
};

/* ------------------------------------------------------------------ */
/* State                                                               */
/* ------------------------------------------------------------------ */

#[repr(C)]
#[derive(Copy, Clone)]
struct FbBitfield {
    offset: u32,
    length: u32,
    msb_right: u32,
}

#[repr(C)]
#[derive(Copy, Clone)]
struct FbVar {
    xres: u32,
    yres: u32,
    xres_virtual: u32,
    yres_virtual: u32,
    xoffset: u32,
    yoffset: u32,
    bits_per_pixel: u32,
    grayscale: u32,
    red: FbBitfield,
    green: FbBitfield,
    blue: FbBitfield,
    transp: FbBitfield,
    nonstd: u32,
    activate: u32,
    height: u32,
    width: u32,
    accel_flags: u32,
    pixclock: u32,
    left_margin: u32,
    right_margin: u32,
    upper_margin: u32,
    lower_margin: u32,
    hsync_len: u32,
    vsync_len: u32,
    sync: u32,
    vmode: u32,
    rotate: u32,
    reserved: [u32; 5],
}

#[repr(C)]
#[derive(Copy, Clone)]
struct FbFix {
    id: [u8; 16],
    smem_start: libc::c_ulong,
    smem_len: u32,
    typ: u32,
    type_aux: u32,
    visual: u32,
    xpanstep: u16,
    ypanstep: u16,
    ywrapstep: u16,
    line_length: u32,
    mmio_start: libc::c_ulong,
    mmio_len: u32,
    accel: u32,
    reserved: [u16; 3],
}

#[repr(C)]
#[derive(Copy, Clone)]
struct InputEvent {
    sec: u32,
    usec: u32,
    typ: u16,
    code: u16,
    value: i32,
}

#[repr(C)]
#[derive(Copy, Clone)]
struct Attr {
    fg: u16,
    bg: u16,
    mode: u16,
}

impl Attr {
    const fn new() -> Self {
        Attr {
            fg: DEFAULT_FG,
            bg: DEFAULT_BG,
            mode: 0,
        }
    }
}

#[derive(Copy, Clone, PartialEq, Eq)]
enum EscState {
    Ground,
    Esc,
    EscSkip,
    Csi,
    Osc,
    OscEsc,
    Str,
    StrEsc,
}

struct State {
    cx: i32,
    cy: i32,
    attr: Attr,
    saved: (i32, i32, Attr),
    alt_saved: (i32, i32, Attr),
    top: i32,
    bot: i32,
    wrapnext: bool,
    cursor_hidden: bool,
    alt_active: bool,
    modes: u32,
    tabs: [bool; MAX_COLS],
    font: u8,
    cols: usize,
    rows: usize,
    cell_w: usize,
    cell_h: usize,

    esc: EscState,
    csi_priv: u8,
    csi_args: [i32; 16],
    csi_narg: usize,
    csi_cur: i32,
    csi_has: bool,
    csi_inter: bool,
    gfx_charset: bool,
    osc_buf: [u8; 1024],
    osc_len: usize,
    utf8: [u8; 4],
    utf8_len: usize,
    last_ch: u32,

    /* rendered cursor tracking */
    last_cur_x: i32,
    last_cur_y: i32,
    last_cur_valid: bool,

    /* fb */
    fb_fd: c_int,
    fb_mem: *mut u8,
    fb_size: usize,
    fb_line: usize,
    fb_origin_x: usize,
    fb_origin_y: usize,
    fb_bpp: i32,
    console_tty_fd: c_int,
    tty_fd: c_int,
    tio_saved: bool,
    tio_old: libc::termios,

    /* io */
    cmdfd: c_int,
    input_fd: c_int,
    iofd: c_int,
    child: i32,
    qid: c_int,

    /* IME / help overlay */
    ime_ok: bool,
    ime_enabled: bool,
    ime_error: bool,
    ime_punct: bool,
    ime_quote: bool,
    ime_squote: bool,
    ime_input: [u8; 40],
    ime_len: usize,
    ime_caret: usize,
    ime_total: usize,
    ime_page: i32,
    ime_selected: i32,
    ime_visible: i32,
    ime_preedit: [u8; 160],
    ime_cands: [[u8; 160]; 5],
    show_help: bool,
    phys_shifts: u8,
    phys_shift_used: bool,
    ov_valid: bool,
    ov_x: i32,
    ov_y: i32,
    ov_w: i32,
    ov_h: i32,

    /* key auto-repeat (d2kbd does not emit EV_KEY repeats) */
    held_code: u16,
    held_next_ms: i64,

    /* modifiers */
    shift_l: bool,
    shift_r: bool,
    ctrl_l: bool,
    ctrl_r: bool,
    alt_l: bool,
    alt_r: bool,
    caps: bool,
    numlock: bool,
}

static mut ST_PTR: *mut State = ptr::null_mut();
static mut QUIT: bool = false;
static mut CHILD_GONE: bool = false;

unsafe fn st() -> &'static mut State {
    &mut *ST_PTR
}

fn ncols() -> usize {
    unsafe { st().cols }
}
fn nrows() -> usize {
    unsafe { st().rows }
}
fn cell_w() -> usize {
    unsafe { st().cell_w }
}
fn cell_h() -> usize {
    unsafe { st().cell_h }
}

fn font_cw(font: u8) -> usize {
    match font {
        FONT_UNICODE => 8,
        _ => 6,
    }
}
fn font_ch(font: u8) -> usize {
    match font {
        FONT_UNICODE => 16,
        FONT_CONSOLE => 11,
        _ => 8,
    }
}
fn font_line_h(font: u8) -> i32 {
    font_ch(font) as i32
}

unsafe fn copy_grid_flat(
    src: *mut Cell,
    dst: *mut Cell,
    tmp: *mut Cell,
    old_cols: usize,
    old_rows: usize,
    new_cols: usize,
    new_rows: usize,
    slide: usize,
) {
    for i in 0..(MAX_COLS * MAX_ROWS) {
        *tmp.add(i) = BLANK;
    }
    let avail = old_rows.saturating_sub(slide);
    let cr = avail.min(new_rows);
    let cc = old_cols.min(new_cols);
    for y in 0..cr {
        for x in 0..cc {
            *tmp.add(y * MAX_COLS + x) = *src.add((slide + y) * MAX_COLS + x);
        }
    }
    for i in 0..(MAX_COLS * MAX_ROWS) {
        *dst.add(i) = *tmp.add(i);
    }
}

unsafe fn tty_set_winsize() {
    let s = st();
    if s.cmdfd >= 0 {
        let ws = libc::winsize {
            ws_row: s.rows as u16,
            ws_col: s.cols as u16,
            ws_xpixel: (s.cols * s.cell_w).min(65535) as u16,
            ws_ypixel: (s.rows * s.cell_h).min(65535) as u16,
        };
        libc::ioctl(s.cmdfd, libc::TIOCSWINSZ, &ws);
    }
}

unsafe fn resize_grid(new_cols: usize, new_rows: usize, new_font: u8) {
    let s = st();
    let old_cols = s.cols;
    let old_rows = s.rows;
    let mut slide = 0usize;
    if s.cy >= new_rows as i32 {
        slide = (s.cy - new_rows as i32 + 1) as usize;
    }
    let cells = MAX_COLS * MAX_ROWS;
    let tmp = libc::malloc(cells * core::mem::size_of::<Cell>()) as *mut Cell;
    if !tmp.is_null() {
        copy_grid_flat(
            ptr::addr_of_mut!(MAIN) as *mut Cell,
            ptr::addr_of_mut!(MAIN) as *mut Cell,
            tmp,
            old_cols,
            old_rows,
            new_cols,
            new_rows,
            slide,
        );
        copy_grid_flat(
            ptr::addr_of_mut!(ALT) as *mut Cell,
            ptr::addr_of_mut!(ALT) as *mut Cell,
            tmp,
            old_cols,
            old_rows,
            new_cols,
            new_rows,
            slide,
        );
        libc::free(tmp as *mut c_void);
    }
    if slide > 0 {
        s.cy -= slide as i32;
    }
    if s.cy >= new_rows as i32 {
        s.cy = new_rows as i32 - 1;
    }
    if s.cy < 0 {
        s.cy = 0;
    }
    if s.cx >= new_cols as i32 {
        s.cx = new_cols as i32 - 1;
    }
    if s.cx < 0 {
        s.cx = 0;
    }
    s.cols = new_cols;
    s.rows = new_rows;
    s.font = new_font;
    s.cell_w = font_cw(new_font);
    s.cell_h = font_ch(new_font);
    s.top = 0;
    s.bot = new_rows as i32 - 1;
    s.wrapnext = false;
    tabs_init(s);
    s.ov_valid = false;
    s.last_cur_valid = false;
    mark_all();
}

fn set_font(new_font: u8) {
    unsafe {
        let s = st();
        let mut f = new_font;
        if f == FONT_UNICODE && (ptr::addr_of!(FONT) as *const Font).read().bmp.is_null() {
            f = FONT_CONSOLE;
        }
        let nw = FB_W / font_cw(f);
        let nh = FB_H / font_ch(f);
        resize_grid(nw, nh, f);
        tty_set_winsize();
        ptr::write_bytes(ptr::addr_of_mut!(CANVAS) as *mut u16, 0, FB_W * FB_H);
        fb_fill_black();
        render_all();
    }
}

fn toggle_font() {
    unsafe {
        let f = st().font;
        let unicode_ok = !(ptr::addr_of!(FONT) as *const Font).read().bmp.is_null();
        let nf = match f {
            FONT_UNICODE => FONT_CONSOLE,
            FONT_CONSOLE => FONT_EMBEDDED,
            _ => {
                if unicode_ok {
                    FONT_UNICODE
                } else {
                    FONT_CONSOLE
                }
            }
        };
        set_font(nf);
    }
}

const MODE_WRAP: u32 = 1;
const MODE_INSERT: u32 = 2;
const MODE_APPKEYPAD: u32 = 4;
const MODE_ALTSREEN_DUMMY: u32 = 8;
const MODE_CRLF: u32 = 16;
const MODE_MOUSE: u32 = 32 | 64;
const MODE_REVERSE: u32 = 128;
const MODE_BRACKETED: u32 = 512;

impl State {
    fn new() -> Self {
        let mut s: State = unsafe { core::mem::zeroed() };
        s.attr = Attr::new();
        s.saved = (0, 0, Attr::new());
        s.alt_saved = (0, 0, Attr::new());
        s.font = FONT_UNICODE;
        s.cols = 100;
        s.rows = 30;
        s.cell_w = 8;
        s.cell_h = 16;
        s.fb_fd = -1;
        s.console_tty_fd = -1;
        s.tty_fd = -1;
        s.cmdfd = -1;
        s.input_fd = -1;
        s.iofd = -1;
        s.qid = -1;
        s.last_cur_valid = false;
        s.ime_punct = true;
        s.show_help = true;
        s
    }
}

fn tty_save() {
    let s = unsafe { st() };
    if s.tio_saved {
        return;
    }
    let mut fd = -1;
    if unsafe { libc::isatty(0) } != 0 {
        fd = 0;
    } else {
        for path in [b"/dev/tty\0".as_slice(), b"/dev/tty1\0".as_slice()] {
            let f = unsafe {
                libc::open(
                    path.as_ptr() as *const c_char,
                    libc::O_RDWR | libc::O_NOCTTY,
                )
            };
            if f >= 0 {
                fd = f;
                break;
            }
        }
    }
    if fd >= 0 {
        unsafe {
            if libc::tcgetattr(fd, &mut s.tio_old) == 0 {
                s.tty_fd = fd;
                s.tio_saved = true;
            } else if fd != 0 {
                libc::close(fd);
            }
        }
    }
}

/* Put the outer tty (the launcher/GMenuNX VT) in raw mode with ISIG/IEXTEN
 * off: physical Ctrl+C/Z/\ must only reach the PTY child, never signal the
 * outer boot shell. Restored on exit. */
fn tty_raw() {
    let s = unsafe { st() };
    if !s.tio_saved {
        tty_save();
    }
    if !s.tio_saved || s.tty_fd < 0 {
        return;
    }
    let mut t = unsafe { s.tio_old };
    t.c_lflag &= !((libc::ICANON | libc::ECHO | libc::ISIG | libc::IEXTEN) as libc::tcflag_t);
    t.c_iflag &= !((libc::IXON | libc::ICRNL) as libc::tcflag_t);
    t.c_cc[libc::VMIN as usize] = 0;
    t.c_cc[libc::VTIME as usize] = 0;
    unsafe {
        libc::tcsetattr(s.tty_fd, libc::TCSANOW, &t);
    }
}

fn tty_restore() {
    let s = unsafe { st() };
    if s.tio_saved && s.tty_fd >= 0 {
        unsafe {
            libc::tcsetattr(s.tty_fd, libc::TCSANOW, &s.tio_old);
        }
    }
    unsafe {
        if s.tty_fd > 2 {
            libc::close(s.tty_fd);
        }
        s.tty_fd = -1;
        s.tio_saved = false;
    }
}

fn now_ms() -> i64 {
    let mut ts: libc::timespec = unsafe { core::mem::zeroed() };
    if unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut ts) } == 0 {
        ts.tv_sec as i64 * 1000 + ts.tv_nsec as i64 / 1_000_000
    } else {
        let mut tv: libc::timeval = unsafe { core::mem::zeroed() };
        unsafe {
            libc::gettimeofday(&mut tv, ptr::null_mut());
        }
        tv.tv_sec as i64 * 1000 + tv.tv_usec as i64 / 1000
    }
}

fn write_fd(fd: c_int, s: &[u8]) {
    let mut off = 0usize;
    while off < s.len() {
        let n = unsafe {
            libc::write(
                fd,
                s[off..].as_ptr() as *const c_void,
                s.len() - off,
            )
        };
        if n <= 0 {
            break;
        }
        off += n as usize;
    }
}

/* ------------------------------------------------------------------ */
/* Unicode width / palette / font                                      */
/* ------------------------------------------------------------------ */

fn unicode_width(u: u32) -> usize {
    if u >= 0x1100
        && (u <= 0x115f
            || u == 0x2329
            || u == 0x232a
            || (u >= 0x2e80 && u <= 0xa4cf && u != 0x303f)
            || (u >= 0xac00 && u <= 0xd7a3)
            || (u >= 0xf900 && u <= 0xfaff)
            || (u >= 0xfe10 && u <= 0xfe19)
            || (u >= 0xfe30 && u <= 0xfe6f)
            || (u >= 0xff01 && u <= 0xff60)
            || (u >= 0xffe0 && u <= 0xffe6)
            || (u >= 0x1f300 && u <= 0x1faff)
            || (u >= 0x20000 && u <= 0x3fffd))
    {
        2
    } else {
        1
    }
}

fn rgb565(r: u32, g: u32, b: u32) -> u16 {
    (((r >> 3) & 0x1f) << 11 | ((g >> 2) & 0x3f) << 5 | ((b >> 3) & 0x1f)) as u16
}

fn init_colormap() {
    unsafe {
        let pal = ptr::addr_of_mut!(PAL565) as *mut u16;
        let base: [u16; 16] = [
            rgb565(0, 0, 0),
            rgb565(128, 0, 0),
            rgb565(0, 128, 0),
            rgb565(128, 128, 0),
            rgb565(0, 0, 128),
            rgb565(128, 0, 128),
            rgb565(0, 128, 128),
            rgb565(192, 192, 192),
            rgb565(128, 128, 128),
            rgb565(255, 0, 0),
            rgb565(0, 255, 0),
            rgb565(255, 255, 0),
            rgb565(0, 0, 255),
            rgb565(255, 0, 255),
            rgb565(0, 255, 255),
            rgb565(255, 255, 255),
        ];
        for i in 0..16 {
            *pal.add(i) = base[i];
        }
        let mut idx = 16usize;
        for r in 0..6u32 {
            for g in 0..6u32 {
                for b in 0..6u32 {
                    let rr = if r == 0 { 0 } else { 0x37 + 0x28 * r };
                    let gg = if g == 0 { 0 } else { 0x37 + 0x28 * g };
                    let bb = if b == 0 { 0 } else { 0x37 + 0x28 * b };
                    *pal.add(idx) = rgb565(rr, gg, bb);
                    idx += 1;
                }
            }
        }
        for r in 0..24u32 {
            let v = 8 + 10 * r;
            *pal.add(idx) = rgb565(v, v, v);
            idx += 1;
        }
        *pal.add(256) = rgb565(204, 204, 204);
        *pal.add(257) = rgb565(51, 51, 51);
    }
}

fn palette_rgb(idx: usize) -> (u32, u32, u32) {
    let i = if idx > 257 { 0 } else { idx };
    if i < 16 {
        const T: [(u32, u32, u32); 16] = [
            (0, 0, 0),
            (128, 0, 0),
            (0, 128, 0),
            (128, 128, 0),
            (0, 0, 128),
            (128, 0, 128),
            (0, 128, 128),
            (192, 192, 192),
            (128, 128, 128),
            (255, 0, 0),
            (0, 255, 0),
            (255, 255, 0),
            (0, 0, 255),
            (255, 0, 255),
            (0, 255, 255),
            (255, 255, 255),
        ];
        T[i]
    } else if i < 256 {
        let v = i - 16;
        let r = (v / 36) as u32;
        let g = ((v / 6) % 6) as u32;
        let b = (v % 6) as u32;
        (
            if r == 0 { 0 } else { 0x37 + 0x28 * r },
            if g == 0 { 0 } else { 0x37 + 0x28 * g },
            if b == 0 { 0 } else { 0x37 + 0x28 * b },
        )
    } else if i == 256 {
        (204, 204, 204)
    } else {
        (51, 51, 51)
    }
}

fn nearest_color(r: i32, g: i32, b: i32) -> u16 {
    let mut best = i64::MAX;
    let mut besti = 0u16;
    for i in 0..256usize {
        let (pr, pg, pb) = palette_rgb(i);
        let dr = pr as i64 - r as i64;
        let dg = pg as i64 - g as i64;
        let db = pb as i64 - b as i64;
        let d = dr * dr + dg * dg + db * db;
        if d < best {
            best = d;
            besti = i as u16;
        }
    }
    besti
}

fn hex_val(c: u8) -> i32 {
    match c {
        b'0'..=b'9' => (c - b'0') as i32,
        b'a'..=b'f' => (c - b'a' + 10) as i32,
        b'A'..=b'F' => (c - b'A' + 10) as i32,
        _ => -1,
    }
}

/* Parse GNU Unifont .hex into the bitmap/width tables. */
fn load_unifont(path: *const c_char) -> bool {
    unsafe {
        let fd = libc::open(path, libc::O_RDONLY);
        if fd < 0 {
            return false;
        }
        let bmp = libc::calloc(65536, 32) as *mut u8;
        let widths = libc::calloc(65536, 1) as *mut u8;
        if bmp.is_null() || widths.is_null() {
            if !bmp.is_null() {
                libc::free(bmp as *mut c_void);
            }
            if !widths.is_null() {
                libc::free(widths as *mut c_void);
            }
            libc::close(fd);
            return false;
        }
        let mut buf = [0u8; 4096];
        let mut line = [0u8; 96];
        let mut llen = 0usize;
        let mut count = 0u32;
        loop {
            let n = libc::read(fd, buf.as_mut_ptr() as *mut c_void, buf.len());
            if n <= 0 {
                break;
            }
            for &c in &buf[..n as usize] {
                if c == b'\n' || c == b'\r' {
                    if llen >= 36 && line[4] == b':' {
                        let mut u = 0u32;
                        let mut ok = true;
                        for i in 0..4 {
                            let h = hex_val(line[i]);
                            if h < 0 {
                                ok = false;
                                break;
                            }
                            u = (u << 4) | h as u32;
                        }
                        let hex = llen - 5;
                        if ok && (hex == 32 || hex == 64) {
                            let dst = bmp.add((u as usize) * 32);
                            for i in 0..hex / 2 {
                                let hi = hex_val(line[5 + i * 2]);
                                let lo = hex_val(line[6 + i * 2]);
                                if hi < 0 || lo < 0 {
                                    ok = false;
                                    break;
                                }
                                *dst.add(i) = ((hi << 4) | lo) as u8;
                            }
                            if ok {
                                *widths.add(u as usize) = if hex == 32 { 8 } else { 16 };
                                count += 1;
                            }
                        }
                    }
                    llen = 0;
                    continue;
                }
                if llen < line.len() {
                    line[llen] = c;
                    llen += 1;
                }
            }
        }
        libc::close(fd);
        if count == 0 {
            libc::free(bmp as *mut c_void);
            libc::free(widths as *mut c_void);
            return false;
        }
        let f = &mut *ptr::addr_of_mut!(FONT);
        if !f.bmp.is_null() {
            libc::free(f.bmp as *mut c_void);
        }
        if !f.width.is_null() {
            libc::free(f.width as *mut c_void);
        }
        f.bmp = bmp;
        f.width = widths;
        true
    }
}

fn font_glyph(u: u32) -> (*const u8, usize) {
    unsafe {
        let f = &*ptr::addr_of!(FONT);
        if f.bmp.is_null() || u > 0xffff {
            return (ptr::null(), 0);
        }
        let w = *f.width.add(u as usize) as usize;
        if w == 0 {
            return (ptr::null(), 0);
        }
        (f.bmp.add((u as usize) * 32), w)
    }
}

/* ------------------------------------------------------------------ */
/* Dirty tracking / terminal grid helpers                              */
/* ------------------------------------------------------------------ */

unsafe fn mark(x: usize, y: usize) {
    if x < ncols() && y < nrows() {
        (*(ptr::addr_of_mut!(DIRTY) as *mut [[bool; MAX_COLS]; MAX_ROWS]))[y][x] = true;
    }
}

unsafe fn mark_all() {
    let d = ptr::addr_of_mut!(DIRTY) as *mut [[bool; MAX_COLS]; MAX_ROWS];
    for y in 0..nrows() {
        for x in 0..ncols() {
            (*d)[y][x] = true;
        }
    }
}

unsafe fn mark_row(y: i32) {
    if y < 0 || y >= nrows() as i32 {
        return;
    }
    let d = ptr::addr_of_mut!(DIRTY) as *mut [[bool; MAX_COLS]; MAX_ROWS];
    for x in 0..ncols() {
        (*d)[y as usize][x] = true;
    }
}

unsafe fn grid() -> *mut [[Cell; MAX_COLS]; MAX_ROWS] {
    if st().alt_active {
        ptr::addr_of_mut!(ALT) as *mut [[Cell; MAX_COLS]; MAX_ROWS]
    } else {
        ptr::addr_of_mut!(MAIN) as *mut [[Cell; MAX_COLS]; MAX_ROWS]
    }
}

unsafe fn cell_at(x: usize, y: usize) -> Cell {
    (*grid())[y][x]
}

unsafe fn set_cell(x: usize, y: usize, c: Cell) {
    (*grid())[y][x] = c;
    mark(x, y);
}

unsafe fn mark_cell_wide(x: usize, y: usize) {
    let c = cell_at(x, y);
    mark(x, y);
    if c.mode & ATTR_WIDE != 0 && x + 1 < ncols() {
        mark(x + 1, y);
    }
    if c.mode & ATTR_WDUMMY != 0 && x > 0 {
        mark(x - 1, y);
    }
}

unsafe fn clear_row(y: usize) {
    let g = grid();
    for x in 0..ncols() {
        (*g)[y][x] = BLANK;
    }
    mark_row(y as i32);
}

unsafe fn clear_cells(x1: i32, y: i32, x2: i32) {
    if y < 0 || y >= nrows() as i32 {
        return;
    }
    let g = grid();
    let mut x = x1.max(0);
    let end = x2.min(ncols() as i32 - 1);
    while x <= end {
        (*g)[y as usize][x as usize] = BLANK;
        mark(x as usize, y as usize);
        x += 1;
    }
}

fn tmoveto(x: i32, y: i32) {
    unsafe {
        let s = st();
        s.cx = x.max(0).min(ncols() as i32 - 1);
        s.cy = y.max(0).min(nrows() as i32 - 1);
        s.wrapnext = false;
    }
}

fn scroll_up(n: i32) {
    unsafe {
        let s = st();
        let top = s.top as usize;
        let bot = s.bot as usize;
        let n = n.max(1) as usize;
        if top > bot {
            return;
        }
        let count = bot - top + 1;
        let n = n.min(count);
        let g = grid();
        for y in top..=(bot - n) {
            (*g)[y] = (*g)[y + n];
        }
        for y in (bot + 1 - n)..=bot {
            for x in 0..ncols() {
                (*g)[y][x] = BLANK;
            }
        }
        for y in top..=bot {
            mark_row(y as i32);
        }
    }
}

fn scroll_down(n: i32) {
    unsafe {
        let s = st();
        let top = s.top as usize;
        let bot = s.bot as usize;
        let n = n.max(1) as usize;
        if top > bot {
            return;
        }
        let count = bot - top + 1;
        let n = n.min(count);
        let g = grid();
        let mut y = bot;
        while y >= top + n {
            (*g)[y] = (*g)[y - n];
            y -= 1;
        }
        for y in top..(top + n) {
            for x in 0..ncols() {
                (*g)[y][x] = BLANK;
            }
        }
        for y in top..=bot {
            mark_row(y as i32);
        }
    }
}

fn linefeed() {
    unsafe {
        let s = st();
        s.wrapnext = false;
        let y = s.cy;
        if y == s.bot {
            scroll_up(1);
        } else if y < nrows() as i32 - 1 {
            s.cy = y + 1;
        }
    }
}

fn reverse_index() {
    unsafe {
        let s = st();
        s.wrapnext = false;
        let y = s.cy;
        if y == s.top {
            scroll_down(1);
        } else if y > 0 {
            s.cy = y - 1;
        }
    }
}

fn tabs_init(s: &mut State) {
    for i in 0..MAX_COLS {
        s.tabs[i] = i > 0 && i % TABSPACES == 0;
    }
}

fn treset() {
    unsafe {
        let s = st();
        s.cx = 0;
        s.cy = 0;
        s.attr = Attr::new();
        s.saved = (0, 0, Attr::new());
        s.top = 0;
        s.bot = nrows() as i32 - 1;
        s.wrapnext = false;
        s.cursor_hidden = false;
        s.alt_active = false;
        s.modes = MODE_WRAP;
        tabs_init(s);
        for y in 0..nrows() {
            for x in 0..ncols() {
                (*(ptr::addr_of_mut!(MAIN) as *mut [[Cell; MAX_COLS]; MAX_ROWS]))[y][x] = BLANK;
                (*(ptr::addr_of_mut!(ALT) as *mut [[Cell; MAX_COLS]; MAX_ROWS]))[y][x] = BLANK;
            }
        }
        mark_all();
    }
}

/* Write one decoded codepoint at the cursor. */
fn put_char(u: u32) {
    unsafe {
        let s = st();
        if s.wrapnext {
            s.wrapnext = false;
            if s.modes & MODE_WRAP != 0 {
                s.cx = 0;
                linefeed();
            }
        }
        let w = unicode_width(u) as i32;
        if w == 2 && s.cx >= ncols() as i32 - 1 {
            if s.modes & MODE_WRAP != 0 {
                s.cx = 0;
                linefeed();
            } else {
                s.cx = ncols() as i32 - 2;
            }
        }
        let x = s.cx.max(0) as usize;
        let y = s.cy.max(0) as usize;
        let attr = s.attr;

        if s.modes & MODE_INSERT != 0 {
            /* Shift rest of the line right by w cells. */
            let g = grid();
            let mut i = ncols() as i32 - 1;
            while i >= x as i32 + w {
                (*g)[y][i as usize] = (*g)[y][(i - w) as usize];
                i -= 1;
            }
            for i in (x as i32)..(x as i32 + w) {
                (*g)[y][i as usize] = BLANK;
                mark(i as usize, y);
            }
        }

        /* clean up wide characters that are being split */
        let old = (*grid())[y][x];
        if old.mode & ATTR_WDUMMY != 0 && x > 0 {
            let p = (*grid())[y][x - 1];
            if p.mode & ATTR_WIDE != 0 {
                (*grid())[y][x - 1] = BLANK;
                mark(x - 1, y);
            }
        }
        if old.mode & ATTR_WIDE != 0 && x + 1 < ncols() {
            let p = (*grid())[y][x + 1];
            if p.mode & ATTR_WDUMMY != 0 {
                (*grid())[y][x + 1] = BLANK;
                mark(x + 1, y);
            }
        }
        if w == 2 && x + 1 < ncols() {
            let nxt = (*grid())[y][x + 1];
            if nxt.mode & ATTR_WIDE != 0 && x + 2 < ncols() {
                if (*grid())[y][x + 2].mode & ATTR_WDUMMY != 0 {
                    (*grid())[y][x + 2] = BLANK;
                    mark(x + 2, y);
                }
            }
        }

        (*grid())[y][x] = Cell {
            ch: u,
            mode: attr.mode | if w == 2 { ATTR_WIDE } else { 0 },
            fg: attr.fg,
            bg: attr.bg,
        };
        mark(x, y);
        if w == 2 && x + 1 < ncols() {
            (*grid())[y][x + 1] = Cell {
                ch: 0,
                mode: ATTR_WDUMMY,
                fg: attr.fg,
                bg: attr.bg,
            };
            mark(x + 1, y);
        }
        s.last_ch = u;

        let nx = s.cx + w;
        if nx >= ncols() as i32 {
            s.cx = ncols() as i32 - 1;
            if s.modes & MODE_WRAP != 0 {
                s.wrapnext = true;
            }
        } else {
            s.cx = nx;
        }
    }
}

/* ------------------------------------------------------------------ */
/* VT parser                                                           */
/* ------------------------------------------------------------------ */

fn ttywrite(sb: &[u8]) {
    unsafe {
        let fd = st().cmdfd;
        if fd >= 0 {
            let mut off = 0usize;
            while off < sb.len() {
                let n = libc::write(
                    fd,
                    sb[off..].as_ptr() as *const c_void,
                    sb.len() - off,
                );
                if n <= 0 {
                    break;
                }
                off += n as usize;
            }
        }
    }
}

const VT102ID: &[u8] = b"\x1b[?6c";

fn csi_reset(s: &mut State) {
    s.csi_priv = 0;
    s.csi_narg = 0;
    s.csi_cur = 0;
    s.csi_has = false;
    s.csi_inter = false;
    for i in 0..16 {
        s.csi_args[i] = 0;
    }
}

fn csi_arg(s: &State, i: usize, default: i32) -> i32 {
    if i < s.csi_narg {
        let v = s.csi_args[i];
        if v == 0 {
            default
        } else {
            v
        }
    } else {
        default
    }
}

fn cancel_wrap(s: &mut State) {
    s.wrapnext = false;
}

fn tsetattr(args: &[i32]) {
    unsafe {
        let s = st();
        let mut i = 0usize;
        while i < args.len() {
            let a = args[i];
            match a {
                0 => s.attr = Attr::new(),
                1 => s.attr.mode |= ATTR_BOLD,
                3 => s.attr.mode |= ATTR_ITALIC,
                4 => s.attr.mode |= ATTR_UNDERLINE,
                5 => s.attr.mode |= ATTR_BLINK,
                7 => s.attr.mode |= ATTR_REVERSE,
                21 | 22 => s.attr.mode &= !ATTR_BOLD,
                23 => s.attr.mode &= !ATTR_ITALIC,
                24 => s.attr.mode &= !ATTR_UNDERLINE,
                25 => s.attr.mode &= !ATTR_BLINK,
                27 => s.attr.mode &= !ATTR_REVERSE,
                30..=37 => s.attr.fg = (a - 30) as u16,
                39 => s.attr.fg = DEFAULT_FG,
                40..=47 => s.attr.bg = (a - 40) as u16,
                49 => s.attr.bg = DEFAULT_BG,
                90..=97 => s.attr.fg = (a - 90 + 8) as u16,
                100..=107 => s.attr.bg = (a - 100 + 8) as u16,
                38 | 48 => {
                    let is_fg = a == 38;
                    if i + 2 < args.len() && args[i + 1] == 5 {
                        let v = args[i + 2];
                        if (0..=255).contains(&v) {
                            if is_fg {
                                s.attr.fg = v as u16;
                            } else {
                                s.attr.bg = v as u16;
                            }
                        }
                        i += 2;
                    } else if i + 4 < args.len() && args[i + 1] == 2 {
                        let r = args[i + 2];
                        let g = args[i + 3];
                        let b = args[i + 4];
                        if (0..=255).contains(&r) && (0..=255).contains(&g) && (0..=255).contains(&b) {
                            let idx = nearest_color(r, g, b);
                            if is_fg {
                                s.attr.fg = idx;
                            } else {
                                s.attr.bg = idx;
                            }
                        }
                        i += 4;
                    }
                }
                _ => {}
            }
            i += 1;
        }
    }
}

fn csi_dispatch(s: &mut State, fin: u8) {
    let priv_ch = s.csi_priv;
    let narg = s.csi_narg;
    let mut args = [0i32; 16];
    for i in 0..narg.min(16) {
        args[i] = s.csi_args[i];
    }
    let args = &args[..narg.min(16)];
    match fin {
        b'@' => {
            /* ICH: insert blanks */
            let n = csi_arg(s, 0, 1);
            let x = s.cx as usize;
            let y = s.cy as usize;
            unsafe {
                let g = grid();
                let mut i = ncols() as i32 - 1;
                while i >= x as i32 + n {
                    (*g)[y][i as usize] = (*g)[y][(i - n) as usize];
                    i -= 1;
                }
                for i in x..((x + n as usize).min(ncols())) {
                    (*g)[y][i] = BLANK;
                }
                mark_row(y as i32);
            }
        }
        b'A' | b'B' | b'C' | b'D' | b'E' | b'F' | b'G' | b'H' | b'f' | b'd' | b'`' | b'a' | b'e' => {
            cancel_wrap(s);
            let n = csi_arg(s, 0, 1);
            match fin {
                b'A' => tmoveto(s.cx, s.cy - n),
                b'B' => tmoveto(s.cx, s.cy + n),
                b'C' => tmoveto(s.cx + n, s.cy),
                b'D' => tmoveto(s.cx - n, s.cy),
                b'E' => tmoveto(0, s.cy + n),
                b'F' => tmoveto(0, s.cy - n),
                b'G' | b'`' => tmoveto(n - 1, s.cy),
                b'd' => tmoveto(s.cx, n - 1),
                b'H' | b'f' => {
                    let cy = csi_arg(s, 0, 1) - 1;
                    let cx = csi_arg(s, 1, 1) - 1;
                    tmoveto(cx, cy);
                }
                b'a' => tmoveto(s.cx + n, s.cy),
                b'e' => tmoveto(s.cx, s.cy + n),
                _ => {}
            }
        }
        b'J' => {
            let n = if narg > 0 { s.csi_args[0] } else { 0 };
            let cx = s.cx;
            let cy = s.cy;
            unsafe {
                match n {
                    0 => {
                        clear_cells(cx, cy, ncols() as i32 - 1);
                        for y in (cy + 1)..nrows() as i32 {
                            clear_row(y as usize);
                        }
                    }
                    1 => {
                        for y in 0..cy {
                            clear_row(y as usize);
                        }
                        clear_cells(0, cy, cx);
                    }
                    _ => {
                        for y in 0..nrows() {
                            clear_row(y);
                        }
                    }
                }
            }
        }
        b'K' => {
            let n = if narg > 0 { s.csi_args[0] } else { 0 };
            let cx = s.cx;
            let cy = s.cy;
            unsafe {
                match n {
                    0 => clear_cells(cx, cy, ncols() as i32 - 1),
                    1 => clear_cells(0, cy, cx),
                    _ => clear_cells(0, cy, ncols() as i32 - 1),
                }
            }
        }
        b'L' => {
            /* IL insert lines in scroll region */
            let n = csi_arg(s, 0, 1);
            let top = s.top;
            let bot = s.bot;
            let y = s.cy;
            if y >= top && y <= bot {
                let saved = (s.top, s.bot);
                s.top = y;
                scroll_down(n);
                s.top = saved.0;
                s.bot = saved.1;
            }
        }
        b'M' => {
            let n = csi_arg(s, 0, 1);
            let top = s.top;
            let bot = s.bot;
            let y = s.cy;
            if y >= top && y <= bot {
                let saved = (s.top, s.bot);
                s.top = y;
                scroll_up(n);
                s.top = saved.0;
                s.bot = saved.1;
            }
        }
        b'P' => {
            let n = csi_arg(s, 0, 1).max(1) as usize;
            let x = s.cx as usize;
            let y = s.cy as usize;
            unsafe {
                let g = grid();
                for i in x..ncols() {
                    (*g)[y][i] = if i + n < ncols() { (*g)[y][i + n] } else { BLANK };
                }
                mark_row(y as i32);
            }
            cancel_wrap(s);
        }
        b'X' => {
            let n = csi_arg(s, 0, 1).max(1) as usize;
            let x = s.cx as usize;
            let y = s.cy as usize;
            unsafe {
                let g = grid();
                for i in x..(x + n).min(ncols()) {
                    (*g)[y][i] = BLANK;
                }
                mark_row(y as i32);
            }
        }
        b'S' => scroll_up(csi_arg(s, 0, 1)),
        b'T' => scroll_down(csi_arg(s, 0, 1)),
        b'b' => {
            /* REP: repeat last char n times */
            let n = csi_arg(s, 0, 1).min(2000);
            let ch = s.last_ch;
            for _ in 0..n {
                put_char(ch);
            }
        }
        b'c' => {
            if s.csi_priv == 0 && (narg == 0 || s.csi_args[0] == 0) {
                ttywrite(VT102ID);
            }
        }
        b'g' => {
            let n = if narg > 0 { s.csi_args[0] } else { 0 };
            match n {
                0 => s.tabs[(s.cx.max(0) as usize).min(ncols() - 1)] = false,
                3 => {
                    for i in 0..ncols() {
                        s.tabs[i] = false;
                    }
                }
                _ => {}
            }
        }
        b'h' | b'l' => {
            let set = fin == b'h';
            if priv_ch == b'?' {
                for &a in args {
                    match a {
                        1 => {
                            if set {
                                s.modes |= MODE_APPKEYPAD;
                            } else {
                                s.modes &= !MODE_APPKEYPAD;
                            }
                        }
                        3 => {
                            /* DECCOLM: just clear screen */
                            if set {
                                treset();
                            }
                        }
                        5 => {
                            if set {
                                s.modes |= MODE_REVERSE;
                            } else {
                                s.modes &= !MODE_REVERSE;
                            }
                            unsafe { mark_all() };
                        }
                        6 => {
                            /* DECOM: ignore (home on set) */
                            if set {
                                tmoveto(0, 0);
                            }
                        }
                        25 => {
                            s.cursor_hidden = !set;
                        }
                        47 | 1047 => {
                            if set {
                                if !s.alt_active {
                                    s.alt_active = true;
                                    if a == 1047 {
                                        unsafe {
                                            for y in 0..nrows() {
                                                for x in 0..ncols() {
                                                    (*grid())[y][x] = BLANK;
                                                }
                                            }
                                        }
                                    }
                                    unsafe { mark_all() };
                                }
                            } else if s.alt_active {
                                s.alt_active = false;
                                unsafe { mark_all() };
                            }
                        }
                        1048 => {
                            if set {
                                s.saved = (s.cx, s.cy, s.attr);
                            } else {
                                let (x, y, at) = s.saved;
                                s.attr = at;
                                tmoveto(x, y);
                            }
                        }
                        1049 => {
                            if set {
                                s.alt_saved = (s.cx, s.cy, s.attr);
                                if !s.alt_active {
                                    s.alt_active = true;
                                    unsafe {
                                        for y in 0..nrows() {
                                            for x in 0..ncols() {
                                                (*grid())[y][x] = BLANK;
                                            }
                                        }
                                        mark_all();
                                    }
                                }
                                tmoveto(0, 0);
                            } else if s.alt_active {
                                s.alt_active = false;
                                let (x, y, at) = s.alt_saved;
                                s.attr = at;
                                tmoveto(x, y);
                                unsafe { mark_all() };
                            }
                        }
                        1000 | 1002 | 1003 | 1006 => {
                            if set {
                                s.modes |= MODE_MOUSE;
                            } else {
                                s.modes &= !MODE_MOUSE;
                            }
                        }
                        2004 => {
                            if set {
                                s.modes |= MODE_BRACKETED;
                            } else {
                                s.modes &= !MODE_BRACKETED;
                            }
                        }
                        _ => {}
                    }
                }
            } else {
                for &a in args {
                    match a {
                        4 => {
                            if set {
                                s.modes |= MODE_INSERT;
                            } else {
                                s.modes &= !MODE_INSERT;
                            }
                        }
                        20 => {
                            if set {
                                s.modes |= MODE_CRLF;
                            } else {
                                s.modes &= !MODE_CRLF;
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        b'm' => {
            if priv_ch == 0 {
                tsetattr(args);
            }
        }
        b'n' => {
            let n = if narg > 0 { s.csi_args[0] } else { 0 };
            if s.csi_priv == 0 {
                if n == 6 {
                    let mut buf = [0u8; 32];
                    let mut l = 0usize;
                    let pre = b"\x1b[";
                    for &c in pre {
                        buf[l] = c;
                        l += 1;
                    }
                    l = push_int(&mut buf, l, s.cy + 1);
                    buf[l] = b';';
                    l += 1;
                    l = push_int(&mut buf, l, s.cx + 1);
                    buf[l] = b'R';
                    l += 1;
                    ttywrite(&buf[..l]);
                } else if n == 5 {
                    ttywrite(b"\x1b[0n");
                }
            }
        }
        b'r' => {
            let top = csi_arg(s, 0, 1) - 1;
            let bot = csi_arg(s, 1, nrows() as i32) - 1;
            let top = top.max(0).min(nrows() as i32 - 1);
            let bot = bot.max(0).min(nrows() as i32 - 1);
            if top < bot {
                s.top = top;
                s.bot = bot;
            } else {
                s.top = 0;
                s.bot = nrows() as i32 - 1;
            }
            tmoveto(0, 0);
        }
        b's' => {
            if priv_ch == 0 {
                s.saved = (s.cx, s.cy, s.attr);
            }
        }
        b'u' => {
            if priv_ch == 0 {
                let (x, y, at) = s.saved;
                s.attr = at;
                tmoveto(x, y);
            }
        }
        b'Z' => {
            /* CBT backward tab */
            let n = csi_arg(s, 0, 1);
            let mut x = s.cx as usize;
            for _ in 0..n {
                while x > 0 {
                    x -= 1;
                    if s.tabs[x] {
                        break;
                    }
                }
            }
            tmoveto(x as i32, s.cy);
        }
        _ => {}
    }
}

fn push_int(buf: &mut [u8], mut l: usize, mut v: i32) -> usize {
    if v < 0 {
        v = 0;
    }
    let mut tmp = [0u8; 12];
    let mut n = 0usize;
    loop {
        tmp[n] = b'0' + (v % 10) as u8;
        n += 1;
        v /= 10;
        if v == 0 {
            break;
        }
    }
    while n > 0 {
        n -= 1;
        if l < buf.len() {
            buf[l] = tmp[n];
            l += 1;
        }
    }
    l
}

fn osc_dispatch(s: &mut State) {
    let buf = &s.osc_buf[..s.osc_len];
    /* OSC 10;? / 11;? / 4;idx;? */
    if buf.starts_with(b"10;?") || buf.starts_with(b"11;?") {
        let idx = if buf[1] == b'0' { DEFAULT_FG } else { DEFAULT_BG };
        let (r, g, b) = palette_rgb(idx as usize);
        let mut out = [0u8; 64];
        let mut l = 0usize;
        for &c in b"\x1b]" {
            out[l] = c;
            l += 1;
        }
        out[l] = b'1';
        out[l + 1] = buf[1];
        l += 2;
        for &c in b";rgb:" {
            out[l] = c;
            l += 1;
        }
        l = push_hex2(&mut out, l, r);
        l = push_hex2(&mut out, l, r);
        out[l] = b'/';
        l += 1;
        l = push_hex2(&mut out, l, g);
        l = push_hex2(&mut out, l, g);
        out[l] = b'/';
        l += 1;
        l = push_hex2(&mut out, l, b);
        l = push_hex2(&mut out, l, b);
        out[l] = 0x07;
        l += 1;
        ttywrite(&out[..l]);
    } else if buf.starts_with(b"4;") {
        /* 4;idx;? */
        let mut i = 2usize;
        let mut idx = 0i32;
        while i < buf.len() && buf[i] >= b'0' && buf[i] <= b'9' {
            idx = idx * 10 + (buf[i] - b'0') as i32;
            i += 1;
        }
        if i + 1 < buf.len() && buf[i] == b';' && buf[i + 1] == b'?' && (0..=255).contains(&idx) {
            let (r, g, b) = palette_rgb(idx as usize);
            let mut out = [0u8; 64];
            let mut l = 0usize;
            for &c in b"\x1b]4;" {
                out[l] = c;
                l += 1;
            }
            l = push_int(&mut out, l, idx);
            for &c in b";rgb:" {
                out[l] = c;
                l += 1;
            }
            l = push_hex2(&mut out, l, r);
            l = push_hex2(&mut out, l, r);
            out[l] = b'/';
            l += 1;
            l = push_hex2(&mut out, l, g);
            l = push_hex2(&mut out, l, g);
            out[l] = b'/';
            l += 1;
            l = push_hex2(&mut out, l, b);
            l = push_hex2(&mut out, l, b);
            out[l] = 0x07;
            l += 1;
            ttywrite(&out[..l]);
        }
    }
}

fn push_hex2(buf: &mut [u8], l: usize, v: u32) -> usize {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let v = v & 0xff;
    buf[l] = HEX[(v >> 4) as usize];
    buf[l + 1] = HEX[(v & 15) as usize];
    l + 2
}

fn full_utf8(c: &[u8]) -> bool {
    if c.is_empty() {
        return false;
    }
    if c[0] < 0x80 {
        return true;
    }
    let n = if c[0] >= 0xc2 && c[0] <= 0xdf {
        2
    } else if c[0] >= 0xe0 && c[0] <= 0xef {
        3
    } else if c[0] >= 0xf0 && c[0] <= 0xf4 {
        4
    } else {
        return true;
    };
    if c.len() < n {
        return false;
    }
    for i in 1..n {
        if c[i] & 0xc0 != 0x80 {
            return true; /* will decode as invalid */
        }
    }
    true
}

fn decode_utf8(c: &[u8]) -> (u32, usize) {
    let b0 = c[0];
    if b0 < 0x80 {
        return (b0 as u32, 1);
    }
    let (n, mut v): (usize, u32) = if b0 >= 0xc2 && b0 <= 0xdf {
        (2, (b0 & 0x1f) as u32)
    } else if b0 >= 0xe0 && b0 <= 0xef {
        (3, (b0 & 0x0f) as u32)
    } else if b0 >= 0xf0 && b0 <= 0xf4 {
        (4, (b0 & 7) as u32)
    } else {
        return (0xfffd, 1);
    };
    if c.len() < n {
        return (0xfffd, 1);
    }
    for i in 1..n {
        if c[i] & 0xc0 != 0x80 {
            return (0xfffd, 1);
        }
        v = (v << 6) | ((c[i] & 0x3f) as u32);
    }
    if (n == 3 && v < 0x800) || (n == 4 && v < 0x10000) || (0xd800..=0xdfff).contains(&v) || v > 0x10ffff
    {
        return (0xfffd, 1);
    }
    (v, n)
}

fn tputc(c: u8) {
    unsafe {
        let s = st();
        match s.esc {
            EscState::Ground => {}
            EscState::Esc => {
                match c {
                    b'[' => {
                        s.esc = EscState::Csi;
                        csi_reset(s);
                    }
                    b']' => {
                        s.esc = EscState::Osc;
                        s.osc_len = 0;
                    }
                    b'P' | b'_' | b'^' => {
                        s.esc = EscState::Str;
                    }
                    b'(' => {
                        /* G0 charset: next selector char decides (0 = DEC graphics, B = ASCII) */
                        s.esc = EscState::EscSkip;
                        s.gfx_charset = false;
                        /* mark that selector affects G0: encode via csi_priv sentinel */
                        s.csi_priv = b'(';
                    }
                    b')' | b'*' | b'+' | b'#' | b'%' => {
                        s.esc = EscState::EscSkip;
                        s.csi_priv = 0;
                    }
                    b'7' => {
                        s.saved = (s.cx, s.cy, s.attr);
                        s.esc = EscState::Ground;
                    }
                    b'8' => {
                        let (x, y, at) = s.saved;
                        s.attr = at;
                        tmoveto(x, y);
                        s.esc = EscState::Ground;
                    }
                    b'D' => {
                        linefeed();
                        s.esc = EscState::Ground;
                    }
                    b'E' => {
                        s.cx = 0;
                        linefeed();
                        s.esc = EscState::Ground;
                    }
                    b'M' => {
                        reverse_index();
                        s.esc = EscState::Ground;
                    }
                    b'H' => {
                        s.tabs[(s.cx.max(0) as usize).min(ncols() - 1)] = true;
                        s.esc = EscState::Ground;
                    }
                    b'c' => {
                        treset();
                        s.esc = EscState::Ground;
                    }
                    b'=' => {
                        s.modes |= MODE_APPKEYPAD;
                        s.esc = EscState::Ground;
                    }
                    b'>' => {
                        s.modes &= !MODE_APPKEYPAD;
                        s.esc = EscState::Ground;
                    }
                    b'Z' => {
                        /* DECID: reply same as DA */
                        ttywrite(VT102ID);
                        s.esc = EscState::Ground;
                    }
                    b'\\' => {
                        s.esc = EscState::Ground;
                    }
                    0x20..=0x2f => {
                        /* intermediate: stay in Esc? simple skip */
                    }
                    _ => {
                        s.esc = EscState::Ground;
                    }
                }
                return;
            }
            EscState::EscSkip => {
                if s.csi_priv == b'(' {
                    s.gfx_charset = c == b'0';
                }
                s.csi_priv = 0;
                s.esc = EscState::Ground;
                return;
            }
            EscState::Csi => {
                if c == b'?' || c == b'>' || c == b'!' {
                    s.csi_priv = c;
                    return;
                }
                if c.is_ascii_digit() {
                    if !s.csi_has {
                        s.csi_has = true;
                        s.csi_cur = 0;
                    }
                    s.csi_cur = s.csi_cur * 10 + (c - b'0') as i32;
                    if s.csi_cur > 99999 {
                        s.csi_cur = 99999;
                    }
                    return;
                }
                if c == b';' || c == b':' {
                    if s.csi_narg < 16 {
                        s.csi_args[s.csi_narg] = if s.csi_has { s.csi_cur } else { 0 };
                        s.csi_narg += 1;
                    }
                    s.csi_cur = 0;
                    s.csi_has = false;
                    return;
                }
                if c >= 0x20 && c <= 0x2f {
                    /* intermediate byte: ignore the whole sequence when final arrives */
                    s.csi_inter = true;
                    return;
                }
                if c >= 0x40 && c <= 0x7e {
                    if s.csi_narg < 16 && (s.csi_has || s.csi_narg > 0) {
                        s.csi_args[s.csi_narg] = if s.csi_has { s.csi_cur } else { 0 };
                        s.csi_narg += 1;
                    } else if s.csi_narg == 0 && s.csi_has {
                        s.csi_args[0] = s.csi_cur;
                        s.csi_narg = 1;
                    }
                    s.esc = EscState::Ground;
                    if !s.csi_inter {
                        csi_dispatch(s, c);
                    }
                    s.csi_inter = false;
                    return;
                }
                if c == 0x1b {
                    s.esc = EscState::Esc;
                } else if c < 0x20 {
                    /* control char inside CSI */
                    control_char(c);
                } else {
                    s.esc = EscState::Ground;
                }
            }
            EscState::Osc => {
                if c == 0x07 {
                    osc_dispatch(s);
                    s.esc = EscState::Ground;
                } else if c == 0x1b {
                    s.esc = EscState::OscEsc;
                } else if s.osc_len < s.osc_buf.len() {
                    s.osc_buf[s.osc_len] = c;
                    s.osc_len += 1;
                }
                /* Overlong OSC: keep consuming until BEL/ST (ignore extra
                 * bytes) instead of dumping the rest onto the screen. Long
                 * sequences (systemd OSC 3008 context, OSC 7 cwd, ...) are
                 * common in modern shell prompts. */
                return;
            }
            EscState::OscEsc => {
                if c == b'\\' {
                    osc_dispatch(s);
                    s.esc = EscState::Ground;
                } else {
                    s.esc = EscState::Osc;
                }
                return;
            }
            EscState::Str => {
                if c == 0x1b {
                    s.esc = EscState::StrEsc;
                } else if c == 0x07 {
                    s.esc = EscState::Ground;
                }
                return;
            }
            EscState::StrEsc => {
                if c == b'\\' {
                    s.esc = EscState::Ground;
                } else {
                    s.esc = EscState::Str;
                }
                return;
            }
        }

        if s.esc != EscState::Ground {
            return;
        }

        /* UTF-8 accumulation in ground state */
        if c < 0x20 || c == 0x7f {
            s.utf8_len = 0;
            control_char(c);
            return;
        }
        if c < 0x80 {
            s.utf8_len = 0;
            if s.gfx_charset && (0x60..=0x7e).contains(&c) {
                const MAP: [u32; 31] = [
                    0x25c6, 0x2592, 0x2409, 0x240c, 0x240d, 0x240a, 0x00b0, 0x00b1,
                    0x2424, 0x240b, 0x2518, 0x2510, 0x250c, 0x2514, 0x253c, 0x23ba,
                    0x23bb, 0x2500, 0x23bc, 0x23bd, 0x251c, 0x2524, 0x2534, 0x252c,
                    0x2502, 0x2264, 0x2265, 0x03c0, 0x2260, 0x00a3, 0x00b7,
                ];
                put_char(MAP[(c - 0x60) as usize]);
            } else {
                put_char(c as u32);
            }
            return;
        }
        s.utf8[s.utf8_len] = c;
        s.utf8_len += 1;
        if s.utf8_len >= 4 {
            let (u, _) = decode_utf8(&s.utf8[..s.utf8_len]);
            put_char(u);
            s.utf8_len = 0;
        } else if full_utf8(&s.utf8[..s.utf8_len]) {
            let (u, n) = decode_utf8(&s.utf8[..s.utf8_len]);
            put_char(u);
            if n >= s.utf8_len {
                s.utf8_len = 0;
            } else {
                let rem = s.utf8_len - n;
                for i in 0..rem {
                    s.utf8[i] = s.utf8[i + n];
                }
                s.utf8_len = rem;
            }
        }
    }
}

fn control_char(c: u8) {
    unsafe {
        let s = st();
        match c {
            0x07 => {}
            0x08 => {
                s.wrapnext = false;
                if s.cx > 0 {
                    s.cx -= 1;
                }
            }
            0x09 => {
                let mut x = (s.cx.max(0) as usize).min(ncols() - 1);
                loop {
                    x += 1;
                    if x >= ncols() {
                        x = ncols() - 1;
                        break;
                    }
                    if s.tabs[x] {
                        break;
                    }
                }
                tmoveto(x as i32, s.cy);
            }
            0x0a | 0x0b | 0x0c => linefeed(),
            0x0d => {
                s.cx = 0;
                s.wrapnext = false;
            }
            0x0e | 0x0f => {
                /* SO/SI charset shift: ignored (UTF-8) */
            }
            0x1b => {
                s.esc = EscState::Esc;
            }
            _ => {}
        }
    }
}

/* ------------------------------------------------------------------ */
/* Pinyin IME (Google Pinyin C++ engine via FFI) + help page           */
/* ------------------------------------------------------------------ */

const INPUT_MAX: usize = 39;
const PAGE_SIZE: i32 = 5;
const TEXT_MAX: usize = 160;

extern "C" {
    fn pinyin_open(dictionary: *const c_char, user_dictionary: *const c_char) -> c_int;
    fn pinyin_close();
    fn pinyin_reset();
    fn pinyin_search(text: *const c_char, length: usize) -> usize;
    fn pinyin_choose(index: usize) -> usize;
    fn pinyin_cancel_choice() -> usize;
    fn pinyin_fixed() -> usize;
    fn pinyin_fixed_bytes() -> usize;
    fn pinyin_syllables() -> usize;
    fn pinyin_decoded() -> usize;
    fn pinyin_candidate(index: usize, utf8: *mut c_char, capacity: usize) -> c_int;
    fn pinyin_preedit(input: *const c_char, utf8: *mut c_char, capacity: usize);
}

fn rgb(r: u32, g: u32, b: u32) -> u16 {
    rgb565(r, g, b)
}

fn ime_refresh() {
    unsafe {
        let s = st();
        let mut first = s.ime_page * PAGE_SIZE;
        if first >= s.ime_total as i32 {
            s.ime_page = 0;
        }
        first = s.ime_page * PAGE_SIZE;
        let mut vis = 0;
        for i in 0..5usize {
            s.ime_cands[i] = [0u8; TEXT_MAX];
            if first + i as i32 >= 0
                && ((first + i as i32) as usize) < s.ime_total
                && pinyin_candidate(
                    (first + i as i32) as usize,
                    s.ime_cands[i].as_mut_ptr() as *mut c_char,
                    TEXT_MAX,
                ) != 0
            {
                vis += 1;
            }
        }
        s.ime_visible = vis;
        if s.ime_selected >= s.ime_visible {
            s.ime_selected = 0;
        }
        s.ime_preedit = [0u8; 160];
        pinyin_preedit(
            s.ime_input.as_ptr() as *const c_char,
            s.ime_preedit.as_mut_ptr() as *mut c_char,
            TEXT_MAX,
        );
    }
}

fn ime_clear() {
    unsafe {
        let s = st();
        s.ime_input = [0u8; 40];
        s.ime_preedit = [0u8; 160];
        s.ime_len = 0;
        s.ime_caret = 0;
        s.ime_total = 0;
        s.ime_page = 0;
        s.ime_selected = 0;
        s.ime_visible = 0;
        pinyin_reset();
    }
}

fn ime_toggle() {
    unsafe {
        let s = st();
        if !s.ime_ok {
            s.ime_error = true;
            return;
        }
        ime_clear();
        s.ime_enabled = !s.ime_enabled;
        s.ime_error = false;
    }
}

fn ime_disable() {
    ime_clear();
    unsafe {
        let s = st();
        s.ime_enabled = false;
        s.ime_error = false;
    }
}

fn ime_search() {
    unsafe {
        let s = st();
        s.ime_total = pinyin_search(
            s.ime_input.as_ptr() as *const c_char,
            s.ime_len,
        );
        s.ime_page = 0;
        s.ime_selected = 0;
        ime_refresh();
    }
}

/* Returns true if a candidate/sentence was committed. */
fn ime_choose(slot: i32) -> bool {
    unsafe {
        let s = st();
        if slot < 0 || slot >= s.ime_visible || pinyin_decoded() != s.ime_len {
            return false;
        }
        s.ime_total = pinyin_choose((s.ime_page * PAGE_SIZE + slot) as usize);
        s.ime_page = 0;
        s.ime_selected = 0;
        if pinyin_fixed() == pinyin_syllables() && s.ime_total != 0 {
            let mut out = [0u8; TEXT_MAX];
            if pinyin_candidate(0, out.as_mut_ptr() as *mut c_char, TEXT_MAX) != 0 {
                let n = out.iter().position(|&c| c == 0).unwrap_or(out.len());
                ttywrite(&out[..n]);
                ime_clear();
                return true;
            }
        }
        ime_refresh();
        false
    }
}

fn ime_page_move(dir: i32) {
    unsafe {
        let s = st();
        if dir > 0 && ((s.ime_page + 1) as usize) * (PAGE_SIZE as usize) < s.ime_total {
            s.ime_page += 1;
        }
        if dir < 0 && s.ime_page > 0 {
            s.ime_page -= 1;
        }
        s.ime_selected = 0;
        ime_refresh();
    }
}

fn ime_punctuation(u: u8) -> Option<&'static [u8]> {
    unsafe {
        let s = st();
        if !s.ime_punct {
            return None;
        }
        match u {
            b',' => Some("，".as_bytes()),
            b'.' => Some("。".as_bytes()),
            b'?' => Some("？".as_bytes()),
            b'!' => Some("！".as_bytes()),
            b':' => Some("：".as_bytes()),
            b';' => Some("；".as_bytes()),
            b'(' => Some("（".as_bytes()),
            b')' => Some("）".as_bytes()),
            b'"' => {
                s.ime_quote = !s.ime_quote;
                if s.ime_quote {
                    Some("“".as_bytes())
                } else {
                    Some("”".as_bytes())
                }
            }
            b'\'' => {
                s.ime_squote = !s.ime_squote;
                if s.ime_squote {
                    Some("‘".as_bytes())
                } else {
                    Some("’".as_bytes())
                }
            }
            _ => None,
        }
    }
}

fn ime_printable(code: u16, shift: bool) -> u8 {
    key_char(code, shift)
}

/* Port of ime_handle_key(): returns true when the key was consumed. */
fn ime_handle_key(code: u16, shift: bool, ctrl: bool, alt: bool) -> bool {
    unsafe {
        let s = st();
        s.ime_error = false;
        if code == KEY_SPACE && ctrl && !alt {
            ime_toggle();
            return true;
        }
        if !s.ime_enabled {
            return false;
        }
        if code == KEY_DOT && ctrl {
            s.ime_punct = !s.ime_punct;
            return true;
        }
        if ctrl || alt {
            ime_clear();
            if ctrl && (code == KEY_LEFTBRACE || code == KEY_C) {
                s.ime_enabled = false;
            }
            return false;
        }
        if code == KEY_ESC {
            if s.ime_len != 0 {
                ime_clear();
                return true;
            }
            ime_disable();
            return false;
        }
        let mut u = ime_printable(code, shift);
        if u == 0 && code >= KEY_A && code <= KEY_Z {
            u = b'a' + (code - KEY_A) as u8;
            if shift {
                u = u - 32;
            }
        }
        if (u >= b'a' && u <= b'z') || (u == b'\'' && s.ime_len != 0) {
            if s.ime_len == INPUT_MAX {
                return true;
            }
            let fixed_bytes = pinyin_fixed_bytes();
            let caret = s.ime_caret;
            if caret < fixed_bytes {
                pinyin_reset();
            }
            let len = s.ime_len;
            let mut i = len;
            while i > caret {
                s.ime_input[i + 1] = s.ime_input[i];
                i -= 1;
            }
            s.ime_input[caret] = u;
            s.ime_input[len + 1] = 0;
            s.ime_caret += 1;
            s.ime_len += 1;
            ime_search();
            return true;
        }
        if s.ime_len != 0 {
            match code {
                KEY_BACKSPACE => {
                    if s.ime_caret == 0 {
                        return true;
                    }
                    if s.ime_caret <= pinyin_fixed_bytes() {
                        s.ime_total = pinyin_cancel_choice();
                        ime_refresh();
                        return true;
                    }
                    let caret = s.ime_caret;
                    let len = s.ime_len;
                    let mut i = caret - 1;
                    while i < len {
                        s.ime_input[i] = s.ime_input[i + 1];
                        i += 1;
                    }
                    s.ime_caret -= 1;
                    s.ime_len -= 1;
                    ime_search();
                    return true;
                }
                KEY_DELETE => {
                    if s.ime_caret < s.ime_len {
                        if s.ime_caret < pinyin_fixed_bytes() {
                            pinyin_reset();
                        }
                        let caret = s.ime_caret;
                        let len = s.ime_len;
                        let mut i = caret;
                        while i < len {
                            s.ime_input[i] = s.ime_input[i + 1];
                            i += 1;
                        }
                        s.ime_len -= 1;
                        ime_search();
                    }
                    return true;
                }
                KEY_LEFT => {
                    if s.ime_caret > 0 {
                        s.ime_caret -= 1;
                    }
                    if s.ime_caret < pinyin_fixed_bytes() {
                        pinyin_reset();
                        ime_search();
                    }
                    return true;
                }
                KEY_RIGHT => {
                    if s.ime_caret < s.ime_len {
                        s.ime_caret += 1;
                    }
                    return true;
                }
                KEY_HOME => {
                    s.ime_caret = 0;
                    pinyin_reset();
                    ime_search();
                    return true;
                }
                KEY_END => {
                    s.ime_caret = s.ime_len;
                    return true;
                }
                KEY_UP => {
                    if s.ime_selected > 0 {
                        s.ime_selected -= 1;
                    } else {
                        ime_page_move(-1);
                    }
                    return true;
                }
                KEY_DOWN => {
                    if s.ime_selected + 1 < s.ime_visible {
                        s.ime_selected += 1;
                    } else {
                        ime_page_move(1);
                    }
                    return true;
                }
                KEY_TAB => {
                    if s.ime_visible != 0 {
                        let step = if shift { s.ime_visible - 1 } else { 1 };
                        s.ime_selected = (s.ime_selected + step) % s.ime_visible;
                    }
                    return true;
                }
                KEY_PAGEUP | KEY_MINUS => {
                    ime_page_move(-1);
                    return true;
                }
                KEY_PAGEDOWN | KEY_EQUAL => {
                    ime_page_move(1);
                    return true;
                }
                KEY_SPACE => {
                    ime_choose(s.ime_selected);
                    return true;
                }
                KEY_ENTER | KEY_KPENTER => {
                    let len = s.ime_len;
                    let mut out = [0u8; 40];
                    for i in 0..len {
                        out[i] = s.ime_input[i];
                    }
                    ttywrite(&out[..len]);
                    ime_clear();
                    return true;
                }
                _ => {}
            }
            if u >= b'1' && u <= b'5' {
                ime_choose((u - b'1') as i32);
                return true;
            }
            if u >= b'0' && u <= b'9' {
                return true;
            }
            if u >= 0x20 && u < 0x7f {
                if !ime_choose(0) {
                    return true;
                }
            } else {
                ime_clear();
                return false;
            }
        }
        if let Some(full) = ime_punctuation(u) {
            ttywrite(full);
            return true;
        }
        false
    }
}

/* ---- canvas helpers for overlays (unifont text drawing) ---- */

unsafe fn canvas_fill(x: i32, y: i32, w: i32, h: i32, color: u16) {
    let canvas = ptr::addr_of_mut!(CANVAS) as *mut u16;
    let x0 = x.max(0);
    let y0 = y.max(0);
    let x1 = (x + w).min(FB_W as i32);
    let y1 = (y + h).min(FB_H as i32);
    let mut yy = y0;
    while yy < y1 {
        let row = canvas.add((yy as usize) * FB_W);
        let mut xx = x0;
        while xx < x1 {
            *row.add(xx as usize) = color;
            xx += 1;
        }
        yy += 1;
    }
}

unsafe fn canvas_text(text: &[u8], orig_x: i32, orig_y: i32, color: u16, font: u8) {
    let mut x = orig_x;
    let mut y = orig_y;
    let mut i = 0usize;
    let fw = font_cw(font) as i32;
    let fh = font_ch(font) as i32;
    while i < text.len() {
        let (u, n) = decode_utf8(&text[i..]);
        i += n;
        if u == b'\n' as u32 {
            x = orig_x;
            y += font_line_h(font);
            continue;
        }
        if u == b'\r' as u32 {
            continue;
        }
        let w = (unicode_width(u) as i32) * fw;
        let canvas = ptr::addr_of_mut!(CANVAS) as *mut u16;
        if font == FONT_UNICODE || u >= 0x80 {
            let (bmp, sw) = font_glyph(u);
            if !bmp.is_null() && sw != 0 {
                let rows = sw / 8;
                for gy in 0..fh {
                    let py = y + gy;
                    if py < 0 || py >= FB_H as i32 {
                        continue;
                    }
                    let sy = (gy as usize) * 16 / (fh as usize);
                    let row = canvas.add((py as usize) * FB_W);
                    for gx in 0..w {
                        let px = x + gx;
                        if px < 0 || px >= FB_W as i32 {
                            continue;
                        }
                        let sx = (gx as usize) * sw / (w as usize);
                        let byte = *bmp.add(sy * rows + sx / 8);
                        if byte & (0x80 >> (sx % 8)) != 0 {
                            *row.add(px as usize) = color;
                        }
                    }
                }
            } else {
                for gy in 0..fh {
                    let py = y + gy;
                    if py < 0 || py >= FB_H as i32 {
                        continue;
                    }
                    let row = canvas.add((py as usize) * FB_W);
                    for gx in 0..w {
                        let px = x + gx;
                        if px < 0 || px >= FB_W as i32 {
                            continue;
                        }
                        let ink = gx > 0
                            && gx < w - 1
                            && gy > 0
                            && gy < fh - 1
                            && (gx == 1 || gx == w - 2 || gy == 1 || gy == fh - 2);
                        if ink {
                            *row.add(px as usize) = color;
                        }
                    }
                }
            }
        } else if font == FONT_CONSOLE {
            let g = &tables::CONSOLE_FONT[((u as usize) & 0xff) * 11..][..11];
            for gy in 0..fh.min(11) {
                let py = y + gy;
                if py < 0 || py >= FB_H as i32 {
                    continue;
                }
                let row = canvas.add((py as usize) * FB_W);
                for gx in 0..w.min(6) {
                    let px = x + gx;
                    if px < 0 || px >= FB_W as i32 {
                        continue;
                    }
                    if g[gy as usize] & (0x80 >> gx) != 0 {
                        *row.add(px as usize) = color;
                    }
                }
            }
        } else {
            let g = &tables::EMBEDDED_FONT[((u as usize) & 0x7f) * 8..][..8];
            for gy in 0..fh.min(6) {
                let py = y + gy;
                if py < 0 || py >= FB_H as i32 {
                    continue;
                }
                let row = canvas.add((py as usize) * FB_W);
                for gx in 0..w.min(6) {
                    let px = x + gx;
                    if px < 0 || px >= FB_W as i32 {
                        continue;
                    }
                    if g[gy as usize] & (0x80 >> gx) != 0 {
                        *row.add(px as usize) = color;
                    }
                }
            }
        }
        x += w;
    }
}

fn text_width(text: &[u8], font: u8) -> i32 {
    let mut w = 0i32;
    let mut i = 0usize;
    let fw = font_cw(font) as i32;
    while i < text.len() {
        let (u, n) = decode_utf8(&text[i..]);
        i += n;
        if u == b'\n' as u32 || u == b'\r' as u32 {
            continue;
        }
        w += (unicode_width(u) as i32) * fw;
    }
    w
}

fn cstr_slice(buf: &[u8]) -> &[u8] {
    let n = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    &buf[..n]
}

/* Truncate UTF-8 text to max_w pixels, appending "…" like ime.c fit(). */
fn fit_text(src: &[u8], max_w: i32, out: &mut [u8], font: u8) -> usize {
    let mut len = src.len();
    if len >= out.len() {
        len = out.len() - 1;
        while len > 0 && (src[len] & 0xc0) == 0x80 {
            len -= 1;
        }
    }
    out[..len].copy_from_slice(&src[..len]);
    out[len] = 0;
    if text_width(&out[..len], font) <= max_w {
        return len;
    }
    while len > 0 {
        len -= 1;
        while len > 0 && (out[len] & 0xc0) == 0x80 {
            len -= 1;
        }
        out[len] = 0;
        if text_width(&out[..len], font) + 8 <= max_w {
            break;
        }
    }
    let ell = "…".as_bytes();
    if len + ell.len() < out.len() {
        out[len..len + ell.len()].copy_from_slice(ell);
        len += ell.len();
        out[len] = 0;
        len
    } else {
        len
    }
}

fn fmt_int(buf: &mut [u8], l: usize, mut v: u64) -> usize {
    let mut tmp = [0u8; 24];
    let mut n = 0usize;
    loop {
        tmp[n] = b'0' + (v % 10) as u8;
        n += 1;
        v /= 10;
        if v == 0 {
            break;
        }
    }
    let mut l = l;
    while n > 0 {
        n -= 1;
        if l < buf.len() {
            buf[l] = tmp[n];
            l += 1;
        }
    }
    l
}

/* Compute the IME panel geometry (and whether it is visible). */
fn ime_panel_rect() -> Option<(i32, i32, i32, i32)> {
    unsafe {
        let s = st();
        if !s.ime_enabled && !s.ime_error {
            return None;
        }
        let max_w = FB_W as i32 - 8;
        let cur_x = s.cx.max(0) * cell_w() as i32;
        let cur_y = s.cy.max(0) * cell_h() as i32;
        if s.ime_len == 0 || s.ime_error {
            let label: &[u8] = if s.ime_error {
                b"Pinyin dictionary unavailable"
            } else {
                "拼音   Shift 中/英".as_bytes()
            };
            let mut pw = 40 + text_width(label, FONT_UNICODE);
            if pw > max_w {
                pw = max_w;
            }
            let ph = 28;
            let mut x = cur_x;
            if x + pw > FB_W as i32 - 4 {
                x = FB_W as i32 - pw - 4;
            }
            if x < 4 {
                x = 4;
            }
            let mut y = cur_y + cell_h() as i32 + 2;
            if y + ph > FB_H as i32 - 4 {
                y = cur_y - ph - 2;
            }
            if y < 4 {
                y = 4;
            }
            return Some((x, y, pw, ph));
        }
        /* composing: compute candidate row layout */
        let mut entries = [[0u8; TEXT_MAX]; 5];
        let mut widths = [0i32; 5];
        let mut sum = 0i32;
        for i in 0..s.ime_visible as usize {
            let mut cand = [0u8; TEXT_MAX];
            fit_text(cstr_slice(&s.ime_cands[i]), max_w / 2 - 40, &mut cand, FONT_UNICODE);
            let clen = cstr_slice(&cand).len();
            entries[i][0] = b'1' + i as u8;
            entries[i][1] = b' ';
            let cp = clen.min(TEXT_MAX - 3);
            entries[i][2..2 + cp].copy_from_slice(&cand[..cp]);
            entries[i][2 + cp] = 0;
            widths[i] = text_width(cstr_slice(&entries[i]), FONT_UNICODE) + 16;
            sum += widths[i];
        }
        let mut pw = sum + 12;
        let preedit_w = 44 + text_width(cstr_slice(&s.ime_preedit), FONT_UNICODE);
        if pw < preedit_w {
            pw = preedit_w;
        }
        if pw < 288 {
            pw = 288;
        }
        if pw > max_w {
            pw = max_w;
        }
        let mut cx = 6i32;
        let mut cy = 30i32;
        for i in 0..s.ime_visible as usize {
            if cx + widths[i] > pw - 6 && cx > 6 {
                cx = 6;
                cy += 24;
            }
            cx += widths[i];
        }
        let ph = cy + 48;
        let mut x = cur_x;
        if x + pw > FB_W as i32 - 4 {
            x = FB_W as i32 - pw - 4;
        }
        if x < 4 {
            x = 4;
        }
        let mut y = cur_y + cell_h() as i32 + 2;
        if y + ph > FB_H as i32 - 4 {
            y = cur_y - ph - 2;
        }
        if y < 4 {
            y = 4;
        }
        Some((x, y, pw + 2, ph + 2))
    }
}

unsafe fn box_fill(x: i32, y: i32, w: i32, h: i32, color: u16) {
    canvas_fill(x, y, w, h, color);
}

unsafe fn draw_ime_overlay() {
    let s = st();
    if !s.ime_enabled && !s.ime_error {
        return;
    }
    let white = rgb(255, 255, 255);
    let black = rgb(36, 40, 46);
    let blue = rgb(53, 115, 209);
    let gray = rgb(205, 210, 218);
    let muted = rgb(105, 113, 125);
    let max_w = FB_W as i32 - 8;
    let cur_x = s.cx.max(0) * cell_w() as i32;
    let cur_y = s.cy.max(0) * cell_h() as i32;

    if s.ime_len == 0 || s.ime_error {
        let label: &[u8] = if s.ime_error {
            b"Pinyin dictionary unavailable"
        } else {
            "拼音   Shift 中/英".as_bytes()
        };
        let mut pw = 40 + text_width(label, FONT_UNICODE);
        if pw > max_w {
            pw = max_w;
        }
        let ph = 28;
        let mut x = cur_x;
        if x + pw > FB_W as i32 - 4 {
            x = FB_W as i32 - pw - 4;
        }
        if x < 4 {
            x = 4;
        }
        let mut y = cur_y + cell_h() as i32 + 2;
        if y + ph > FB_H as i32 - 4 {
            y = cur_y - ph - 2;
        }
        if y < 4 {
            y = 4;
        }
        box_fill(x, y, pw, ph, gray);
        box_fill(x + 1, y + 1, pw - 2, ph - 2, white);
        box_fill(x + 4, y + 4, 24, 20, blue);
        canvas_text("中".as_bytes(), x + 8, y + 6, white, FONT_UNICODE);
        let mut shown = [0u8; TEXT_MAX];
        fit_text(label, pw - 38, &mut shown, FONT_UNICODE);
        canvas_text(cstr_slice(&shown), x + 34, y + 6, black, FONT_UNICODE);
        return;
    }

    let mut entries = [[0u8; TEXT_MAX]; 5];
    let mut widths = [0i32; 5];
    let mut col = [0i32; 5];
    let mut row = [0i32; 5];
    let mut sum = 0i32;
    for i in 0..s.ime_visible as usize {
        let mut cand = [0u8; TEXT_MAX];
        fit_text(cstr_slice(&s.ime_cands[i]), max_w / 2 - 40, &mut cand, FONT_UNICODE);
        let clen = cstr_slice(&cand).len();
        entries[i][0] = b'1' + i as u8;
        entries[i][1] = b' ';
        let cp = clen.min(TEXT_MAX - 3);
        entries[i][2..2 + cp].copy_from_slice(&cand[..cp]);
        entries[i][2 + cp] = 0;
        widths[i] = text_width(cstr_slice(&entries[i]), FONT_UNICODE) + 16;
        sum += widths[i];
    }
    let mut pw = sum + 12;
    let preedit_w = 44 + text_width(cstr_slice(&s.ime_preedit), FONT_UNICODE);
    if pw < preedit_w {
        pw = preedit_w;
    }
    if pw < 288 {
        pw = 288;
    }
    if pw > max_w {
        pw = max_w;
    }
    let mut cx = 6i32;
    let mut cy = 30i32;
    for i in 0..s.ime_visible as usize {
        if cx + widths[i] > pw - 6 && cx > 6 {
            cx = 6;
            cy += 24;
        }
        col[i] = cx;
        row[i] = cy;
        cx += widths[i];
    }
    let ph = cy + 48;
    let mut x = cur_x;
    if x + pw > FB_W as i32 - 4 {
        x = FB_W as i32 - pw - 4;
    }
    if x < 4 {
        x = 4;
    }
    let mut y = cur_y + cell_h() as i32 + 2;
    if y + ph > FB_H as i32 - 4 {
        y = cur_y - ph - 2;
    }
    if y < 4 {
        y = 4;
    }

    box_fill(x + 2, y + 2, pw, ph, gray);
    box_fill(x, y, pw, ph, gray);
    box_fill(x + 1, y + 1, pw - 2, ph - 2, white);
    box_fill(x + 4, y + 4, 24, 20, blue);
    canvas_text("中".as_bytes(), x + 8, y + 6, white, FONT_UNICODE);
    let mut shown = [0u8; TEXT_MAX];
    fit_text(cstr_slice(&s.ime_preedit), pw - 44, &mut shown, FONT_UNICODE);
    canvas_text(cstr_slice(&shown), x + 34, y + 6, black, FONT_UNICODE);
    let caret = (pinyin_fixed() as i32) * 16
        + (s.ime_caret as i32 - pinyin_fixed_bytes() as i32) * 8;
    if caret >= 0 && caret <= pw - 44 {
        box_fill(x + 34 + caret, y + 5, 1, 17, blue);
    }
    box_fill(x + 6, y + 27, pw - 12, 1, gray);
    if s.ime_visible == 0 {
        canvas_text("请检查拼音；Enter 输入原文".as_bytes(), x + 12, y + 34, muted, FONT_UNICODE);
    }
    for i in 0..s.ime_visible as usize {
        if i as i32 == s.ime_selected {
            box_fill(x + col[i], y + row[i], widths[i] - 3, 22, blue);
        }
        canvas_text(
            cstr_slice(&entries[i]),
            x + col[i] + 6,
            y + row[i] + 3,
            if i as i32 == s.ime_selected { white } else { black },
            FONT_UNICODE,
        );
    }
    box_fill(x + 6, y + ph - 23, pw - 12, 1, gray);
    let mut footer = [0u8; 100];
    let mut l = 0usize;
    l = fmt_int(&mut footer, l, (s.ime_page + 1) as u64);
    footer[l] = b'/';
    l += 1;
    let pages = if s.ime_total != 0 {
        (s.ime_total + PAGE_SIZE as usize - 1) / PAGE_SIZE as usize
    } else {
        1
    };
    l = fmt_int(&mut footer, l, pages as u64);
    let tail = if s.ime_punct {
        "  空格选词  -/=翻页  。，"
    } else {
        "  空格选词  -/=翻页  .,"
    };
    let tb = tail.as_bytes();
    for &c in tb {
        if l < footer.len() {
            footer[l] = c;
            l += 1;
        }
    }
    fit_text(&footer[..l], pw - 16, &mut shown, FONT_UNICODE);
    canvas_text(cstr_slice(&shown), x + 8, y + ph - 19, muted, FONT_UNICODE);
}

const HELP_TEXT: &str = "How to use (physical keyboard):\n SHIFT tap / Ctrl+Space: Chinese/English\n SHIFT+key: uppercase/symbol   F1: this help\n Ctrl+Alt+F: switch font   ESC: to program\nPinyin: a-z; \' or v separates syllables\n SPACE/1-5: choose   -/=: page   ESC: cancel\n\nCheatsheet:\n TAB: complete path   UP/DOWN: history\n pwd | ls -l | cd <d> | cp/mv <f> <d> | rm [-rf] <f>\n top | more <f> | file <f> | grep <pat> <f>\n opkg install/remove <pkg>\n";

unsafe fn draw_help_overlay() {
    let bg = rgb(64, 64, 64);
    let title_c = rgb(255, 255, 128);
    let text_c = rgb(128, 255, 128);
    canvas_fill(0, 0, FB_W as i32, FB_H as i32, bg);
    let font = st().font;
    canvas_text(
        b"SDL Terminal by Benob, based on st-sdl",
        42,
        10,
        title_c,
        font,
    );
    canvas_text(HELP_TEXT.as_bytes(), 8, 28, text_c, font);
}

/* Soft-float libm log() for the prebuilt soft-float pinyin engine
 * (musl-cross libm.a is hard-float and would SIGILL on the JZ4750). */
#[no_mangle]
pub extern "C" fn log(x: f64) -> f64 {
    if x <= 0.0 {
        return f64::from_bits(0x7ff8_0000_0000_0000); /* NaN */
    }
    let bits = x.to_bits();
    let mut exp = ((bits >> 52) & 0x7ff) as i64 - 1023;
    let mut mant = f64::from_bits((bits & 0x000f_ffff_ffff_ffff) | 0x3ff0_0000_0000_0000);
    if mant > 1.4142135623730951 {
        mant *= 0.5;
        exp += 1;
    }
    let y = (mant - 1.0) / (mant + 1.0);
    let y2 = y * y;
    let mut term = y;
    let mut sum = y;
    let mut k = 3i32;
    while k < 40 {
        term *= y2;
        sum += term / (k as f64);
        k += 2;
    }
    2.0 * sum + (exp as f64) * 0.6931471805599453
}

/* uClibc-style assert() helper referenced by the prebuilt soft-float
 * libgooglepinyin archive (musl only provides __assert_fail). */
#[no_mangle]
pub extern "C" fn __assert(
    _assertion: *const c_char,
    _file: *const c_char,
    _line: c_uint,
    _func: *const c_char,
) -> ! {
    unsafe {
        write_fd(2, b"assertion failed\n");
        libc::abort();
    }
}

/* ------------------------------------------------------------------ */
/* Rendering                                                           */
/* ------------------------------------------------------------------ */

unsafe fn compute_colors(cell: Cell, cursor: bool) -> (u16, u16) {
    let s = st();
    let mode_reverse = s.modes & MODE_REVERSE != 0;
    let mut fgi: u16;
    let mut bgi: u16;
    let mut mode: u16;
    if cursor {
        mode = cell.mode & ATTR_WIDE;
        if mode_reverse {
            mode |= ATTR_REVERSE;
            fgi = DEFAULT_CS;
            bgi = DEFAULT_FG;
        } else {
            fgi = DEFAULT_BG;
            bgi = DEFAULT_CS;
        }
    } else {
        mode = cell.mode;
        fgi = cell.fg;
        bgi = cell.bg;
    }
    if mode & ATTR_BOLD != 0 {
        if fgi <= 7 {
            fgi += 8;
        } else if (16..=195).contains(&fgi) {
            fgi += 36;
        } else if (232..=251).contains(&fgi) {
            fgi += 4;
        }
    }
    let mut fg_inv = false;
    let mut bg_inv = false;
    if mode_reverse {
        if fgi == DEFAULT_FG {
            fgi = DEFAULT_BG;
        } else {
            fg_inv = true;
        }
        if bgi == DEFAULT_BG {
            bgi = DEFAULT_FG;
        } else {
            bg_inv = true;
        }
    }
    let pal = ptr::addr_of!(PAL565) as *const u16;
    let mut fg = *pal.add(fgi.min(257) as usize);
    let mut bg = *pal.add(bgi.min(257) as usize);
    if fg_inv {
        fg = !fg;
    }
    if bg_inv {
        bg = !bg;
    }
    if mode & ATTR_REVERSE != 0 {
        core::mem::swap(&mut fg, &mut bg);
    }
    (fg, bg)
}

unsafe fn render_cell(x: usize, y: usize, cursor: bool) {
    let cell = cell_at(x, y);
    if cell.mode & ATTR_WDUMMY != 0 {
        return;
    }
    let wide = cell.mode & ATTR_WIDE != 0 && x + 1 < ncols() && cell_at(x + 1, y).mode & ATTR_WDUMMY != 0;
    let cw = if wide { 2 } else { 1 };
    let (fg, bg) = compute_colors(cell, cursor);
    let x0 = x * cell_w();
    let y0 = y * cell_h();
    let w = cw * cell_w();
    let canvas = ptr::addr_of_mut!(CANVAS) as *mut u16;
    for yy in 0..cell_h() {
        let row = canvas.add((y0 + yy) * FB_W + x0);
        for xx in 0..w {
            *row.add(xx) = bg;
        }
    }
    let font = st().font;
    let (bmp, sw) = font_glyph(cell.ch);
    let h = cell_h();
    if font == FONT_UNICODE || cell.ch >= 0x80 {
        if !bmp.is_null() && sw != 0 {
            let rows = sw / 8;
            for gy in 0..h {
                let sy = gy * 16 / h;
                let row = canvas.add((y0 + gy) * FB_W + x0);
                for gx in 0..w {
                    let sx = gx * sw / w;
                    let byte = *bmp.add(sy * rows + sx / 8);
                    if byte & (0x80 >> (sx % 8)) != 0 {
                        *row.add(gx) = fg;
                    }
                }
            }
        } else {
            /* visible missing-glyph box, like C draw_unicode */
            for gy in 0..h {
                let row = canvas.add((y0 + gy) * FB_W + x0);
                for gx in 0..w {
                    let ink = gx > 0
                        && gx < w - 1
                        && gy > 0
                        && gy < h - 1
                        && (gx == 1 || gx == w - 2 || gy == 1 || gy == h - 2);
                    if ink {
                        *row.add(gx) = fg;
                    }
                }
            }
        }
    } else if font == FONT_CONSOLE {
        let g = &tables::CONSOLE_FONT[(cell.ch as usize & 0xff) * 11..][..11];
        let gh = h.min(11);
        let gwc = w.min(6);
        for gy in 0..gh {
            let row = canvas.add((y0 + gy) * FB_W + x0);
            for gx in 0..gwc {
                if g[gy] & (0x80 >> gx) != 0 {
                    *row.add(gx) = fg;
                }
            }
        }
    } else {
        let idx = (cell.ch as usize) & 0x7f;
        let g = &tables::EMBEDDED_FONT[idx * 8..][..8];
        let gh = h.min(6);
        let gwc = w.min(6);
        for gy in 0..gh {
            let row = canvas.add((y0 + gy) * FB_W + x0);
            for gx in 0..gwc {
                if g[gy] & (0x80 >> gx) != 0 {
                    *row.add(gx) = fg;
                }
            }
        }
    }
    if cell.mode & ATTR_UNDERLINE != 0 && !cursor {
        let row = canvas.add((y0 + cell_h() - 1) * FB_W + x0);
        for gx in 0..w {
            *row.add(gx) = fg;
        }
    }
}

unsafe fn restore_rect_cells(x: i32, y: i32, w: i32, h: i32) {
    let cx0 = (x.max(0) / cell_w() as i32) as usize;
    let cx1 = (((x + w).min(FB_W as i32) + cell_w() as i32 - 1) / cell_w() as i32)
        .clamp(0, ncols() as i32) as usize;
    let cy0 = (y.max(0) / cell_h() as i32) as usize;
    let cy1 = (((y + h).min(FB_H as i32) + cell_h() as i32 - 1) / cell_h() as i32)
        .clamp(0, nrows() as i32) as usize;
    for cy in cy0..cy1 {
        for cx in cx0..cx1 {
            mark(cx, cy);
        }
    }
}

unsafe fn flush_rect(x: i32, y: i32, w: i32, h: i32) {
    let s = st();
    if s.fb_mem.is_null() {
        return;
    }
    let x0 = x.max(0);
    let y0 = y.max(0);
    let x1 = (x + w).min(FB_W as i32);
    let y1 = (y + h).min(FB_H as i32);
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    let canvas = ptr::addr_of!(CANVAS) as *const u16;
    let mut py = y0;
    while py < y1 {
        let src = canvas.add((py as usize) * FB_W + x0 as usize);
        let dst = s.fb_mem.add(
            (s.fb_origin_y + py as usize) * s.fb_line + (s.fb_origin_x + x0 as usize) * 2,
        ) as *mut u16;
        ptr::copy_nonoverlapping(src, dst, (x1 - x0) as usize);
        py += 1;
    }
}

unsafe fn render_all() {
    let s = st();
    let canvas = ptr::addr_of_mut!(CANVAS) as *mut u16;
    let dirty = ptr::addr_of_mut!(DIRTY) as *mut [[bool; MAX_COLS]; MAX_ROWS];

    /* Overlay (help page or IME candidate window) geometry for this frame. */
    let new_ov: Option<(i32, i32, i32, i32)> = if s.show_help {
        Some((0, 0, FB_W as i32, FB_H as i32))
    } else {
        ime_panel_rect()
    };
    if s.ov_valid {
        let same = match new_ov {
            Some(r) => r.0 == s.ov_x && r.1 == s.ov_y && r.2 == s.ov_w && r.3 == s.ov_h,
            None => false,
        };
        if !same {
            restore_rect_cells(s.ov_x, s.ov_y, s.ov_w, s.ov_h);
        }
    }
    let mut any_dirty = false;

    let cur_vis = !s.cursor_hidden;
    let mut cur_x = s.cx;
    let mut cur_y = s.cy;
    if cur_vis {
        let c = cell_at(cur_x.max(0) as usize, cur_y.max(0) as usize);
        if c.mode & ATTR_WDUMMY != 0 && cur_x > 0 {
            cur_x -= 1;
        }
        let c2 = cell_at(cur_x.max(0) as usize, cur_y.max(0) as usize);
        if c2.mode & ATTR_WIDE != 0 {
            (*dirty)[cur_y.max(0) as usize][cur_x.max(0) as usize] = true;
            if (cur_x as usize) + 1 < ncols() {
                (*dirty)[cur_y.max(0) as usize][(cur_x + 1) as usize] = true;
            }
        } else {
            (*dirty)[cur_y.max(0) as usize][cur_x.max(0) as usize] = true;
        }
    }
    if s.last_cur_valid {
        (*dirty)[s.last_cur_y.max(0) as usize][s.last_cur_x.max(0) as usize] = true;
        let c = cell_at(s.last_cur_x.max(0) as usize, s.last_cur_y.max(0) as usize);
        if c.mode & ATTR_WIDE != 0 && (s.last_cur_x as usize) + 1 < ncols() {
            (*dirty)[s.last_cur_y.max(0) as usize][(s.last_cur_x + 1) as usize] = true;
        }
    }

    for y in 0..nrows() {
        let mut minx = ncols();
        let mut maxx = 0usize;
        let mut any = false;
        for x in 0..ncols() {
            if (*dirty)[y][x] {
                if !any {
                    minx = x;
                    any = true;
                }
                maxx = x;
            }
        }
        if !any {
            continue;
        }
        any_dirty = true;
        for x in minx..=maxx {
            if !(*dirty)[y][x] {
                continue;
            }
            let is_cur = cur_vis && y as i32 == cur_y && x as i32 == cur_x;
            let cell = cell_at(x, y);
            if cell.mode & ATTR_WDUMMY != 0 {
                /* background of dummy half when cursor overlaps wide char */
                if is_cur || (cur_vis && y as i32 == cur_y && x > 0 && x as i32 - 1 == cur_x) {
                    let (_, bg) = compute_colors(cell, true);
                    let x0 = x * cell_w();
                    let y0 = y * cell_h();
                    for yy in 0..cell_h() {
                        let row = canvas.add((y0 + yy) * FB_W + x0);
                        for xx in 0..cell_w() {
                            *row.add(xx) = bg;
                        }
                    }
                } else {
                    render_cell(x, y, false);
                }
            } else {
                render_cell(x, y, is_cur);
            }
            (*dirty)[y][x] = false;
        }
        /* flush this row's span to the framebuffer */
        flush_row(y, minx, maxx);
    }
    s.last_cur_valid = cur_vis;
    s.last_cur_x = cur_x;
    s.last_cur_y = cur_y;

    let same_ov = s.ov_valid
        && match new_ov {
            Some(r) => r.0 == s.ov_x && r.1 == s.ov_y && r.2 == s.ov_w && r.3 == s.ov_h,
            None => false,
        };
    match new_ov {
        Some((ox, oy, ow, oh)) => {
            if !same_ov || any_dirty {
                if s.show_help {
                    draw_help_overlay();
                } else {
                    draw_ime_overlay();
                }
                flush_rect(ox, oy, ow, oh);
                s.ov_valid = true;
                s.ov_x = ox;
                s.ov_y = oy;
                s.ov_w = ow;
                s.ov_h = oh;
            }
        }
        None => {
            s.ov_valid = false;
        }
    }
}

unsafe fn flush_row(y: usize, minx: usize, maxx: usize) {
    let s = st();
    if s.fb_mem.is_null() {
        return;
    }
    let full_span = minx == 0 && maxx + 1 >= ncols();
    let x0 = minx * cell_w();
    let x1 = ((maxx + 1) * cell_w()).min(FB_W);
    let canvas = ptr::addr_of!(CANVAS) as *const u16;
    for py in 0..cell_h() {
        let yy = y * cell_h() + py;
        let src = canvas.add(yy * FB_W + x0);
        let dst = s.fb_mem.add(
            (s.fb_origin_y + yy) * s.fb_line + (s.fb_origin_x + x0) * 2,
        ) as *mut u16;
        ptr::copy_nonoverlapping(src, dst, x1 - x0);
        let _ = full_span;
    }
}

/* ------------------------------------------------------------------ */
/* Framebuffer / console                                               */
/* ------------------------------------------------------------------ */

unsafe fn fb_init() -> bool {
    let s = st();
    let fd = libc::open(b"/dev/fb0\0".as_ptr() as *const c_char, libc::O_RDWR);
    if fd < 0 {
        return false;
    }
    let mut var: FbVar = core::mem::zeroed();
    let mut fix: FbFix = core::mem::zeroed();
    if libc::ioctl(fd, FBIOGET_VSCREENINFO as _, &mut var as *mut FbVar as *mut c_void) < 0
        || libc::ioctl(fd, FBIOGET_FSCREENINFO as _, &mut fix as *mut FbFix as *mut c_void) < 0
    {
        libc::close(fd);
        return false;
    }
    if var.bits_per_pixel != 16 || var.xres < FB_W as u32 || var.yres < FB_H as u32 {
        libc::close(fd);
        return false;
    }
    let mut size = fix.smem_len as usize;
    if size == 0 {
        size = fix.line_length as usize * var.yres_virtual as usize;
    }
    let mem = libc::mmap(
        ptr::null_mut(),
        size,
        libc::PROT_READ | libc::PROT_WRITE,
        libc::MAP_SHARED,
        fd,
        0,
    );
    if mem == libc::MAP_FAILED {
        libc::close(fd);
        return false;
    }
    s.fb_fd = fd;
    s.fb_mem = mem as *mut u8;
    s.fb_size = size;
    s.fb_line = fix.line_length as usize;
    s.fb_bpp = 16;
    s.fb_origin_x = (var.xres as usize - FB_W) / 2;
    s.fb_origin_y = (var.yres as usize - FB_H) / 2;
    true
}

unsafe fn fb_fill_black() {
    let s = st();
    if s.fb_mem.is_null() {
        return;
    }
    ptr::write_bytes(s.fb_mem, 0, s.fb_size);
}

fn console_graphics(on: bool) {
    let s = unsafe { st() };
    unsafe {
        if on {
            if s.console_tty_fd < 0 {
                s.console_tty_fd = libc::open(
                    b"/dev/tty0\0".as_ptr() as *const c_char,
                    libc::O_RDWR | libc::O_NOCTTY,
                );
            }
            if s.console_tty_fd >= 0 {
                write_fd(s.console_tty_fd, b"\x1b[?25l");
                libc::ioctl(s.console_tty_fd, KDSETMODE as _, KD_GRAPHICS as libc::c_ulong);
            }
        } else if s.console_tty_fd >= 0 {
            libc::ioctl(s.console_tty_fd, KDSETMODE as _, KD_TEXT as libc::c_ulong);
            write_fd(s.console_tty_fd, b"\x1b[?25h");
            libc::close(s.console_tty_fd);
            s.console_tty_fd = -1;
        }
    }
}

fn fb_close() {
    let s = unsafe { st() };
    unsafe {
        if !s.fb_mem.is_null() {
            libc::munmap(s.fb_mem as *mut c_void, s.fb_size);
            s.fb_mem = ptr::null_mut();
        }
        if s.fb_fd >= 0 {
            libc::close(s.fb_fd);
            s.fb_fd = -1;
        }
    }
}

/* ------------------------------------------------------------------ */
/* Keyboard                                                            */
/* ------------------------------------------------------------------ */

fn key_char(code: u16, shift: bool) -> u8 {
    let s = unsafe { st() };
    let upper = shift ^ s.caps;
    let (base, sh): (u8, u8) = match code {
        KEY_1 => (b'1', b'!'),
        KEY_2 => (b'2', b'@'),
        KEY_3 => (b'3', b'#'),
        KEY_4 => (b'4', b'$'),
        KEY_5 => (b'5', b'%'),
        KEY_6 => (b'6', b'^'),
        KEY_7 => (b'7', b'&'),
        KEY_8 => (b'8', b'*'),
        KEY_9 => (b'9', b'('),
        KEY_0 => (b'0', b')'),
        KEY_MINUS => (b'-', b'_'),
        KEY_EQUAL => (b'=', b'+'),
        KEY_Q => (b'q', b'Q'),
        KEY_W => (b'w', b'W'),
        KEY_E => (b'e', b'E'),
        KEY_R => (b'r', b'R'),
        KEY_T => (b't', b'T'),
        KEY_Y => (b'y', b'Y'),
        KEY_U => (b'u', b'U'),
        KEY_I => (b'i', b'I'),
        KEY_O => (b'o', b'O'),
        KEY_P => (b'p', b'P'),
        KEY_LEFTBRACE => (b'[', b'{'),
        KEY_RIGHTBRACE => (b']', b'}'),
        KEY_A => (b'a', b'A'),
        KEY_S => (b's', b'S'),
        KEY_D => (b'd', b'D'),
        KEY_F => (b'f', b'F'),
        KEY_G => (b'g', b'G'),
        KEY_H => (b'h', b'H'),
        KEY_J => (b'j', b'J'),
        KEY_K => (b'k', b'K'),
        KEY_L => (b'l', b'L'),
        KEY_SEMICOLON => (b';', b':'),
        KEY_APOSTROPHE => (b'\'', b'"'),
        KEY_GRAVE => (b'`', b'~'),
        KEY_BACKSLASH => (b'\\', b'|'),
        KEY_Z => (b'z', b'Z'),
        KEY_X => (b'x', b'X'),
        KEY_C => (b'c', b'C'),
        KEY_V => (b'v', b'V'),
        KEY_B => (b'b', b'B'),
        KEY_N => (b'n', b'N'),
        KEY_M => (b'm', b'M'),
        KEY_COMMA => (b',', b'<'),
        KEY_DOT => (b'.', b'>'),
        KEY_SLASH => (b'/', b'?'),
        KEY_SPACE => (b' ', b' '),
        KEY_KPASTERISK => (b'*', b'*'),
        KEY_KPPLUS => (b'+', b'+'),
        KEY_KPMINUS => (b'-', b'-'),
        KEY_KPDOT => (b'.', b'.'),
        KEY_KPSLASH => (b'/', b'/'),
        KEY_KP0 => (b'0', b'0'),
        KEY_KP1 => (b'1', b'1'),
        KEY_KP2 => (b'2', b'2'),
        KEY_KP3 => (b'3', b'3'),
        KEY_KP4 => (b'4', b'4'),
        KEY_KP5 => (b'5', b'5'),
        KEY_KP6 => (b'6', b'6'),
        KEY_KP7 => (b'7', b'7'),
        KEY_KP8 => (b'8', b'8'),
        KEY_KP9 => (b'9', b'9'),
        _ => return 0,
    };
    if upper {
        sh
    } else {
        base
    }
}

fn ctrl_code(c: u8) -> u8 {
    match c {
        b'a'..=b'z' => c - b'a' + 1,
        b'A'..=b'Z' => c - b'A' + 1,
        b'@' => 0,
        b'[' => 0x1b,
        b'\\' => 0x1c,
        b']' => 0x1d,
        b'^' => 0x1e,
        b'_' => 0x1f,
        b'?' => 0x7f,
        _ => 0,
    }
}

fn is_repeatable_key(code: u16) -> bool {
    !matches!(
        code,
        KEY_LEFTSHIFT
            | KEY_RIGHTSHIFT
            | KEY_LEFTCTRL
            | KEY_RIGHTCTRL
            | KEY_LEFTALT
            | KEY_RIGHTALT
            | KEY_CAPSLOCK
            | KEY_NUMLOCK
    )
}

fn emit_key_normal(code: u16, shift: bool, ctrl: bool, alt: bool) {
    unsafe {
        let s = st();
        let app = s.modes & MODE_APPKEYPAD != 0;
        let mut buf = [0u8; 32];
        let mut l = 0usize;
        match code {
            KEY_ENTER | KEY_KPENTER => {
                if alt {
                    buf[l] = 0x1b;
                    l += 1;
                }
                if s.modes & MODE_CRLF != 0 {
                    buf[l] = b'\r';
                    buf[l + 1] = b'\n';
                    l += 2;
                } else {
                    buf[l] = b'\r';
                    l += 1;
                }
            }
            KEY_BACKSPACE => {
                if alt {
                    buf[l] = 0x1b;
                    l += 1;
                }
                buf[l] = 0x7f;
                l += 1;
            }
            KEY_TAB => {
                if shift {
                    for &c in b"\x1b[Z" {
                        buf[l] = c;
                        l += 1;
                    }
                } else {
                    buf[l] = b'\t';
                    l += 1;
                }
            }
            KEY_ESC => {
                buf[l] = 0x1b;
                l += 1;
            }
            KEY_UP | KEY_DOWN | KEY_RIGHT | KEY_LEFT => {
                let letter = match code {
                    KEY_UP => b'A',
                    KEY_DOWN => b'B',
                    KEY_RIGHT => b'C',
                    _ => b'D',
                };
                if alt || ctrl {
                    for &c in b"\x1b[1;" {
                        buf[l] = c;
                        l += 1;
                    }
                    /* xterm modifier parameter: 1 + shift + 2*alt + 4*ctrl
                     * (e.g. Ctrl+Left -> ESC[1;5D, Alt+Left -> ESC[1;3D). */
                    buf[l] = b'0'
                        + (1 + if shift { 1 } else { 0 }
                            + if alt { 2 } else { 0 }
                            + if ctrl { 4 } else { 0 });
                    l += 1;
                    buf[l] = letter;
                    l += 1;
                } else if shift {
                    for &c in b"\x1b[" {
                        buf[l] = c;
                        l += 1;
                    }
                    buf[l] = letter - b'A' + b'a';
                    l += 1;
                } else if app {
                    buf[l] = 0x1b;
                    buf[l + 1] = b'O';
                    buf[l + 2] = letter;
                    l += 3;
                } else {
                    buf[l] = 0x1b;
                    buf[l + 1] = b'[';
                    buf[l + 2] = letter;
                    l += 3;
                }
            }
            KEY_INSERT | KEY_DELETE | KEY_HOME | KEY_END | KEY_PAGEUP | KEY_PAGEDOWN => {
                if alt {
                    buf[l] = 0x1b;
                    l += 1;
                }
                let seq: &[u8] = match code {
                    KEY_INSERT => b"\x1b[2~",
                    KEY_DELETE => b"\x1b[3~",
                    KEY_HOME => b"\x1b[1~",
                    KEY_END => b"\x1b[4~",
                    KEY_PAGEUP => b"\x1b[5~",
                    _ => b"\x1b[6~",
                };
                for &c in seq {
                    buf[l] = c;
                    l += 1;
                }
            }
            KEY_F1 | KEY_F2 | KEY_F3 | KEY_F4 => {
                if alt {
                    buf[l] = 0x1b;
                    l += 1;
                }
                buf[l] = 0x1b;
                buf[l + 1] = b'O';
                buf[l + 2] = match code {
                    KEY_F1 => b'P',
                    KEY_F2 => b'Q',
                    KEY_F3 => b'R',
                    _ => b'S',
                };
                l += 3;
            }
            KEY_F5 | KEY_F6 | KEY_F7 | KEY_F8 | KEY_F9 | KEY_F10 | KEY_F11 | KEY_F12 => {
                if alt {
                    buf[l] = 0x1b;
                    l += 1;
                }
                let num: &[u8] = match code {
                    KEY_F5 => b"\x1b[15~",
                    KEY_F6 => b"\x1b[17~",
                    KEY_F7 => b"\x1b[18~",
                    KEY_F8 => b"\x1b[19~",
                    KEY_F9 => b"\x1b[20~",
                    KEY_F10 => b"\x1b[21~",
                    KEY_F11 => b"\x1b[23~",
                    _ => b"\x1b[24~",
                };
                for &c in num {
                    buf[l] = c;
                    l += 1;
                }
            }
            _ => {
                let ch = key_char(code, shift);
                if ch == 0 {
                    return;
                }
                if ctrl {
                    let c = ctrl_code(ch);
                    if c != 0 {
                        if alt {
                            buf[l] = 0x1b;
                            l += 1;
                        }
                        buf[l] = c;
                        l += 1;
                    }
                } else {
                    if alt {
                        buf[l] = 0x1b;
                        l += 1;
                    }
                    buf[l] = ch;
                    l += 1;
                }
            }
        }
        if l > 0 {
            ttywrite(&buf[..l]);
        }
    }
}

fn handle_key_event(code: u16, value: i32) {
    unsafe {
        let s = st();
        if code == KEY_F1 {
            if value == 1 {
                s.show_help = !s.show_help;
            }
            return;
        }
        if s.show_help {
            if value == 0 {
                s.show_help = false;
            }
            return;
        }
        /* Track held key for software auto-repeat. */
        if value == 1 && is_repeatable_key(code) {
            s.held_code = code;
            s.held_next_ms = now_ms() + REPEAT_DELAY_MS;
        } else if value == 0 && code == s.held_code {
            s.held_code = 0;
        }
        if code == KEY_LEFTSHIFT || code == KEY_RIGHTSHIFT {
            let bit = if code == KEY_LEFTSHIFT { 1u8 } else { 2u8 };
            if value != 0 {
                if s.phys_shifts == 0 {
                    s.phys_shift_used = s.ctrl_l || s.ctrl_r || s.alt_l || s.alt_r;
                }
                s.phys_shifts |= bit;
            } else if (s.phys_shifts & bit) != 0 {
                s.phys_shifts &= !bit;
                if s.phys_shifts == 0 && !s.phys_shift_used {
                    ime_toggle();
                }
            }
            if code == KEY_LEFTSHIFT {
                s.shift_l = value != 0;
            } else {
                s.shift_r = value != 0;
            }
            return;
        }
        if value != 0 && s.phys_shifts != 0 {
            s.phys_shift_used = true;
        }
        if value == 0 {
            match code {
                KEY_LEFTCTRL => s.ctrl_l = false,
                KEY_RIGHTCTRL => s.ctrl_r = false,
                KEY_LEFTALT => s.alt_l = false,
                KEY_RIGHTALT => s.alt_r = false,
                _ => {}
            }
            return;
        }
        match code {
            KEY_LEFTCTRL => {
                s.ctrl_l = true;
                return;
            }
            KEY_RIGHTCTRL => {
                s.ctrl_r = true;
                return;
            }
            KEY_LEFTALT => {
                s.alt_l = true;
                return;
            }
            KEY_RIGHTALT => {
                s.alt_r = true;
                return;
            }
            KEY_CAPSLOCK => {
                if value == 1 {
                    s.caps = !s.caps;
                }
                return;
            }
            KEY_NUMLOCK => {
                if value == 1 {
                    s.numlock = !s.numlock;
                }
                return;
            }
            _ => {}
        }
        let shift = s.shift_l || s.shift_r;
        let ctrl = s.ctrl_l || s.ctrl_r;
        let alt = s.alt_l || s.alt_r;
        if code == KEY_F && ctrl && alt {
            toggle_font();
            return;
        }
        if ime_handle_key(code, shift, ctrl, alt) {
            return;
        }
        emit_key_normal(code, shift, ctrl, alt);
    }
}

fn open_input() -> bool {
    unsafe {
        let s = st();
        for i in 0..16 {
            let mut path = [0u8; 32];
            let pre = b"/dev/input/event";
            for j in 0..pre.len() {
                path[j] = pre[j];
            }
            let mut n = pre.len();
            if i >= 10 {
                path[n] = b'0' + (i / 10) as u8;
                n += 1;
            }
            path[n] = b'0' + (i % 10) as u8;
            n += 1;
            path[n] = 0;
            let fd = libc::open(
                path.as_ptr() as *const c_char,
                libc::O_RDONLY | libc::O_NONBLOCK | libc::O_NOCTTY,
            );
            if fd < 0 {
                continue;
            }
            let mut name = [0u8; 64];
            let mut req: u32;
            #[cfg(target_arch = "mips")]
            {
                req = (2u32 << 29) | (63u32 << 16) | (0x45 << 8) | 0x06;
            }
            #[cfg(not(target_arch = "mips"))]
            {
                req = (2u32 << 30) | (63u32 << 16) | (0x45 << 8) | 0x06;
            }
            if libc::ioctl(fd, req as _, name.as_mut_ptr() as *mut c_void) >= 0 {
                let l = name.iter().position(|&c| c == 0).unwrap_or(name.len());
                let nm = &name[..l];
                if nm == b"D2 Keyboard" || nm == b"d8key" || nm == b"d88kbd" || nm == b"N8 Keypad" {
                    s.input_fd = fd;
                    return true;
                }
            }
            libc::close(fd);
        }
        false
    }
}

/* ------------------------------------------------------------------ */
/* libst-preload.so handoff (SysV message queue, same ABI as C)        */
/* ------------------------------------------------------------------ */

const MSG_CLIENT: libc::c_long = 1;
const MSG_SERVER: libc::c_long = 2;
const MSG_REQUEST_SHUTDOWN: libc::c_long = 3;
const MSG_SHUTDOWN: libc::c_long = 4;
const MSG_REQUEST_INIT: libc::c_long = 5;

#[repr(C)]
struct Msg {
    typ: libc::c_long,
    data: libc::c_long,
}

static mut PRELOAD_PATH: [u8; 600] = [0; 600];
static mut PRELOAD_OK: bool = false;
static mut EXE_DIR: [u8; 512] = [0; 512];
static mut EXE_DIR_LEN: usize = 0;

fn queue_key() -> libc::key_t {
    unsafe {
        libc::ftok(b"/tmp/st-sdl\0".as_ptr() as *const c_char, 1)
    }
}

unsafe fn queue_create() -> c_int {
    /* ftok() needs the marker file to exist; both st and the preload library
     * use the same absolute path /tmp/st-sdl. */
    let fd = libc::open(
        b"/tmp/st-sdl\0".as_ptr() as *const c_char,
        libc::O_WRONLY | libc::O_CREAT,
        0o666 as libc::c_uint,
    );
    if fd >= 0 {
        libc::close(fd);
    }
    let key = queue_key();
    if key < 0 {
        return -1;
    }
    libc::msgget(key, libc::IPC_CREAT | 0o660)
}

unsafe fn queue_send(qid: c_int, typ: libc::c_long, data: libc::c_long) {
    if qid < 0 {
        return;
    }
    let m = Msg { typ, data };
    let len = core::mem::size_of::<Msg>() - core::mem::size_of::<libc::c_long>();
    libc::msgsnd(qid, &m as *const Msg as *const c_void, len, 0);
}

unsafe fn queue_read(qid: c_int, typ: libc::c_long, flags: c_int) -> Option<Msg> {
    if qid < 0 {
        return None;
    }
    let mut m = Msg { typ: 0, data: 0 };
    let len = core::mem::size_of::<Msg>() - core::mem::size_of::<libc::c_long>();
    if libc::msgrcv(qid, &mut m as *mut Msg as *mut c_void, len, typ, flags) < 0 {
        return None;
    }
    Some(m)
}

/* Handle preload requests: suspend fb while an SDL child owns the screen. */
unsafe fn service_preload_queue() {
    let s = st();
    if s.qid < 0 {
        return;
    }
    if let Some(m) = queue_read(s.qid, MSG_CLIENT, libc::IPC_NOWAIT) {
        if m.data == MSG_REQUEST_SHUTDOWN {
            s.held_code = 0;
            queue_send(s.qid, MSG_SERVER, MSG_SHUTDOWN);
            console_graphics(false);
            fb_close();
            loop {
                match queue_read(s.qid, MSG_CLIENT, 0) {
                    Some(im) if im.data == MSG_REQUEST_INIT => break,
                    Some(_) => continue,
                    None => break,
                }
            }
            if fb_init() {
                fb_fill_black();
            }
            console_graphics(true);
            ptr::write_bytes(ptr::addr_of_mut!(CANVAS) as *mut u16, 0, FB_W * FB_H);
            s.ov_valid = false;
            s.last_cur_valid = false;
            mark_all();
            render_all();
        }
    }
}

/* ------------------------------------------------------------------ */
/* PTY / shell                                                         */
/* ------------------------------------------------------------------ */

extern "C" {
    fn posix_openpt(flags: c_int) -> c_int;
    fn grantpt(fd: c_int) -> c_int;
    fn unlockpt(fd: c_int) -> c_int;
    fn ptsname_r(fd: c_int, buf: *mut c_char, buflen: usize) -> c_int;
    static environ: *const *const c_char;
}

static mut OPT_CMD: *const *const c_char = ptr::null();
static mut SHELL_PATH: [u8; 128] = [0; 128];

unsafe fn cstr_len(p: *const c_char) -> usize {
    let mut n = 0usize;
    while *p.add(n) != 0 {
        n += 1;
    }
    n
}

unsafe fn cstr_bytes_slice<'a>(p: *const c_char) -> &'a [u8] {
    let n = cstr_len(p);
    core::slice::from_raw_parts(p as *const u8, n)
}

fn tty_new() -> bool {
    unsafe {
        let s = st();
        let m = posix_openpt(libc::O_RDWR | libc::O_NOCTTY);
        if m < 0 {
            return false;
        }
        if grantpt(m) < 0 || unlockpt(m) < 0 {
            libc::close(m);
            return false;
        }
        let mut name = [0i8; 128];
        if ptsname_r(m, name.as_mut_ptr(), name.len()) != 0 {
            libc::close(m);
            return false;
        }
        let slave = libc::open(name.as_ptr(), libc::O_RDWR | libc::O_NOCTTY);
        if slave < 0 {
            libc::close(m);
            return false;
        }
        let ws = libc::winsize {
            ws_row: nrows() as u16,
            ws_col: ncols() as u16,
            ws_xpixel: FB_W as u16,
            ws_ypixel: FB_H as u16,
        };
        libc::ioctl(slave, libc::TIOCSWINSZ, &ws);
        /* UTF-8 erase in the kernel line discipline (IUTF8 = 0x4000). */
        let mut tio: libc::termios = core::mem::zeroed();
        if libc::tcgetattr(slave, &mut tio) == 0 {
            tio.c_iflag |= 0x4000;
            libc::tcsetattr(slave, libc::TCSANOW, &tio);
        }

        let pid = libc::fork();
        if pid < 0 {
            libc::close(m);
            libc::close(slave);
            return false;
        }
        if pid == 0 {
            /* child */
            libc::setsid();
            libc::dup2(slave, 0);
            libc::dup2(slave, 1);
            libc::dup2(slave, 2);
            libc::ioctl(slave, libc::TIOCSCTTY, 0);
            if slave > 2 {
                libc::close(slave);
            }
            libc::close(m);
            exec_sh();
            libc::_exit(1);
        }
        libc::close(slave);
        s.cmdfd = m;
        s.child = pid;
        true
    }
}

unsafe fn exec_sh() -> ! {
    /* Mirror C execsh(): environment for the shell. */
    libc::unsetenv(b"COLUMNS\0".as_ptr() as *const c_char);
    libc::unsetenv(b"LINES\0".as_ptr() as *const c_char);
    libc::unsetenv(b"TERMCAP\0".as_ptr() as *const c_char);

    let pw = libc::getpwuid(libc::getuid());
    let mut home_ptr: *const c_char = b"/\0".as_ptr() as *const c_char;
    if !pw.is_null() {
        let p = &*pw;
        libc::setenv(
            b"LOGNAME\0".as_ptr() as *const c_char,
            p.pw_name,
            1,
        );
        libc::setenv(b"USER\0".as_ptr() as *const c_char, p.pw_name, 1);
        libc::setenv(b"SHELL\0".as_ptr() as *const c_char, p.pw_shell, 0);
        libc::setenv(b"HOME\0".as_ptr() as *const c_char, p.pw_dir, 0);
        if !p.pw_dir.is_null() {
            home_ptr = p.pw_dir;
        }
    }
    let envhome = libc::getenv(b"HOME\0".as_ptr() as *const c_char);
    if !envhome.is_null() && *envhome != 0 {
        home_ptr = envhome;
    }
    libc::chdir(home_ptr);
    libc::setenv(
        b"TERM\0".as_ptr() as *const c_char,
        b"st-256color\0".as_ptr() as *const c_char,
        1,
    );
    let ps1 = b"\\[\\033[32m\\]\\W\\[\\033[00m\\]\\$ \0";

    unsafe {
        let preload = &*(ptr::addr_of!(PRELOAD_PATH) as *const [u8; 600]);
        let ok = (*(ptr::addr_of!(PRELOAD_OK) as *const bool))
            && preload[0] != 0;
        if ok {
            libc::setenv(
                b"LD_PRELOAD\0".as_ptr() as *const c_char,
                preload.as_ptr() as *const c_char,
                1,
            );
        }
    }
    libc::setenv(
        b"PS1\0".as_ptr() as *const c_char,
        ps1.as_ptr() as *const c_char,
        1,
    );
    libc::signal(libc::SIGCHLD, libc::SIG_DFL);
    libc::signal(libc::SIGHUP, libc::SIG_DFL);
    libc::signal(libc::SIGINT, libc::SIG_DFL);
    libc::signal(libc::SIGQUIT, libc::SIG_DFL);
    libc::signal(libc::SIGTERM, libc::SIG_DFL);

    if !OPT_CMD.is_null() {
        let argv = OPT_CMD;
        libc::execvp(*argv, argv);
    } else {
        /* shell: $SHELL or /bin/sh */
        let shell = libc::getenv(b"SHELL\0".as_ptr() as *const c_char);
        let sp: *const c_char = if !shell.is_null() && *shell != 0 {
            shell
        } else {
            b"/bin/sh\0".as_ptr() as *const c_char
        };
        let args: [*const c_char; 3] = [sp, b"-i\0".as_ptr() as *const c_char, ptr::null()];
        libc::execvp(sp, args.as_ptr());
    }
    libc::_exit(1);
}

/* ------------------------------------------------------------------ */
/* Signals / cleanup                                                   */
/* ------------------------------------------------------------------ */

extern "C" fn on_sigchld(_sig: c_int) {
    unsafe {
        CHILD_GONE = true;
    }
}

extern "C" fn on_quit(_sig: c_int) {
    unsafe {
        QUIT = true;
    }
}

fn cleanup() {
    tty_restore();
    unsafe {
        pinyin_close();
    }
    console_graphics(false);
    fb_close();
    let s = unsafe { st() };
    unsafe {
        if s.cmdfd >= 0 {
            libc::close(s.cmdfd);
            s.cmdfd = -1;
        }
        if s.input_fd >= 0 {
            libc::close(s.input_fd);
            s.input_fd = -1;
        }
        if s.iofd >= 0 {
            libc::close(s.iofd);
            s.iofd = -1;
        }
    }
}

/* ------------------------------------------------------------------ */
/* BMP dump (for --selftest)                                           */
/* ------------------------------------------------------------------ */

fn bmp32(p: &mut [u8], v: u32) {
    p[0] = v as u8;
    p[1] = (v >> 8) as u8;
    p[2] = (v >> 16) as u8;
    p[3] = (v >> 24) as u8;
}

unsafe fn write_canvas_bmp(path: *const c_char) -> bool {
    let w = FB_W as u32;
    let h = FB_H as u32;
    let stride = w * 3;
    let size = 54 + stride * h;
    let mut hdr = [0u8; 54];
    hdr[0] = b'B';
    hdr[1] = b'M';
    bmp32(&mut hdr[2..], size);
    bmp32(&mut hdr[10..], 54);
    bmp32(&mut hdr[14..], 40);
    bmp32(&mut hdr[18..], w);
    bmp32(&mut hdr[22..], h);
    hdr[26] = 1;
    hdr[28] = 24;
    bmp32(&mut hdr[34..], stride * h);
    bmp32(&mut hdr[38..], 2835);
    bmp32(&mut hdr[42..], 2835);
    let fd = libc::open(
        path,
        libc::O_WRONLY | libc::O_CREAT | libc::O_TRUNC,
        0o644 as c_uint,
    );
    if fd < 0 {
        return false;
    }
    write_fd(fd, &hdr);
    let canvas = ptr::addr_of!(CANVAS) as *const u16;
    let mut row = [0u8; (FB_W * 3)];
    for y in (0..FB_H).rev() {
        for x in 0..FB_W {
            let c = *canvas.add(y * FB_W + x);
            let r = ((c >> 11) & 0x1f) as u32 * 255 / 31;
            let g = ((c >> 5) & 0x3f) as u32 * 255 / 63;
            let b = (c & 0x1f) as u32 * 255 / 31;
            row[x * 3] = b as u8;
            row[x * 3 + 1] = g as u8;
            row[x * 3 + 2] = r as u8;
        }
        write_fd(fd, &row);
    }
    libc::close(fd);
    true
}

/* ------------------------------------------------------------------ */
/* CLI / main                                                          */
/* ------------------------------------------------------------------ */

fn usage() -> ! {
    write_fd(
        1,
        b"st 0.3 (c) 2010-2012 st engineers\nusage: st [-v] [-c class] [-f unifont.hex] [-o file] [-t title] [-e command ...]\n",
    );
    unsafe { libc::exit(1) }
}

fn resolve_exe_dir(buf: &mut [u8; 512]) -> usize {
    unsafe {
        let n = libc::readlink(
            b"/proc/self/exe\0".as_ptr() as *const c_char,
            buf.as_mut_ptr() as *mut c_char,
            buf.len() - 1,
        );
        if n <= 0 {
            return 0;
        }
        let mut len = n as usize;
        while len > 0 && buf[len - 1] != b'/' {
            len -= 1;
        }
        len
    }
}

fn feed_bytes(data: &[u8]) {
    for &c in data {
        tputc(c);
    }
}

fn selftest(path: *const c_char) -> bool {
    unsafe {
        st().show_help = false;
        treset();
        let test: &str = "\x1b[1;37;44m st-rust no_std terminal \x1b[0m  \x1b[31mred\x1b[32m green\x1b[33m yellow\x1b[34m blue\x1b[35m magenta\x1b[36m cyan\x1b[37m white\r\n\
\x1b[1mbold\x1b[0m \x1b[7mreverse\x1b[0m \x1b[4munderline\x1b[0m truecolor: \x1b[38;2;255;128;0morange\x1b[0m \x1b[48;2;30;60;120m\x1b[38;2;255;255;255m panel \x1b[0m\r\n\
中文测试 UTF-8 宽字符: 你好，世界！ 繁體 日本語 한국어\r\n\
box: \x1b(0lqqqqk\r\n   x  x\r\n   mqqqqj\x1b(B\r\n\
tab:\tA\tB\tC\r\n\
\x1b[10;5Hposition (10,5) \x1b[Kclear-to-eol\r\n\
\x1b[2;60H\x1b[48;5;236m\x1b[38;5;69m 256-color bg/fg \x1b[0m";
        feed_bytes(test.as_bytes());
        render_all();
        write_canvas_bmp(path)
    }
}

fn selftest_help(path: *const c_char) -> bool {
    unsafe {
        treset();
        render_all();
        let mut s = st();
        s.show_help = true;
        s.ov_valid = false;
        render_all();
        write_canvas_bmp(path)
    }
}

fn selftest_font(path: *const c_char) -> bool {
    unsafe {
        st().show_help = false;
        treset();
        set_font(FONT_CONSOLE);
        feed_bytes(
            "console 6x11 font: The quick brown fox jumps over the lazy dog 0123456789\r\n\
\x1b[32m中文宽字符测试\x1b[0m: \x1b[7mreverse\x1b[0m \x1b[4munderline\x1b[0m\r\n\
133 columns x 43 rows fill the 800x480 screen".as_bytes(),
        );
        render_all();
        write_canvas_bmp(path)
    }
}

fn selftest_ime(path: *const c_char) -> bool {
    unsafe {
        treset();
        feed_bytes(b"\x1b[1;32muser@d2\x1b[0m:\x1b[1;34m~\x1b[0m$ vim \xe7\x89\x88\xe6\x9d\x83\xe5\xa3\xb0\xe6\x98\x8e.txt\r\n");
        {
            let s = st();
            s.show_help = false;
            s.ime_ok = true;
            s.ime_enabled = true;
            let inp = b"nihao";
            for i in 0..inp.len() {
                s.ime_input[i] = inp[i];
            }
            s.ime_len = 5;
            s.ime_caret = 5;
            s.ime_total = 12;
            s.ime_page = 0;
            s.ime_selected = 0;
            s.ime_visible = 3;
            let pre = "ni hao".as_bytes();
            for i in 0..pre.len() {
                s.ime_preedit[i] = pre[i];
            }
            let cands: [&[u8]; 3] = ["你好".as_bytes(), "拟好".as_bytes(), "倪浩".as_bytes()];
            for i in 0..3 {
                let c = cands[i];
                for j in 0..c.len() {
                    s.ime_cands[i][j] = c[j];
                }
            }
        }
        render_all();
        write_canvas_bmp(path)
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    unsafe {
        write_fd(2, b"st: panic\n");
        cleanup();
        libc::_exit(134);
    }
}

#[no_mangle]
pub extern "C" fn main(argc: c_int, argv: *const *const c_char) -> c_int {
    let mut state = State::new();
    unsafe {
        ST_PTR = &mut state as *mut State;
    }
    init_colormap();
    let mut s = unsafe { st() };
    s.top = 0;
    s.bot = nrows() as i32 - 1;
    s.modes = MODE_WRAP;
    tabs_init(s);

    /* Resolve executable directory and preload library path. */
    unsafe {
        let dirp = ptr::addr_of_mut!(EXE_DIR) as *mut [u8; 512];
        let len = resolve_exe_dir(&mut *dirp);
        EXE_DIR_LEN = len;
        let suffix = b"libst-preload.so\0";
        let dst = ptr::addr_of_mut!(PRELOAD_PATH) as *mut u8;
        if len + suffix.len() < 600 {
            for j in 0..len {
                *dst.add(j) = (*dirp)[j];
            }
            for j in 0..suffix.len() {
                *dst.add(len + j) = suffix[j];
            }
            PRELOAD_OK = libc::access(dst as *const c_char, libc::R_OK) == 0;
        }
    }

    let mut font_opt: *const c_char = ptr::null();
    let mut io_opt: *const c_char = ptr::null();
    let mut selftest_path: *const c_char = ptr::null();
    let mut selftest_mode = 0u8;
    let mut pinyin_test_mode = false;
    let mut i = 1i32;
    while i < argc {
        let a = unsafe { cstr_bytes_slice(*argv.offset(i as isize)) };
        if a == b"-f" && i + 1 < argc {
            i += 1;
            font_opt = unsafe { *argv.offset(i as isize) };
        } else if a == b"-o" && i + 1 < argc {
            i += 1;
            io_opt = unsafe { *argv.offset(i as isize) };
        } else if a == b"-c" || a == b"-t" || a == b"-g" {
            i += 1; /* ignore argument value */
        } else if a == b"-e" {
            if i + 1 < argc {
                unsafe {
                    OPT_CMD = argv.offset(i as isize + 1);
                }
            }
            break;
        } else if a == b"--selftest" && i + 1 < argc {
            i += 1;
            selftest_path = unsafe { *argv.offset(i as isize) };
            selftest_mode = 0;
        } else if a == b"--selftest-help" && i + 1 < argc {
            i += 1;
            selftest_path = unsafe { *argv.offset(i as isize) };
            selftest_mode = 1;
        } else if a == b"--selftest-ime" && i + 1 < argc {
            i += 1;
            selftest_path = unsafe { *argv.offset(i as isize) };
            selftest_mode = 2;
        } else if a == b"--selftest-font" && i + 1 < argc {
            i += 1;
            selftest_path = unsafe { *argv.offset(i as isize) };
            selftest_mode = 3;
        } else if a == b"--pinyin-test" {
            pinyin_test_mode = true;
        } else if a == b"-h" || a == b"--help" {
            usage();
        } else if a == b"-v" {
            usage();
        } else {
            usage();
        }
        i += 1;
    }

    /* Wait: -v in st prints usage and exits (C: case 'v': default: die(USAGE)); fine. */

    /* Font: -f, ST_FONT, <exe dir>/fonts/unifont.hex, ./fonts/unifont.hex */
    let mut loaded = false;
    unsafe {
        if !font_opt.is_null() {
            loaded = load_unifont(font_opt);
        }
        if !loaded {
            let mut envp: *const c_char = ptr::null();
            let st_font = b"ST_FONT\0".as_ptr() as *const c_char;
            envp = libc::getenv(st_font);
            if !envp.is_null() {
                loaded = load_unifont(envp);
            }
            if !loaded {
                let mut dir = [0u8; 512];
                let dlen = resolve_exe_dir(&mut dir);
                let mut path = [0u8; 560];
                let suffix = b"/fonts/unifont.hex\0";
                if dlen + suffix.len() < path.len() {
                    for j in 0..dlen {
                        path[j] = dir[j];
                    }
                    for j in 0..suffix.len() {
                        path[dlen + j] = suffix[j];
                    }
                    loaded = load_unifont(path.as_ptr() as *const c_char);
                }
                if !loaded {
                    let rel = b"fonts/unifont.hex\0";
                    loaded = load_unifont(rel.as_ptr() as *const c_char);
                }
            }
        }
    }
    if !loaded {
        write_fd(
            2,
            b"st: Chinese font not found; put unifont.hex in fonts/ beside st or set ST_FONT.\n",
        );
        unsafe {
            let s = st();
            s.font = FONT_CONSOLE;
            s.cols = FB_W / 6;
            s.rows = FB_H / 11;
            s.cell_w = 6;
            s.cell_h = 11;
            s.bot = s.rows as i32 - 1;
        }
    }

    /* Pinyin dictionaries: ST_IME_DICT/ST_IME_USER or <exe dir>/ime-data/... */
    unsafe {
        let mut dir = [0u8; 512];
        let dlen = resolve_exe_dir(&mut dir);
        let mut dict_path = [0u8; 600];
        let mut user_path = [0u8; 600];
        let dict_env = libc::getenv(b"ST_IME_DICT\0".as_ptr() as *const c_char);
        let user_env = libc::getenv(b"ST_IME_USER\0".as_ptr() as *const c_char);
        let dict_ptr: *const c_char = if !dict_env.is_null() {
            dict_env
        } else {
            let suffix = b"ime-data/dict_pinyin.dat\0";
            let ok = dlen + suffix.len() < dict_path.len();
            if ok {
                for j in 0..dlen {
                    dict_path[j] = dir[j];
                }
                for j in 0..suffix.len() {
                    dict_path[dlen + j] = suffix[j];
                }
            }
            dict_path.as_ptr() as *const c_char
        };
        let user_ptr: *const c_char = if !user_env.is_null() {
            user_env
        } else {
            let suffix = b"ime-data/user.dat\0";
            let ok = dlen + suffix.len() < user_path.len();
            if ok {
                for j in 0..dlen {
                    user_path[j] = dir[j];
                }
                for j in 0..suffix.len() {
                    user_path[dlen + j] = suffix[j];
                }
            }
            user_path.as_ptr() as *const c_char
        };
        let ok = pinyin_open(dict_ptr, user_ptr) != 0;
        st().ime_ok = ok;
    }

    if pinyin_test_mode {
        unsafe {
            let s = st();
            if !s.ime_ok {
                write_fd(1, b"pinyin: unavailable (dictionary open failed)\n");
                return 1;
            }
            let inp = b"nihao\0";
            let total = pinyin_search(inp.as_ptr() as *const c_char, 5);
            let mut out = [0u8; 512];
            let mut l = 0usize;
            let pre = b"pinyin: total=";
            out[l..l + pre.len()].copy_from_slice(pre);
            l += pre.len();
            l = fmt_int(&mut out, l, total as u64);
            out[l] = b'\n';
            l += 1;
            let n = if total < 5 { total } else { 5 };
            for i in 0..n {
                let mut cand = [0u8; 160];
                if pinyin_candidate(i, cand.as_mut_ptr() as *mut c_char, 160) != 0 {
                    let cl = cstr_slice(&cand).len();
                    out[l] = b'0' + i as u8;
                    l += 1;
                    out[l] = b' ';
                    l += 1;
                    out[l..l + cl].copy_from_slice(&cand[..cl]);
                    l += cl;
                    out[l] = b'\n';
                    l += 1;
                }
            }
            write_fd(1, &out[..l]);
            pinyin_close();
        }
        return 0;
    }

    if !selftest_path.is_null() {
        let ok = match selftest_mode {
            1 => selftest_help(selftest_path),
            2 => selftest_ime(selftest_path),
            3 => selftest_font(selftest_path),
            _ => selftest(selftest_path),
        };
        return if ok { 0 } else { 1 };
    }

    if !open_input() {
        /* No keyboard device; still allow -o/selftest style diagnostics. */
    }

    if !tty_new() {
        write_fd(2, b"st: openpty failed\n");
        cleanup();
        return 1;
    }

    unsafe {
        if !io_opt.is_null() {
            let b = cstr_bytes_slice(io_opt);
            if b == b"-" {
                st().iofd = 1;
            } else {
                st().iofd = libc::open(io_opt, libc::O_WRONLY | libc::O_CREAT, 0o666);
            }
        }
    }

    if !unsafe { fb_init() } {
        write_fd(2, b"st: framebuffer unavailable\n");
        cleanup();
        return 1;
    }
    unsafe {
        fb_fill_black();
    }
    tty_raw();
    console_graphics(true);
    treset();
    /* Start with a clean full frame. */
    unsafe {
        mark_all();
        render_all();
    }

    unsafe {
        libc::signal(libc::SIGCHLD, on_sigchld as usize as libc::sighandler_t);
        libc::signal(libc::SIGINT, on_quit as usize as libc::sighandler_t);
        libc::signal(libc::SIGTERM, on_quit as usize as libc::sighandler_t);
        libc::signal(libc::SIGHUP, on_quit as usize as libc::sighandler_t);
    }

    unsafe {
        st().qid = queue_create();
    }
    let mut readbuf = [0u8; 4096];
    loop {
        unsafe {
            if QUIT || CHILD_GONE {
                break;
            }
            service_preload_queue();
            if QUIT || CHILD_GONE {
                break;
            }
        }
        let mut pfds = [
            libc::pollfd {
                fd: unsafe { st().cmdfd },
                events: libc::POLLIN,
                revents: 0,
            },
            libc::pollfd {
                fd: unsafe { st().input_fd },
                events: libc::POLLIN,
                revents: 0,
            },
        ];
        let timeout_ms = unsafe {
            let s = st();
            let mut t = 50i32;
            if s.held_code != 0 {
                let due = (s.held_next_ms - now_ms()).max(0) as i32;
                if due < t {
                    t = due;
                }
            }
            t
        };
        let n = unsafe { libc::poll(pfds.as_mut_ptr(), 2, timeout_ms) };
        if n < 0 {
            continue;
        }
        let mut need_render = false;
        if pfds[0].revents & (libc::POLLIN | libc::POLLHUP | libc::POLLERR) != 0 {
            let r = unsafe {
                libc::read(
                    st().cmdfd,
                    readbuf.as_mut_ptr() as *mut c_void,
                    readbuf.len(),
                )
            };
            if r > 0 {
                let data = &readbuf[..r as usize];
                unsafe {
                    let iofd = st().iofd;
                    if iofd >= 0 {
                        write_fd(iofd, data);
                    }
                }
                feed_bytes(data);
                need_render = true;
            } else {
                unsafe {
                    CHILD_GONE = true;
                }
            }
        }
        if pfds[1].revents & libc::POLLIN != 0 {
            let mut got_key = false;
            loop {
                let mut ev = InputEvent {
                    sec: 0,
                    usec: 0,
                    typ: 0,
                    code: 0,
                    value: 0,
                };
                let r = unsafe {
                    libc::read(
                        st().input_fd,
                        &mut ev as *mut InputEvent as *mut c_void,
                        core::mem::size_of::<InputEvent>(),
                    )
                };
                if r as usize != core::mem::size_of::<InputEvent>() {
                    break;
                }
                if ev.typ == EV_KEY {
                    handle_key_event(ev.code, ev.value);
                    got_key = true;
                }
            }
            /* IME/help/font changes are local: redraw even without PTY output. */
            if got_key {
                need_render = true;
            }
        }
        /* Software key auto-repeat while a key is held (d2kbd has none). */
        unsafe {
            let held = st().held_code;
            if held != 0 {
                let mut now = now_ms();
                let mut sent = false;
                if now >= st().held_next_ms {
                    while now >= st().held_next_ms {
                        handle_key_event(held, 2);
                        sent = true;
                        st().held_next_ms += REPEAT_INTERVAL_MS;
                        if st().held_next_ms < now - 200 {
                            st().held_next_ms = now + REPEAT_INTERVAL_MS;
                        }
                    }
                    now = now_ms();
                }
                let _ = now;
                if sent {
                    need_render = true;
                }
            }
        }
        if need_render {
            unsafe {
                render_all();
            }
        }
    }

    cleanup();
    /* Wait briefly for child? not needed; shell exit kills pty. */
    0
}
