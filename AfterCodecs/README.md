# AfterCodecs

A fast encode/export panel for EffectCraft: queues the active comp with tuned codec settings (format, quality, bitrate, ProRes profile, output path) and optionally renders it right away. In the spirit of the AE plugin of the same name.

AfterCodecs is a ScriptUI panel (After Effects-style scripting).

## What it does

- **Format** - H.264 (MP4), ProRes (MOV), PNG Sequence or GIF.
- **ProRes Profile** - proxy / lt / standard / hq / 4444 / 4444xq (used when ProRes is selected).
- **Quality (1-100)** and **Bitrate kbps** - encoder settings for H.264.
- **Output path** - where the render goes; leave the extension off and the right one is added (`.mp4`, `.mov`, `_[#####].png`, `.gif`). Leave it empty to keep EffectCraft's default output.
- **Add to Queue** - queues the active comp with these settings without rendering.
- **Render Now** - queues it and starts rendering immediately. If an item already queued writes to the same output path it is replaced first, so pressing Render Now twice just re-renders (EffectCraft never lets one render write a file twice).

## Using it

1. Put `AfterCodecs.jsx` in the `Scripts/ScriptUI Panels` folder of EffectCraft's settings folder (`%APPDATA%\EffectCraft` on Windows), or run the installer.
2. Open it from the **Window** menu.
3. Open the comp you want to export, tune the settings and press **Add to Queue** or **Render Now**.

## Installing

**Installer (Inno Setup 6):**

```sh
iscc "AfterCodecs.iss"
```

This writes `dist/AfterCodecs-1.0.0-setup.exe`, which installs `AfterCodecs.jsx` into `%APPDATA%\EffectCraft\Scripts\ScriptUI Panels`.

**By hand:** copy `AfterCodecs.jsx` into that folder (or use File ▸ Scripts ▸ Install ScriptUI Panel…).

## License

MIT. EffectCraft scripting API by the EffectCraft project.
