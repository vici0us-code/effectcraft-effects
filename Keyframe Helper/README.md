# Keyframe Helper

A keyframe and layer utility ScriptUI panel for EffectCraft. Provides quick access to Easy Ease, adding keyframes at the CTI, revealing keyframes, and freezing frames.

## Using it

1. Open a composition and select layers or animated properties.
2. Choose **Both / In / Out** and click **Easy Ease**.
3. Click **Add Keyframe at CTI** to key selected properties at the current time.
4. Click **Reveal Keyframes** to reveal animated properties in the timeline.
5. Use **Freeze Frame** or **Freeze on Last Frame** to hold a frame on selected layers.

## Installing

```sh
iscc "Keyframe Helper.iss"
```

The installer copies `Keyframe Helper.jsx` into `%APPDATA%\EffectCraft\Scripts\ScriptUI Panels`. Restart EffectCraft and open the panel via **Window ▸ Extensions**.

## License

MIT.
