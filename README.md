# harper-sonnet: Sonnet plugin for Harper

A spell checking backend for KDE Sonnet that checks words with
[Harper](https://github.com/Automattic/harper). KDE applications that use Sonnet (KWrite, Kate,
KMail and the Qt text fields of other KDE applications) then underline the same words and offer
the same suggestions as Harper does in the browser extensions and in `harper-ls`.

This is an unofficial project. It is not affiliated with Automattic, and it builds on Harper's
language plugins, which so far exist only on Dronakurl's branch
[`feature/language-plugins`](https://github.com/Dronakurl/harper/tree/feature/language-plugins).

## How it works

- `src/lib.rs` is a Rust library with a C interface. English (US, British, Canadian, Australian,
  Indian) is checked by Harper's own spell checker. Every other language is checked by its
  language plugin `harper-<language>.wasm`, for example `harper-sk.wasm` for Slovak from
  [sk-spell/harper-sk](https://github.com/sk-spell/harper-sk), run by `harper-plugin-host`.
- Plugins are read from the same directory `harper-ls` uses, `~/.config/harper/plugins/`
  (`$XDG_CONFIG_HOME/harper/plugins`, or `HARPER_SONNET_PLUGIN_DIR`). The compiled module is
  cached in `~/.cache/harper/plugins/`. Sonnet offers a language only when its plugin is
  installed, under each code Sonnet has a language model for (`harper-pt.wasm` gives `pt_BR` and
  `pt_PT`); English is offered as `en_US`, the other English variants stay with Hunspell.
- Words added to the personal dictionary go to the `harper-ls` user dictionary
  (`~/.config/harper-ls/dictionary.txt` for English, `dictionary-<language>.txt` for the others),
  so they are shared with `harper-ls`.
- `plugin/` is the C++/Qt part, `sonnet_harper.so`, and a small test program that loads it the
  way Sonnet does.

Sonnet asks about one word at a time, so this gives spelling only, not grammar.

## Requirements

- KDE Frameworks 6.32 or 6.33 (`kf6-sonnet`); for a newer version see "Things to know"
- Qt 6 with its development files (`qt6-base-devel` on openSUSE, `qt6-base-dev` on Debian and
  Ubuntu), CMake, a C++17 compiler
- Rust 1.96 or newer; the first `cargo build` downloads Harper and the other
  crates, so it needs network access
- the language plugins you want, for example `harper-sk.wasm` for Slovak from the
  [latest plugin release](https://github.com/sk-spell/harper-sk/releases/latest) of
  sk-spell/harper-sk

Harper is taken from Dronakurl's branch at a fixed revision (see `Cargo.toml`). Use language
plugins built for the same version of the plugin interface; `harper-sk.wasm` 0.6.0 is.

## Build and test

```sh
cargo build --release --locked
cmake -S plugin -B build -DCMAKE_BUILD_TYPE=Release
cmake --build build

t=$(mktemp -d); mkdir "$t/plugins"; cp harper-sk.wasm "$t/plugins/"
HARPER_SONNET_PLUGIN_DIR="$t/plugins" XDG_CACHE_HOME="$t/cache" \
  HARPER_SONNET_USER_DICT="$t/dictionary.txt" \
  ./build/plugintest "$PWD/build/sonnet_harper.so"
```

`ctest --test-dir build` runs the same test with its own personal dictionary and cache in the build
directory and takes `harper-sk.wasm` from `~/.config/harper/plugins` (set
`-DHARPER_SONNET_TEST_PLUGIN_DIR=<dir>` for another directory); without the plugin it is skipped.

`cargo test --release` runs the Rust tests; the Slovak test is skipped when `harper-sk.wasm` is
not found. `cargo run --release --example suggest -- en_US hous` shows what the plugin answers for
a word.

### Building against another Harper tree

To build the plugin with your own checkout of Harper, patch all three crates and let Cargo update
them in `Cargo.lock`, starting from the committed `Cargo.lock`:

```sh
harper=/path/to/harper
patch='patch."https://github.com/Dronakurl/harper.git"'
set -- --config "$patch.harper-core.path=\"$harper/harper-core\"" \
  --config "$patch.harper-plugin-api.path=\"$harper/harper-plugin-api\"" \
  --config "$patch.harper-plugin-host.path=\"$harper/harper-plugin-host\""

git checkout -- Cargo.lock
cargo update "$@" harper-core harper-plugin-api harper-plugin-host
cargo build --release "$@"
```

Without `cargo update`, Cargo keeps the pinned `harper-core` for this crate whenever the version in
your checkout differs, and says nothing. The plugin would then contain two copies of Harper and
check English with the old one, so `src/lib.rs` does not compile in that case ("mismatched types" at
`harper_plugin_api::plugin_to_lint`). Do not commit the `Cargo.lock` changed by the patch.

## Install for one user

```sh
install -D -m 755 build/sonnet_harper.so ~/.local/lib64/plugins/kf6/sonnet/sonnet_harper.so
mkdir -p ~/.config/plasma-workspace/env
echo 'export QT_PLUGIN_PATH=$HOME/.local/lib64/plugins${QT_PLUGIN_PATH:+:$QT_PLUGIN_PATH}' \
  > ~/.config/plasma-workspace/env/harper-sonnet.sh
mkdir -p ~/.config/harper/plugins && cp harper-sk.wasm ~/.config/harper/plugins/

install -D -m 755 build/harper-sonnet-check ~/.local/bin/harper-sonnet-check
mkdir -p ~/.config/autostart
printf '[Desktop Entry]\nType=Application\nName=Harper Sonnet plugin check\nExec=%s --notify\nNoDisplay=true\n' \
  ~/.local/bin/harper-sonnet-check > ~/.config/autostart/harper-sonnet-check.desktop
```

Then log out and back in. Sonnet then uses Harper for English and for every language with a
plugin, because Harper rates itself above Hunspell. To keep Hunspell, set `defaultClient` to
`Hunspell`: `kwriteconfig6 --file KDE/Sonnet.conf --group General --key defaultClient Hunspell`.
The last three commands are optional: at every login
`harper-sonnet-check` tries to load the plugin and shows a notification when it no longer loads
(see "Things to know").

To remove the plugin, delete `sonnet_harper.so`, `harper-sonnet.sh`, `harper-sonnet-check` and
`harper-sonnet-check.desktop`.

## Install for all users

Installed into the system's Qt plugin directory, the plugin needs no `QT_PLUGIN_PATH` setting
(`qtpaths6 --plugin-dir` prints the directory, `/usr/lib64/qt6/plugins` on openSUSE):

```sh
sudo install -D -m 755 build/sonnet_harper.so "$(qtpaths6 --plugin-dir)/kf6/sonnet/sonnet_harper.so"
sudo install -D -m 755 build/harper-sonnet-check /usr/local/bin/harper-sonnet-check
```

Each user still puts the language plugins into `~/.config/harper/plugins/` and sets
`defaultClient=Harper` as above. A package manager replaces the plugin when KDE Frameworks are
updated; installed by hand, it has to be rebuilt after each `kf6-sonnet` update (see "Things to
know"). To remove it, delete the two files.

A binary package of the plugin must carry `LICENSE`, `LICENSES/`, `NOTICE` and
`THIRD-PARTY-LICENSES`. Whenever `Cargo.lock` changes, run `cargo fetch --locked` and regenerate
the last one with `scripts/third-party-licenses.py > THIRD-PARTY-LICENSES`.

## Things to know

- Each application that checks spelling loads its own copy of every language it uses, and with
  automatic language detection that usually means English as well as your language. With Slovak
  and English, KWrite took about 180 MB more than with Hunspell (measured 8 December 2026 with a
  build that, like the current revision, has the fix for the second copy of Harper's English
  dictionary, Automattic/harper#4071; see #3). The first word waits about 0.3 seconds; the very
  first start after installing a plugin takes about 4 seconds while the module is compiled.
- Sonnet has no public interface for plugins. `plugin/sonnet/` holds copies of its private
  headers from v6.32.0 (identical in v6.33.0), and the plugin depends on them. KDE Frameworks 6.32 changed these
  functions to take `QStringView`, and a plugin built against the 6.31 headers stopped loading
  without any message: Sonnet simply went back to Hunspell. **After every `kf6-sonnet` update, run
  `harper-sonnet-check`** (or let it run at login, see above). When it fails, copy the headers
  from the new Sonnet tag into `plugin/sonnet/`, add the version to `SONNET_HEADERS_VERSIONS`
  in `plugin/CMakeLists.txt` and rebuild. CMake warns when the installed Sonnet differs from the
  headers.
- English suggestions come from Harper, up to ten per word. Hunspell sometimes puts
  the intended word higher.

## License

Apache License 2.0 (`LICENSE`), except `plugin/sonnet/client_p.h` and
`plugin/sonnet/spellerplugin_p.h`, which come from KDE Sonnet and are under the GNU Lesser General
Public License 2.1 or later (`LICENSES/LGPL-2.1-or-later.txt`). Details in `NOTICE`. The built
plugin also contains the Rust crates listed with their licenses in `THIRD-PARTY-LICENSES`.
