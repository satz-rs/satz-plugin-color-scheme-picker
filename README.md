# Satz Color Scheme Picker

Let readers choose **System**, **Light** or **Dark** without leaving the
page. System follows the operating system. Light and Dark override it for
this site. The plugin ships a Tera partial and a small script in one Wasm
file. It needs no external service.

## Installation

Start with a Satz site that has a layout and a theme with both palettes.
[Verify a release](#verify-a-release) or [build a local module](#local-module).
Both methods set `MODULE`. From your site root, run

```sh
satz plugins install --local "$MODULE"
```

Append this table to `satz.toml`, using the version printed by the installer.

```toml
[[plugins]]
tag = "installed_source"
[plugins.value.key]
tag = "local"
value = { name = "satz-plugin-color-scheme-picker", version = "0.1.0" }
```

## Place the picker

For the Sidebar layout, create `templates/@satz-sidebar-layout/article.html`.

```jinja
{% extends "@satz-sidebar-layout/article.html" %}
{% block picker %}{% include "components/theme-picker.html" %}{% endblock %}
```

If you already override this template, add just the block. You can also
include the partial elsewhere in your layout. Run `satz build` and open
the site with `satz serve`.

Choose Dark and reload the page. The picker saves the choice under
`satz-color-mode` in local storage. System clears the saved choice. If the
browser blocks storage, the current page can still change palettes.
Multiple pickers share a single script and stay in sync on the page.

## Support a custom theme

The picker reads `--satz-schemes` on the root element. It stays hidden
unless that property is `light dark` and JavaScript is available. To
support both palettes, use the following rules and give your components
colors that respond to the active scheme.

```css
:root {
  --satz-schemes: light dark;
  color-scheme: light dark;
  color: light-dark(#202124, #f1f3f4);
  background: light-dark(#fff, #202124);
}
:root[data-satz-scheme="light"] { color-scheme: light; }
:root[data-satz-scheme="dark"] { color-scheme: dark; }
```

## Local module

From this checkout, run

```sh
rustup target add wasm32-unknown-unknown
cargo build --locked --release --target wasm32-unknown-unknown
dir="${CARGO_TARGET_DIR:-$PWD/target}/wasm32-unknown-unknown/release"
export MODULE="$(cd "$dir" && pwd)/satz-plugin-color-scheme-picker.wasm"
cp "$dir/satz_plugin_color_scheme_picker.wasm" "$MODULE"
```

Cargo may hard-link the output. The copy gives Satz a standalone file to install.

## Verify a release

The signature and build attestation cover `satz-plugin-color-scheme-picker.wasm`.
Unpack the download before verification. Only install the module after
both checks pass. The same signature works on the installed bytes.

Use GitHub CLI and Cosign in an empty directory. Set `TAG` to the release tag
and `COMMIT` to the full commit ID you reviewed. Stop if either check fails.

```sh
set -eu
: "${TAG:?Set the reviewed release tag}" "${COMMIT:?Set the reviewed commit ID}"
repo=satz-rs/satz-plugin-color-scheme-picker
workflow="$repo/.github/workflows/artifacts.yml"
file=satz-plugin-color-scheme-picker.wasm
assets=$(gh release view "$TAG" --repo "$repo" --json assets --jq '.assets[].name')
download="$file"
if printf '%s\n' "$assets" | grep -Fxq "$file.gz"; then download="$file.gz"; fi
gh release download "$TAG" --repo "$repo" -p "$download" -p "$file.sigstore.json"
if [ "$download" != "$file" ]; then gzip -dk "$download"; fi
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity "https://github.com/$workflow@refs/tags/$TAG" \
  --certificate-oidc-issuer https://token.actions.githubusercontent.com "$file"
gh attestation verify "$file" --repo "$repo" \
  --signer-workflow "$workflow" --source-ref "refs/tags/$TAG" \
  --source-digest "$COMMIT" --deny-self-hosted-runners
sha256sum "$download"
export MODULE="$PWD/$file"
```

## Project

[Contributing](CONTRIBUTING.md) · [Accessibility](ACCESSIBILITY.md) ·
[Security](SECURITY.md) · [Code of conduct](CODE_OF_CONDUCT.md)

Licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE).
