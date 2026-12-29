# RustShell 0.4.1 Preview

The main branch includes the modified Rust sources in sources/smooth and sources/WinRust. Build directly from these directories using the root build script. The patches directory records the original 0.3.3 changes and is not applied during builds.

The source trees and patches are included in the automatically generated GitHub archives for tag v0.4.1. The optional local package script can create a custom source archive. The unrelated WinRust moderation test data is excluded. No Cargo caches, local profiles or private build logs are included.

| Project | Revision | License |
| --- | --- | --- |
| [Smooth](https://github.com/fursonek/smooth/tree/54532c464760170e32c128003fa35e560bff170e) | 54532c464760170e32c128003fa35e560bff170e | GPL-3.0-only |
| [WinRust](https://github.com/HuhDept/WinRust/tree/6c141464bc0a1adb63ffa5019b7eaadcb4c51c10) | 6c141464bc0a1adb63ffa5019b7eaadcb4c51c10 | MIT OR Apache-2.0 |

Run `.\build.ps1` from PowerShell on Windows x64 with Rust MSVC, Visual Studio C++ Build Tools, Windows SDK and Git. Cargo downloads locked dependencies on the first build. Use `.\build.ps1 -Offline` once they are cached. For keyboard tests, run `cargo test --release --locked --manifest-path sources/smooth/Cargo.toml -p smooth-platform -- keys::tests`.

RustShell is distributed under GPL-3.0-only. See LICENSE and the WinRust license files.
