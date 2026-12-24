# Film Stock Grade

A Rust/WebAssembly effect plug-in for EffectCraft (ABI 2) that applies a film-emulation grade with exposure, contrast, saturation, temperature, animated grain and highlight halation.

## Build

```sh
cargo build --release --target wasm32-unknown-unknown
```

This produces `target/wasm32-unknown-unknown/release/film_stock_grade.wasm`.

## Installing

```sh
iscc "Film Stock Grade.iss"
```

The installer copies the wasm plug-in into `%APPDATA%\EffectCraft\Plug-ins`. Restart EffectCraft to load it.

## Parameters

- Exposure (−2 to 2 EV)
- Contrast (0–200%)
- Saturation (0–200%)
- Temperature (−100 cool to 100 warm)
- Film Grain (0–100)
- Halation (0–100)

## License

MIT.
