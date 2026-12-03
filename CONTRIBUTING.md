# Contributing to Foxhound Velocity

Contributions, bug reports, profiling traces, and pull requests are welcome!

## 1. Strict Asset & Privacy Policy (Rule #1)

**Never attach, paste, or commit anything from a proprietary game or personal environment:**
- No game executables, `.rpf`/`.xvd`/`.dds`/`.wav`/`.xma` assets, extracted shaders, or `bcpack-tables*` files.
- No personal Windows paths (`C:\Users\<yourname>\...`), dump folder names, or credentials/tokens.

Every PR and commit is checked automatically by:
```powershell
cargo xtask policy
```
Install the local pre-commit hook once with:
```powershell
cargo xtask install-hooks
```

## 2. Development & Testing

Before opening a pull request:
1. Run the asset policy and anti-leak check:
   ```powershell
   cargo xtask policy
   ```
2. Verify workspace compilation:
   ```powershell
   cargo check --workspace --locked
   cargo check --workspace --all-features --locked
   ```
3. Run the game-free unit tests:
   ```powershell
   cargo test --locked -p victory-core -p victory-pe -p victory-loader -p victory-formats -p victory-pipeline -p victory-game -p victory-hle -p xtask
   ```
4. If modifying `launcher/Launcher.cs`, verify compilation with:
   ```powershell
   .\scripts\build-launcher.ps1
   ```

## 3. Benchmarking Guidelines

When submitting performance improvements:
- State your exact GPU, CPU, RAM, OS, NVIDIA/AMD driver version, console profile (`Series S` / `Series X`), upscaler mode, and whether Frame Generation is **OFF** or **ON**.
- Keep **native FPS** strictly separated from **Frame Generation presented FPS**.
- Provide A/B comparisons over identical scenes and pre-warmed caches.

## 4. License

By contributing to **Foxhound Velocity**, you agree that your contributions are licensed under the **GNU General Public License v3.0 or later (`GPL-3.0-or-later`)** as specified in [LICENSE](LICENSE).
