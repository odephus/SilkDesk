# First private beta checklist / İlk beta denemesi

**This is a Windows-only, unfinished beta.** Share the portable test package privately with a consenting tester initially; an official public release is a separate decision.

## A tester needs

- Windows 10/11 x64; no installation of Rust, Blender or paid software to run the packaged executable.
- The exact portable EXE and its accompanying project/dependency licenses, with the SHA-256 supplied by the maintainer.
- An explicit explanation that this beta is unsigned, local-only, and default click-through. Never ask someone to ignore security software or a Windows warning. If they are uncertain about a warning, stop and verify the source, digest and signature status before continuing.
- No administrator privileges are expected or requested. No account, startup entry, remote control, telemetry, or internet service is required by the running application.

## Test in this order

1. Verify the SHA-256 of the downloaded executable (`Get-FileHash -Algorithm SHA256 .\SilkDesk.exe`), extract its folder, and run it normally if comfortable.
2. Open Settings with **Ctrl+Shift+P** and via the tray icon. Test switching Darwin, Wolf and Jumping; toggles, text legibility, multi-monitor placement, and exit/relaunch.
3. For Darwin, select each corner and automatic mode, allow a full construction cycle, touch/pluck the finished web, then check repair/rebuild and silk swing. Wolf and Jumping should not create a prey orb.
4. Use feeding and the care/history panel. Check the explicit one-shot food picker: left-click places, Escape/right-click cancels; try another monitor only if desired.
5. Check natural animation, stable planted feet, body/fur quality and responsiveness at your DPI and desired size, after idle and after pointer movement.
6. Move the pointer slowly near the spider, then try a quick approach and gentle visual play. Inspect how fear, attention and curiosity differ. The beta never moves your real pointer, injects clicks or drags the pointer. The normal desktop stays click-through; only explicitly entered temporary feeding and web-touch interactions receive clicks, and Escape cancels those interactions.
7. Close the app from Settings or the notification-area menu. No background process or tray icon should remain. Deleting the portable files removes the executable; the local preferences and care history are separate at `%LOCALAPPDATA%\SilkDesk`. If you want to reset those, close SilkDesk and delete only that application-specific folder after considering whether you want to retain your local care progress.

## Feedback to send

Report release version and digest, Windows 10/11 build, display scaling and optional GPU model; a brief reproduction sequence, expected vs actual behavior, and a rating for animation/fur/web physics. Screenshot or short clip of the pet/settings alone is helpful. Do not include account names, email, private desktop content, other apps, paths containing usernames, credentials or actual pointer histories. No personal data is necessary.

## Maintainer release checklist

- Review `git status`, source changes, commit author metadata and historical file names; manually inspect media and scan for accidental secrets before making the repository visible.
- Build and test with `--locked` and `--offline` after the dependency fetch. Use the following PowerShell command before building the portable EXE so compiler panic/source locations do not expose the build machine's user or checkout path:
  ```powershell
  $workspace = (Get-Location).Path
  $flags = @("--remap-path-prefix=$env:USERPROFILE=/rust-user", "--remap-path-prefix=$workspace=/silkdesk")
  if ($env:CARGO_HOME) { $flags += "--remap-path-prefix=$env:CARGO_HOME=/cargo" }
  $env:CARGO_ENCODED_RUSTFLAGS = $flags -join [char]31
  cargo build --locked --offline --release
  ```
  Scan the resulting executable for build-machine personal paths and credentials. Verify the exact release EXE with the local hidden smoke test (`silkdesk.exe --smoke-test`) in a normal Windows user session. Do not ship test-state files.
- Package the exact tested portable EXE + `LICENSE`, `THIRD_PARTY.md`, dependency licenses, these beta instructions and SHA-256 manifest; distribute only this intended package. Do not include `target/`, local configuration, development logs, credentials or unrelated files.
- Run a malware scan and record the artifact's SHA-256, version and unsigned/signed status. A hash detects accidental change; it does not establish that a binary is trustworthy without authentic provenance.
- Confirm a second tester has completed the core checklist and review any issues concerning input or privacy before broader distribution.
- No CI job automatically publishes a release. Tag/release/publish only following explicit maintainer decision and verification.

Türkçe kısa not: Önce tek bir gönüllü beta testçisi ile dene. Uygulama yönetici izni, hesap veya ağ bağlantısı istemez. `Ctrl+Shift+P` ayarları açar; tepsiden çıkabilirsin. İmleçle oyun tamamen görseldir: uygulama gerçek imleci hareket ettirmez, tıklama veya sürükleme üretmez. Yavaş yaklaşımı ve ani hareketi karşılaştır; geçici yem/ağ etkileşimi modlarından Esc ile çık. Hata bildiriminde yalnızca uygulamayı göster; kişisel dosya, ekran, şifre veya hesap bilgisi gönderme.
