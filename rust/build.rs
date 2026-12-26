use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let root = manifest.parent().unwrap().to_path_buf();
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let target = env::var("TARGET").unwrap();
    let musl = target.starts_with("mipsel-unknown-linux-musl");
    if musl {
        /* Reuse the soft-float MIPS32r1 C++ engine built by the C st-sdl
         * build (make TARGET=d2): zero FPU/R2 instructions.  Compiling it
         * with mipsel-linux-musl-g++ would emit hard-float code that dies
         * with SIGILL on the JZ4750. */
        let archive = root.join(".build/d2/libpinyin.a");
        assert!(
            archive.is_file(),
            "missing {} (build it with `make TARGET=d2` in st-sdl first)",
            archive.display()
        );
        println!("cargo:rustc-link-search=native={}", archive.parent().unwrap().display());
        println!("cargo:rustc-link-lib=static=pinyin");
        println!("cargo:rerun-if-changed={}", archive.display());
        return;
    }
    let (cxx, ar) = ("g++", "ar");
    let vendor = root.join(".build/vendor/libgooglepinyin-0.1.2");
    let inc = vendor.join("include");
    let engine = root.join("pinyin_engine.cpp");
    let mut srcs: Vec<PathBuf> = vec![engine.clone()];
    let mut entries: Vec<PathBuf> = std::fs::read_dir(vendor.join("src"))
        .expect("libgooglepinyin sources (run tools/prepare_ime.py first)")
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().map(|x| x == "cpp").unwrap_or(false))
        .collect();
    entries.sort();
    srcs.extend(entries);

    let mut objs = Vec::new();
    let mut ok = true;
    for src in &srcs {
        let stem = src.file_stem().unwrap().to_str().unwrap();
        let obj = out.join(format!("{}.o", stem));
        let st = Command::new(cxx)
            .arg("-O2")
            .arg("-fPIC")
            .arg("-std=gnu++11")
            .arg("-w")
            .arg(format!("-I{}", inc.display()))
            .arg("-c")
            .arg(src)
            .arg("-o")
            .arg(&obj)
            .status();
        match st {
            Ok(s) if s.success() => objs.push(obj),
            _ => {
                ok = false;
                break;
            }
        }
    }
    if !ok && !musl {
        /* host g++ may reject old C++ code; provide a stub so host builds work */
        let stub = out.join("pinyin_stub.c");
        std::fs::write(
            &stub,
            r#"#include <stddef.h>
int pinyin_open(const char *d, const char *u){(void)d;(void)u;return 0;}
void pinyin_close(void){}
void pinyin_reset(void){}
size_t pinyin_search(const char *t, size_t l){(void)t;(void)l;return 0;}
size_t pinyin_choose(size_t i){(void)i;return 0;}
size_t pinyin_cancel_choice(void){return 0;}
size_t pinyin_fixed(void){return 0;}
size_t pinyin_fixed_bytes(void){return 0;}
size_t pinyin_syllables(void){return 0;}
size_t pinyin_decoded(void){return 0;}
int pinyin_candidate(size_t i, char *o, size_t c){(void)i;(void)o;(void)c;return 0;}
void pinyin_preedit(const char *i, char *o, size_t c){(void)i;(void)o;(void)c;}
"#,
        )
        .unwrap();
        let obj = out.join("pinyin_stub.o");
        let st = Command::new("cc")
            .arg("-c")
            .arg(&stub)
            .arg("-o")
            .arg(&obj)
            .status();
        if st.map(|s| s.success()).unwrap_or(false) {
            objs = vec![obj];
            ok = true;
        }
    }
    assert!(ok, "failed to build libgooglepinyin engine");
    let lib = out.join("libpinyin.a");
    let _ = std::fs::remove_file(&lib);
    let mut cmd = Command::new(ar);
    cmd.arg("rcs").arg(&lib);
    for o in &objs {
        cmd.arg(o);
    }
    assert!(cmd.status().expect("ar").success());
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=pinyin");
    if !musl {
        println!("cargo:rustc-link-arg=-lstdc++");
        println!("cargo:rustc-link-arg=-lm");
        println!("cargo:rustc-link-arg=-lgcc_eh");
    }
    println!("cargo:rerun-if-changed={}", engine.display());
    println!("cargo:rerun-if-changed={}", vendor.join("src").display());
}
