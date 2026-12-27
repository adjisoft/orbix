# Contributing to Orbix

Bug reports, phone test results, ideas, code, pictures and music are all welcome. Please write in English.

## Test on a phone

This helps most at the moment, especially from phones with 3 or 4 GB of RAM.

1. Install the APK from [Releases](https://github.com/adjisoft/orbix/releases).
2. Open Orbix, tap **Phone test** and leave the screen alone for about 35 seconds.
3. Tap **Share report** and paste the text into a new [issue](https://github.com/adjisoft/orbix/issues), with the model of the phone.

[docs/PHONE-TESTING.md](docs/PHONE-TESTING.md) lists what else is worth trying.

## Report a bug

Say what you did, what you expected and what happened. Add the version, the phone or computer, and a screenshot if it can be seen. For crashes on a computer, add the output of `RUST_BACKTRACE=1 cargo run`.

## Change the code

1. For anything larger than a small fix, open an issue first, so that nobody works in vain.
2. Fork the repository and create a branch from `main`.
3. Make one change per pull request.
4. Run the checks:

   ```bash
   cargo test --release
   ./scripts/check.sh      # also takes screenshots; needs Linux and xvfb
   ```

5. Open the pull request. Say what changed and why, how you tested it, and add screenshots if the screen changed.

The build steps are in the [README](README.md#build). The rules of the code are in [AGENTS.md](AGENTS.md); they apply to people as well as to coding agents. The most important ones:

- Game rules and drawing stay apart, so that the rules can be tested. A new rule comes with a test.
- Real astronomy stays real. Give a source for new facts, and mark what is invented.
- Keep the screen open: new commands go to the devices (`orders` in `src/hud.rs`).
- Old saved games must still load.
- It has to run on a phone with 3 GB of RAM.

## Pictures, music and data

- Pictures are drawn by scripts in `tools/`. Send the script together with its result, and follow [docs/ASSETS.md](docs/ASSETS.md).
- Send only work of your own, or work whose licence allows noncommercial redistribution. Name the author, the source and the licence.
- Nothing copied from other games, films or brands.

## Work made with AI

It is allowed. You are responsible for it: read it, test it and be able to explain it.

## Licence of your contribution

Orbix is under the [PolyForm Noncommercial License 1.0.0](LICENSE). By sending a contribution you agree that it is published under the same licence, and you confirm that you have the right to do so. You keep your copyright.
