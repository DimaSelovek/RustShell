# RustShell 0.5.0 Preview candidate

The main branch includes the modified Rust sources in sources/smooth and sources/WinRust. The Smooth 0.7.0 revision is integrated via a three-way merge from the previous 54532c4 base, retaining RustShell's existing local modifications. Build directly from these directories using the root build script. The patches directory records the original 0.3.3 changes and is not applied during builds.

The source trees and patches are included in the automatically generated GitHub archives for the planned v0.5.0 tag. The optional local package script can create a custom source archive. The unrelated WinRust moderation test data is excluded. No Cargo caches, local profiles or private build logs are included.

| Project | Revision | License |
| --- | --- | --- |
| [Smooth](https://github.com/fursonek/smooth/tree/2af463db7d2f336667e2112b9eeb0d518ac9e263) | 2af463db7d2f336667e2112b9eeb0d518ac9e263 | GPL-3.0-only |
| [WinRust](https://github.com/HuhDept/WinRust/tree/6c141464bc0a1adb63ffa5019b7eaadcb4c51c10) | 6c141464bc0a1adb63ffa5019b7eaadcb4c51c10 | MIT OR Apache-2.0 |

Run `.\build.ps1` from PowerShell on Windows x64 with Rust MSVC, Visual Studio C++ Build Tools, Windows SDK and Git. Cargo downloads locked dependencies on the first build. Use `.\build.ps1 -Offline` once they are cached. For keyboard tests, run `cargo test --release --locked --manifest-path sources/smooth/Cargo.toml -p smooth-platform -- keys::tests`.

RustShell is distributed under GPL-3.0-only. See LICENSE and the WinRust license files.
