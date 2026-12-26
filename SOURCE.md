# RustShell 0.3.3 Preview

The source package contains the build script, configuration utilities, licenses and RustShell changes as Git patches.

RustShell-0.3.3-source.zip contains the corresponding source trees with the patches already applied. The unrelated WinRust moderation test data is excluded. No Cargo caches, local profiles or private build logs are included.

| Project | Revision | License |
| --- | --- | --- |
| [Smooth](https://github.com/fursonek/smooth/tree/54532c464760170e32c128003fa35e560bff170e) | 54532c464760170e32c128003fa35e560bff170e | GPL-3.0-only |
| [WinRust](https://github.com/HuhDept/WinRust/tree/6c141464bc0a1adb63ffa5019b7eaadcb4c51c10) | 6c141464bc0a1adb63ffa5019b7eaadcb4c51c10 | MIT OR Apache-2.0 |

Run `.\build.ps1` from PowerShell on Windows x64 with Rust MSVC, Visual Studio C++ Build Tools, Windows SDK and Git. Cargo downloads locked dependencies on the first build. Use `.\build.ps1 -Offline` once they are cached. For keyboard tests, run `cargo test --release --locked --manifest-path upstream/smooth/Cargo.toml -p smooth-platform -- keys::tests`.

RustShell is distributed under GPL-3.0-only. See LICENSE and the WinRust license files.
