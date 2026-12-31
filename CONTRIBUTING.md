# Taking part in Swell

Problems, ideas, corrections and code are all welcome. Please also read the [code of conduct](CODE_OF_CONDUCT.md).

## Without writing code

- **Something doesn't work:** [open an issue](https://github.com/Redwan002117/swell/issues/new/choose). For a problem with sound, say
  which Windows you have (`winver`) and add what `swell.exe --list | more` prints. It lists the names of your sound
  devices and programs, so read it before you post it.
- **You have a question:** ask it in the [discussions](https://github.com/Redwan002117/swell/discussions/categories/q-a).
- **You have an idea:** talk about it [there too](https://github.com/Redwan002117/swell/discussions/categories/ideas), or open an issue if it is
  already clear. Say what you want to do, not only what should be built.
- **Security:** never in an issue. [SECURITY.md](SECURITY.md) says how to report it in private.

## With code

For anything bigger than a small fix, open an issue first, so that no work is lost.

You need [Rust](https://rustup.rs), the Visual Studio C++ build tools, and Windows 10 or 11. [Node](https://nodejs.org) only for the website.

```powershell
git clone https://github.com/Redwan002117/swell
cd swell
git checkout preview
cargo run --release
```

What is in which file is in the [README](README.md#how-it-is-made).

1. Make a branch from `preview`. Pull requests go to `preview`, never to `main`: that one holds what is released.
2. Keep a pull request to one thing.
3. Before you send it, these three have to pass:

   ```powershell
   cargo fmt --check
   cargo clippy --all-targets -- -D warnings
   cargo test
   ```

4. Try it in Windows, and say in the pull request which version you used. For a change that can be seen, add a picture.
5. If people will notice it, add a line under the next version in `CHANGELOG.md`, in plain words, and run `node tools/changelog.mjs`.

## What fits Swell

- **Small.** The whole program stays below 850 KB. A new library needs a good reason.
- **Quiet.** No work while the window is closed, no account, no tracking.
- **For everybody.** Whatever you add works with the keyboard too, in light and dark, and on Windows 10. More in
  [ACCESSIBILITY.md](ACCESSIBILITY.md).

What you send is published under the [MIT licence](LICENSE), like the rest of Swell.
