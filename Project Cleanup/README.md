# Project Cleanup

A cleanup ScriptUI panel for EffectCraft. Purge caches and memory, remove unused footage, and delete all markers in the active composition.

## Using it

1. Open a project/composition in EffectCraft.
2. Use **Caches & Memory** to purge all caches or just memory & disk.
3. Use **Project Cleanup** to remove unused footage or clear all markers in the active composition.
4. The status line reports the result.

## Installing

```sh
iscc "Project Cleanup.iss"
```

The installer copies `Project Cleanup.jsx` into `%APPDATA%\EffectCraft\Scripts\ScriptUI Panels`. Restart EffectCraft and open the panel via **Window ▸ Extensions**.

## License

MIT.
