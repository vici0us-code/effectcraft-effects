# Mocha Pro

A planar tracking and roto-mask panel for EffectCraft: tracks a plane with Perspective/Parallel Corner Pin or Transform trackers, applies the track (Corner Pin, Transform or Stabilize), and tracks a roto mask across the shot. In the spirit of the AE plugin of the same name.

ScriptUI panel (JavaScript/ExtendScript), installed into EffectCraft's `Scripts\ScriptUI Panels` folder.

## Using it

1. Select a layer to use as the **Motion Source**.
2. **Planar Track**: pick a tracker type and click **Track & Apply**.
   - **Perspective Corner Pin** — four-point planar track (the Mocha signature): analyzes the layer's pixels forward from the playhead, then applies a keyed Corner Pin to the target.
   - **Parallel Corner Pin** — three-point affine track, also applied as a Corner Pin.
   - **Transform** — tracks position, rotation and scale.
   - **Stabilize** — removes the tracked motion from the layer itself.
   - **Apply to** chooses the motion target: the layer directly above the tracked layer (After Effects' default, great for pinning a replacement over footage) or the tracked layer itself.
3. **Roto Mask**: draw one or more masks on the selected layer with the Pen tool, choose a method and direction, then click **Track Mask**. The mask's Path is keyed on every analyzed frame. Methods: Position, Position & Scale, Position, Scale & Rotation, Perspective and Position, Scale, Rotation & Skew. When the layer has several masks, the selected mask is used (or the only one).

The status line reports the tracker name and frame count, or the reason tracking stopped (for example, too little texture inside the mask).

## Notes

- Tracking runs against the selected layer, so make sure only the layer you want to track is selected.
- The layer must be footage, a composition or a solid — text and shape layers have no pixels to track.
- Analysis starts at the playhead and runs forward to the layer's out point.

## Installing

**Installer (Inno Setup 6):**

```sh
iscc "Mocha Pro.iss"
```

This writes `dist/MochaPro-1.0.0-setup.exe`, which copies `Mocha Pro.jsx` into `%APPDATA%\EffectCraft\Scripts\ScriptUI Panels`. Restart EffectCraft; the panel appears under **Window ▸ Extensions** (or the ScriptUI Panels menu).

**By hand:** copy `Mocha Pro.jsx` into the `Scripts\ScriptUI Panels` folder.

## License

MIT.
