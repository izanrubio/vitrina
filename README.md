<div align="center">
  <img src="docs/icon.svg" width="96" alt="">
  <h1>Vitrina</h1>
  <p><b>Everything you copy, on display.</b><br>A fast, good-looking clipboard history for Windows.</p>
  <p><a href="README.es.md">Español</a></p>
</div>

Press <kbd>Alt</kbd>+<kbd>V</kbd>, find what you copied, press <kbd>Enter</kbd>: it is pasted where you were typing.

![Vitrina suggesting code in an editor and links in a browser, searching, and changing its look](docs/demo.gif)

## Features

- **Fits where you are pasting.** Opened from your editor, it suggests code; from a browser, links; and it learns from what you paste in each app. Your latest copy always stays first.
- **See before you paste.** Full previews of images, colors, code, links and text.
- **Find it quickly.** Search as you type, ignoring accents, or filter by kind.
- **Keep what matters.** Pinned items have their own filter and are never dropped.
- **Private.** Your history is encrypted on your computer. No account, no network, no telemetry. Items that apps mark as confidential, as most password managers do, are skipped, and you can choose apps it never records from.
- **Yours.** Theme, glow, size, language, shortcut, where it opens, one-click pasting, how much it keeps and for how long.
- **English and Spanish**, light and dark, following Windows unless you say otherwise.

## Shortcuts

| Keys | Action |
| --- | --- |
| <kbd>Alt</kbd>+<kbd>V</kbd> | Open or close (change it in Settings) |
| <kbd>↑</kbd> <kbd>↓</kbd> | Move through the history |
| <kbd>Enter</kbd> | Paste the selected item |
| <kbd>Ctrl</kbd>+<kbd>1</kbd>…<kbd>9</kbd> | Paste one of the first nine |
| <kbd>Tab</kbd> | Next filter |
| <kbd>Ctrl</kbd>+<kbd>P</kbd> | Pin or unpin |
| <kbd>Ctrl</kbd>+<kbd>Del</kbd> | Delete |
| <kbd>Esc</kbd> | Close |

Vitrina starts with Windows and waits in the tray. Right-click its icon to change that, pause capture or clear the history.

## Good to know

- The last 500 items are kept (change it in Settings), plus every pinned one, in `%LOCALAPPDATA%\io.github.izanrubio.vitrina`.
- Files are encrypted by Windows for your user account. Other accounts and anyone who copies the files can't read them; programs you run yourself still could.
- Text is pasted without formatting. Copied files and texts over 1 MB are not recorded yet.
- Windows does not let Vitrina type into apps running as administrator. The item is still copied, so press <kbd>Ctrl</kbd>+<kbd>V</kbd>.

## Build from source

You need [Rust](https://rustup.rs) and the Visual Studio C++ build tools. The interface is drawn with [Rune](https://github.com/anomalyco/rune).

```sh
cargo test
VITRINA_TEST=1 cargo run         # a copy with its own history, next to the real one
cargo run --features demo -- --demo   # sample data
cargo build --release && makensis -DVERSION=0.5.0 installer.nsi   # the installer, with NSIS
```

The first build takes several minutes.

## License

[MIT](LICENSE)
