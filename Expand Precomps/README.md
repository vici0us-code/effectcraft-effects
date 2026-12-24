# Expand Precomps

A workflow ScriptUI panel for EffectCraft. Expand selected pre-composition layers back into the current composition, with an optional forced mode and a dry-run preview.

## Using it

1. Open a composition in EffectCraft.
2. Select one or more pre-composition layers.
3. Optionally tick **Force** to unpack even if the pre-comp carries transforms, effects, masks, etc.
4. Click **Preview (Dry Run)** to inspect warnings without changing the project, or **Expand Precomps** to apply.

The status line reports warnings or errors.

## Installing

```sh
iscc "Expand Precomps.iss"
```

The installer copies `Expand Precomps.jsx` into `%APPDATA%\EffectCraft\Scripts\ScriptUI Panels`. Restart EffectCraft and open the panel via **Window ▸ Extensions**.

## License

MIT.
