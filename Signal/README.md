# Signal

An animation-expression panel for EffectCraft: applies wiggle, loop and smooth expressions to the properties selected in the timeline, or clears them. In the spirit of the AE plugin of the same name.

Signal is a ScriptUI panel (After Effects-style scripting).

## Presets

- **Wiggle** - `wiggle(frequency, amplitude)`, with editable values.
- **Loop Out (Cycle)** - `loopOut('cycle')`
- **Loop Out (Ping Pong)** - `loopOut('pingpong')`
- **Loop In (Cycle)** - `loopIn('cycle')`
- **Random Hold** - random value scale at 10 steps per second.
- **Smooth** - `smooth(0.2, 5)`

## Using it

1. Put `Signal.jsx` in the `Scripts/ScriptUI Panels` folder of EffectCraft's settings folder (`%APPDATA%\EffectCraft` on Windows), or run the installer.
2. Open it from the **Window** menu.
3. Select one or more properties in the timeline (they highlight), pick a preset and press **Apply**. **Clear** removes the expressions from the selected properties.

## Installing

**Installer (Inno Setup 6):**

```sh
iscc Signal.iss
```

This writes `dist/Signal-1.0.0-setup.exe`, which installs `Signal.jsx` into `%APPDATA%\EffectCraft\Scripts\ScriptUI Panels`.

**By hand:** copy `Signal.jsx` into that folder (or use File ▸ Scripts ▸ Install ScriptUI Panel…).

## License

MIT. EffectCraft scripting API by the EffectCraft project.
