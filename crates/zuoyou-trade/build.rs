//! 构建脚本：定位 TA-Lib C 库并链接。
//!
//! 方案 A（与 freqtrade 逐位一致）要求直接绑定 freqtrade 策略底层使用的
//! TA-Lib C 库。TA-Lib 不是 Rust crate，需要系统安装（freqtrade 自身也这样要求）。
//!
//! 搜索顺序（找到第一个含 `lib/libta-lib.*` 的前缀即用）：
//! 1. `$TA_LIB_PATH`（显式指定）
//! 2. `$HOME/.local`（本机安装位置）
//! 3. `/usr/local`、`/usr`（系统安装，如 `apt install ta-lib`）
//!
//! 安装方法（本机已执行，记录下来便于复现）：
//! ```bash
//! curl -sSL -o ta-lib-src.tar.gz \
//!   https://github.com/ta-lib/ta-lib/releases/download/v0.6.4/ta-lib-0.6.4-src.tar.gz
//! tar xzf ta-lib-src.tar.gz && cd ta-lib-0.6.4
//! ./configure --prefix=$HOME/.local && make -j"$(nproc)" && make install
//! ```

use std::env;
use std::path::PathBuf;

fn lib_names(libdir: &std::path::Path) -> Option<&'static str> {
    // TA-Lib 0.6.x 安装为 libta-lib.*；老版本为 libta_lib.*
    if libdir.join("libta-lib.so").exists() || libdir.join("libta-lib.a").exists() {
        Some("ta-lib")
    } else if libdir.join("libta_lib.so").exists() || libdir.join("libta_lib.a").exists() {
        Some("ta_lib")
    } else {
        None
    }
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=TA_LIB_PATH");

    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(p) = env::var("TA_LIB_PATH") {
        candidates.push(PathBuf::from(p));
    }
    if let Ok(home) = env::var("HOME") {
        candidates.push(PathBuf::from(home).join(".local"));
    }
    candidates.push(PathBuf::from("/usr/local"));
    candidates.push(PathBuf::from("/usr"));

    let found = candidates
        .iter()
        .find_map(|prefix| lib_names(&prefix.join("lib")).map(|name| (prefix.clone(), name)));

    match found {
        Some((prefix, name)) => {
            let libdir = prefix.join("lib");
            println!("cargo:rustc-link-search=native={}", libdir.display());
            println!("cargo:rustc-link-lib=dylib={name}");
            // 运行时解析：非系统前缀（如 ~/.local/lib）不在 ldconfig 中，需要 rpath
            println!("cargo:rustc-link-arg=-Wl,-rpath,{}", libdir.display());
            println!(
                "cargo:warning=zuoyou: 链接 TA-Lib（{}，库名 lib{}.so）",
                prefix.display(),
                name
            );
        }
        None => {
            panic!(
                "未找到 TA-Lib C 库。\n\
                 本项目按方案 A 直接绑定 TA-Lib 以保证与 freqtrade 一致，因此它是必需依赖。\n\
                 请安装后重试：\n\
                 \n\
                 curl -sSL -o ta-lib-src.tar.gz \\\n\
                   https://github.com/ta-lib/ta-lib/releases/download/v0.6.4/ta-lib-0.6.4-src.tar.gz\n\
                 tar xzf ta-lib-src.tar.gz && cd ta-lib-0.6.4\n\
                 ./configure --prefix=$HOME/.local && make -j\"$(nproc)\" && make install\n\
                 \n\
                 或设置 TA_LIB_PATH 指向已安装的前缀。"
            );
        }
    }
}
