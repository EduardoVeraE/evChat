# Stage evChat locally

Build from this checkout with `cargo build --release --locked`. Use your
target OS and the prerequisites in the [upstream build guide](https://zapfast.rocks/getting-started/).
Cargo's artifact is still `target/release/zapfast` (`zapfast.exe` on Windows).
Use a new staging path outside a live installation.

| Platform | Local output | Command |
|---|---|---|
| Linux | `/usr` staging tree with executable, launcher, icon, and notices | `bash packaging/stage-linux.sh target/release/zapfast stage-linux` |
| macOS | Ad-hoc signed app bundle (not notarized); requires the macOS build tools | `bash packaging/macos/bundle.sh target/release/zapfast ./evchat-desktop.app 0.22.1` |
| Windows | Unsigned, per-user MSI; requires Ruby, WiX 5.0.2 and `WixToolset.Util.wixext` 5.0.2 | `ruby packaging/windows/build-evchat-msi.rb target/release/zapfast.exe evchat-desktop.msi 0.22.1 x64` |

Use the version in `Cargo.toml` and the architecture of your build (`x64` or
`arm64` on Windows). These commands build or stage files; they do not install,
register defaults, or publish anything. Release signing, notarization, DMG,
Inno Setup, Flatpak/Flathub, Homebrew, Winget, distribution packages and hosted
repositories are not available for evChat in this worktree.

The other recipes and `PACKAGING.md` document upstream ZapFast, not local
evChat packages. The inherited release, package, and Pages workflows are
inactive under `.github/upstream-workflows/`. There is no in-app updater:
replace the installed app manually using a trusted local build.

## Identity and coexistence

`product.env` separates the display name from the installation identity.
Change only `EVCHAT_NAME` for a display rename. The installed binary and
profile use `evchat-desktop`; native integration and archive credentials use
`io.github.eduardoverae.evchat-desktop`. The MSI has its own fixed upgrade code.

The settings, archive and session live in new platform-specific directories.
The app never imports old profiles or removes their login items or registry
entries. Link the new installation separately. Neither the internal IDs nor
the accounts change when switching the chat layout or appearance.

Linux keeps the `whatsapp:` and `wa:` launcher and **Quit** action; the Windows
MSI offers the same link schemes without changing defaults. Existing handlers
are left alone. Application icons and credits retain their upstream
attribution. Local packages include the MIT license and the bundled asset
notices, including the separate GPL-2.0 notice for the Pidgin sound files.
