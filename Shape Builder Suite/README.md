# Shape Builder Suite

A shape‑layer workflow ScriptUI panel for EffectCraft. Create rectangle, ellipse, star or polygon shape layers, apply roundness, and export shape data to JSON.

## Using it

1. Open a composition in EffectCraft.
2. In **Create Shape**, pick a shape, set the size in pixels, and click **Create Shape**.
3. Select one or more shape layers and set **Roundness %**, then click **Apply to Selected**.
4. In **Export Shape Data**, enter a `.json` path and click **Export**.

The status line reports the result of each action.

## Installing

```sh
iscc "Shape Builder Suite.iss"
```

The installer copies `Shape Builder Suite.jsx` into `%APPDATA%\EffectCraft\Scripts\ScriptUI Panels`. Restart EffectCraft and open the panel via **Window ▸ Extensions**.

## License

MIT.
