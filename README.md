# Speed Reader

Shows text one word at a time on a fixed focus point. Paste text, or fetch a
Wikipedia page or news article from a link. Built with [Tauri](https://tauri.app):
the interface is `src/index.html`, and the Rust code in `src-tauri` downloads
web pages for it.

## Build

```sh
npm install
npx tauri build --bundles app    # macOS: src-tauri/target/release/bundle/macos/
npx tauri build --bundles nsis   # Windows: src-tauri/target/release/bundle/nsis/
```

The Windows installer and a macOS `.dmg` (Apple Silicon only) are also built by GitHub Actions: open the Actions tab,
choose **Build**, then **Run workflow**, or push a tag such as `v0.2.0`.
Both are under the finished run's **Artifacts**. A tag also publishes them under
**Releases**; first set the same version in `src-tauri/tauri.conf.json` and
`src-tauri/Cargo.toml`.
