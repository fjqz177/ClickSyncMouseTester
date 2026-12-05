# Third-Party Notices

ClickSync Mouse Tester is distributed under the MIT License (see LICENSE).
This file records the licenses of the main third-party components that are
compiled into or shipped with the application. It is not an exhaustive list of
transitive Rust dependencies; Cargo.lock is the authoritative dependency list.

## GPUI 0.2.2 (vendored)

- License: Apache-2.0
- License text: vendor/gpui-0.2.2/LICENSE-APACHE
- Source: https://crates.io/crates/gpui/0.2.2
- Local changes: vendor/gpui-0.2.2.patch; source record in vendor/GPUI-SOURCE.toml

## Space Grotesk

- License: SIL Open Font License 1.1
- License text: assets/licenses/SpaceGrotesk-OFL.txt
- Files: assets/fonts/SpaceGrotesk/*.ttf

## Brand marks

- Brand names and logos in assets/brand/ remain trademarks of their owners.
- They are used only to identify the device under test and do not grant any
  trademark license.

## Rust dependencies

Run `cargo metadata --format-version 1` (or a license-audit tool such as
`cargo-about`/`cargo-deny`) to inspect every transitive dependency and its
license. New dependencies must keep the repository's exact-pin policy.
