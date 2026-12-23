# Rublux

A Roblox-style fan app for Android, written in Rust with [Slint](https://slint.dev).
Not affiliated with Roblox Corporation. All artwork is original.

## What works
- Sign up and log in (accounts stay on the device, passwords hashed with Argon2)
- Home, Discover (search, genres, favorites), Avatar editor, Catalog, More
- "Bits", a pretend currency: 1000 to start, plus 100 a day

Not built yet: playable games, friends, chat, or an online server.

## Get the APK
Open **Actions > Android APK**, pick the latest run and download `rublux-apk`.
Unzip it and install `rublux.apk` (Android 8 or newer).

To keep your data across updates, add the repository secrets
`RELEASE_KEYSTORE_B64` and `RELEASE_KEYSTORE_PASSWORD`. Without them each build is
signed with a new key, so you must uninstall the old app first.

## Develop
    cargo test
    cargo run          # desktop preview
    python3 assets/make_assets.py   # regenerate artwork
