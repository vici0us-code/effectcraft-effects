# Beat Marker

A beat-detection panel for EffectCraft: it finds the beats in audio and drops markers on them, so edits, keyframes and animation can snap to the music.

Beat Marker is a ScriptUI panel (JavaScript/ExtendScript), not a pixel effect: it reads the audio's amplitude, estimates the tempo and beat positions, and places markers on the composition or the selected layers.

## What it does

- **Detect Beats** analyzes the composition's audible audio and adds a marker on every beat.
- **BPM Grid** adds markers on a fixed tempo and offset instead, no audio needed.
- **Clear** removes the markers from the target.
- Markers go to **comp markers**, **selected layers** or both.

## Audio formats

Because detection runs on the composition's audio through EffectCraft's own media pipeline (Animation ▸ Keyframe Assistant ▸ Convert Audio to Keyframes), it works with every audio format EffectCraft can decode: **WAV, MP3, MP4/M4A (AAC), FLAC, AIFF, Opus, AC3** and so on.

A WAV path can also be typed into the file field to analyze a file directly, without a layer (PCM 8/16/24/32-bit or 32-bit float). Reading it requires the file to be inside the project's folder, or **Settings ▸ Scripting & Expressions ▸ Allow Scripts to Write Files and Access Network** turned on.

## Using it

1. Put `Beat Marker.jsx` in the `Scripts/ScriptUI Panels` folder of EffectCraft's settings folder (`%APPDATA%\EffectCraft` on Windows), or run the installer.
2. Open it from the **Window** menu.
3. Open a composition with the music in it, set the BPM range and press **Detect Beats**.

Notes:

- The whole composition's audible audio is analyzed (effects and layer switches included) over the work area, so solo or mute layers and set the work area to analyze one section.
- The helper layer Convert Audio to Keyframes creates is removed again after analysis.

## Installing

**Installer (Inno Setup 6):**

```sh
iscc Beat Marker.iss
```

This writes `dist/BeatMarker-1.0.0-setup.exe`, which installs `Beat Marker.jsx` into `%APPDATA%\EffectCraft\Scripts\ScriptUI Panels`.

**By hand:** copy `Beat Marker.jsx` into that folder (or use File ▸ Scripts ▸ Install ScriptUI Panel…).

## How the detection works

The audio becomes a per-frame amplitude envelope (via Convert Audio to Keyframes for the comp, or a ~23 ms energy envelope for a WAV path), turned into onset strengths: log-compressed rises, smoothed, with a local average removed. Tempo comes from the envelope's autocorrelation, with a preference for the octave closest to 120 BPM, then a comb-filter refinement gives the exact period and phase. Every beat is marked until the end of the comp.

## License

MIT. EffectCraft scripting API by the EffectCraft project.
