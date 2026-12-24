// Beat Marker.jsx: detects beats and adds markers to the composition or the
// selected layers, as a dockable ScriptUI panel.
//
// Detection runs on the composition's audible audio through EffectCraft's own
// media pipeline (Animation > Keyframe Assistant > Convert Audio to Keyframes),
// so every audio format EffectCraft can decode works: WAV, MP3, MP4/M4A, FLAC,
// AIFF, Opus and so on. A WAV path can also be analyzed directly, without a layer.
// A BPM Grid mode drops markers on a fixed tempo instead, no audio needed.

(function (thisObj) {
  // ---------------------------------------------------------------- WAV reading

  function signed(s, o, bytes) {
    var v = 0, i;
    for (i = 0; i < bytes; i++) v |= s.charCodeAt(o + i) << (8 * i);
    var half = Math.pow(2, bytes * 8 - 1);
    return v >= half ? v - half * 2 : v;
  }

  function float32(s, o) {
    var b0 = s.charCodeAt(o), b1 = s.charCodeAt(o + 1), b2 = s.charCodeAt(o + 2), b3 = s.charCodeAt(o + 3);
    var sign = (b3 & 0x80) ? -1 : 1, exp = ((b3 & 0x7f) << 1) | (b2 >> 7), mant = ((b2 & 0x7f) << 16) | (b1 << 8) | b0;
    if (exp === 0) return sign * mant * Math.pow(2, -149);
    if (exp === 255) return 0;
    return sign * (1 + mant / 8388608) * Math.pow(2, exp - 127);
  }

  /** Read a WAV file into {rate, mono} (mono downmix, -1..1). */
  function readWav(path) {
    var f = new File(path);
    f.encoding = "BINARY";
    if (!f.open("r")) throw new Error("Cannot open " + path);
    var s = f.read();
    f.close();
    function u16(o) { return s.charCodeAt(o) | (s.charCodeAt(o + 1) << 8); }
    function u32(o) { return (s.charCodeAt(o) | (s.charCodeAt(o + 1) << 8) | (s.charCodeAt(o + 2) << 16) | (s.charCodeAt(o + 3) << 24)) >>> 0; }
    if (s.substr(0, 4) !== "RIFF" || s.substr(8, 4) !== "WAVE") throw new Error("Not a WAV file (use the composition's audio for other formats): " + path);
    var pos = 12, fmt = null, dataAt = -1, dataLen = 0, id, size;
    while (pos + 8 <= s.length) {
      id = s.substr(pos, 4);
      size = u32(pos + 4);
      if (id === "fmt ") {
        fmt = { format: u16(pos + 8), channels: u16(pos + 10) || 1, rate: u32(pos + 12), bits: u16(pos + 22) };
        if (fmt.format === 0xfffe && size >= 26) fmt.format = u16(pos + 8 + 24); // WAVE_FORMAT_EXTENSIBLE
      } else if (id === "data") {
        dataAt = pos + 8;
        dataLen = Math.min(size, s.length - dataAt);
        if (fmt) break;
      }
      pos += 8 + size + (size & 1);
    }
    if (!fmt || dataAt < 0) throw new Error("WAV has no fmt/data chunk");
    var ch = fmt.channels, bps = fmt.bits >> 3, frameBytes = bps * ch;
    var frames = Math.floor(dataLen / frameBytes);
    var mono = new Float32Array(frames);
    var i, c;
    for (i = 0; i < frames; i++) {
      var off = dataAt + i * frameBytes, acc = 0;
      for (c = 0; c < ch; c++) {
        var o = off + c * bps, v = 0;
        if (fmt.format === 3 && fmt.bits === 32) v = float32(s, o);
        else if (fmt.bits === 8) v = (s.charCodeAt(o) - 128) / 128;
        else if (fmt.bits === 16) v = signed(s, o, 2) / 32768;
        else if (fmt.bits === 24) v = signed(s, o, 3) / 8388608;
        else if (fmt.bits === 32) v = signed(s, o, 4) / 2147483648;
        acc += v;
      }
      mono[i] = acc / ch;
    }
    if (!frames) throw new Error("WAV has no audio frames");
    return { rate: fmt.rate || 44100, mono: mono };
  }

  // ---------------------------------------------------------------- analysis

  /** Onset strength from a per-frame energy series: {env, rate}. */
  function onsetStrength(energy, rate) {
    var n = energy.length, i, k, m;
    // Log compression, then the positive difference: rises in loudness are onsets.
    var flux = new Float32Array(n);
    for (i = 1; i < n; i++) {
      var d = Math.log(1 + 100 * energy[i]) - Math.log(1 + 100 * energy[i - 1]);
      flux[i] = d > 0 ? d : 0;
    }
    // Smooth, then subtract a ~1 s moving average so a loud section doesn't win by itself.
    var half = Math.max(1, Math.round(rate / 2)), env = new Float32Array(n);
    for (i = 0; i < n; i++) {
      var lo = Math.max(0, i - 1), hi = Math.min(n - 1, i + 1), sum = 0, avg = 0;
      for (k = lo; k <= hi; k++) sum += flux[k];
      var sm = sum / (hi - lo + 1);
      m = 0;
      for (k = Math.max(0, i - half); k <= Math.min(n - 1, i + half); k++) m += flux[k];
      avg = m / (Math.min(n - 1, i + half) - Math.max(0, i - half) + 1);
      env[i] = sm > avg ? sm - avg : 0;
    }
    return { env: env, rate: rate };
  }

  /** Onset envelope of mono samples at ~43 frames per second. */
  function onsetEnvelope(mono, sampleRate) {
    var hop = Math.max(1, Math.round(sampleRate / 43));
    var n = Math.floor(mono.length / hop);
    var energy = new Float32Array(n), i, j, acc;
    for (i = 0; i < n; i++) {
      acc = 0;
      for (j = i * hop; j < (i + 1) * hop; j++) acc += mono[j] * mono[j];
      energy[i] = Math.sqrt(acc / hop);
    }
    return onsetStrength(energy, sampleRate / hop);
  }

  /** The comp's audible audio as an onset envelope, at the comp frame rate.
   *  Uses Convert Audio to Keyframes, so any format the app decodes works, and
   *  the helper null it makes is removed again. */
  function compEnvelope(comp) {
    var cmd = app.findMenuCommandId("Convert Audio to Keyframes");
    if (!cmd) throw new Error("Convert Audio to Keyframes is not available");
    var before = comp.numLayers;
    app.executeCommand(cmd);
    if (comp.numLayers !== before + 1) throw new Error("Convert Audio to Keyframes made no layer");
    var helper = comp.layer(1);
    var slider = helper.property("Effects").property("Both Channels").property("Slider");
    var n = slider.numKeys, values = new Float32Array(n), t0 = n ? slider.keyTime(1) : 0;
    for (var i = 1; i <= n; i++) values[i - 1] = Number(slider.keyValue(i));
    // Remove the helper: the command selects it.
    var sel = comp.selectedLayers;
    if (sel.length === 1 && sel[0].name === helper.name) {
      app.executeCommand(app.findMenuCommandId("Clear"));
    } else {
      helper.guideLayer = true;
      helper.audioEnabled = false;
    }
    if (!n) throw new Error("No audio keys were made: is the composition silent?");
    var analysis = onsetStrength(values, comp.frameRate);
    analysis.t0 = t0;
    return analysis;
  }

  /** Tempo and phase from the onset envelope: {bpm, period, phase} in envelope frames. */
  function detectGrid(env, rate, minBpm, maxBpm, sensitivity) {
    var n = env.length, i, k;
    var max = 0;
    for (i = 0; i < n; i++) if (env[i] > max) max = env[i];
    if (max <= 0) throw new Error("No onsets found: is the audio silent?");
    // Sensitivity decides which onsets count.
    var cut = max * (100 - sensitivity) / 100 * 0.3;
    var e = new Float32Array(n);
    for (i = 0; i < n; i++) e[i] = env[i] > cut ? env[i] : 0;

    var minLag = Math.max(2, rate * 60 / maxBpm), maxLag = rate * 60 / minBpm;
    var bestLag = minLag, bestScore = -1, lag;
    for (lag = Math.ceil(minLag); lag <= Math.floor(maxLag); lag++) {
      var sc = 0, cnt = 0;
      for (i = 0; i + lag < n; i++) { sc += e[i] * e[i + lag]; cnt++; }
      sc = cnt ? sc / cnt : 0;
      if (sc > bestScore) { bestScore = sc; bestLag = lag; }
    }
    if (bestScore <= 0) throw new Error("Could not find a tempo in the BPM range");

    // Autocorrelation can lock to half or double the beat: among near-best lags,
    // prefer the tempo closest to 120 BPM.
    var period = bestLag, bestPrior = -1;
    for (lag = Math.ceil(minLag); lag <= Math.floor(maxLag); lag++) {
      var s2 = 0, c2 = 0;
      for (i = 0; i + lag < n; i++) { s2 += e[i] * e[i + lag]; c2++; }
      s2 = c2 ? s2 / c2 : 0;
      if (s2 < bestScore * 0.92) continue;
      var prior = Math.abs(60 * rate / lag - 120);
      if (bestPrior < 0 || prior < bestPrior) { bestPrior = prior; period = lag; }
    }

    // Refine the period and find the beat phase by comb scoring.
    var best = { score: -1, period: period, phase: 0 };
    var p, ph;
    for (p = period - 1; p <= period + 1; p += 0.02) {
      if (p <= 0) continue;
      for (ph = 0; ph < p; ph += 0.25) {
        var sc2 = 0;
        for (k = 0; ph + k * p < n; k++) sc2 += e[Math.round(ph + k * p)];
        if (sc2 > best.score) best = { score: sc2, period: p, phase: ph };
      }
    }
    return { bpm: 60 * rate / best.period, period: best.period, phase: best.phase };
  }

  // ---------------------------------------------------------------- markers

  function markerProps(comp, target) {
    var list = [], i;
    if (target !== "Layer Markers (selected)") list.push(comp.markerProperty);
    if (target !== "Comp Markers") {
      var layers = comp.selectedLayers;
      for (i = 0; i < layers.length; i++) list.push(layers[i].marker);
    }
    return list;
  }

  function addMarkers(comp, times, target, label) {
    var props = markerProps(comp, target), count = 0, pi, i;
    for (pi = 0; pi < props.length; pi++)
      for (i = 0; i < times.length; i++) {
        props[pi].setValueAtTime(times[i], new MarkerValue(label));
        count++;
      }
    return count;
  }

  function clearMarkers(comp, target) {
    var props = markerProps(comp, target), removed = 0, pi;
    for (pi = 0; pi < props.length; pi++)
      while (props[pi].numKeys > 0) {
        props[pi].removeKey(props[pi].numKeys);
        removed++;
      }
    return removed;
  }

  // ---------------------------------------------------------------- panel

  var ui = thisObj instanceof Panel ? thisObj : new Window("palette", "Beat Marker", undefined, { resizeable: true });
  ui.orientation = "column";
  ui.alignChildren = ["fill", "top"];
  ui.spacing = 8;
  ui.margins = 12;

  ui.add("statictext", undefined, "Detects beats in the composition's audio and adds markers.", { name: "info" });

  ui.add("statictext", undefined, "WAV path (empty: the composition's audio)");
  var filePath = ui.add("edittext", undefined, "", { name: "file" });
  filePath.characters = 30;

  var detectGroup = ui.add("panel", undefined, "Detection");
  detectGroup.orientation = "column";
  detectGroup.alignChildren = ["fill", "top"];
  detectGroup.margins = 10;

  var bpmRow = detectGroup.add("group");
  bpmRow.add("statictext", undefined, "BPM range");
  var minBpm = bpmRow.add("edittext", undefined, "60", { name: "minbpm" });
  minBpm.characters = 4;
  bpmRow.add("statictext", undefined, "to");
  var maxBpm = bpmRow.add("edittext", undefined, "200", { name: "maxbpm" });
  maxBpm.characters = 4;

  detectGroup.add("statictext", undefined, "Sensitivity");
  var sens = detectGroup.add("slider", undefined, 50, 0, 100, { name: "sens" });

  var markerGroup = ui.add("panel", undefined, "Markers");
  markerGroup.orientation = "column";
  markerGroup.alignChildren = ["fill", "top"];
  markerGroup.margins = 10;
  var target = markerGroup.add("dropdownlist", undefined, ["Comp Markers", "Layer Markers (selected)", "Both"], { name: "target" });
  target.selection = 0;
  var gridRow = markerGroup.add("group");
  gridRow.add("statictext", undefined, "Grid BPM");
  var bpmField = gridRow.add("edittext", undefined, "120", { name: "bpm" });
  bpmField.characters = 5;
  gridRow.add("statictext", undefined, "Offset s");
  var offsetField = gridRow.add("edittext", undefined, "0", { name: "offset" });
  offsetField.characters = 4;

  var buttons = ui.add("group");
  buttons.alignment = ["fill", "top"];
  var detectBtn = buttons.add("button", undefined, "Detect Beats", { name: "detect" });
  var gridBtn = buttons.add("button", undefined, "BPM Grid", { name: "grid" });
  var clearBtn = buttons.add("button", undefined, "Clear", { name: "clear" });

  var status = ui.add("statictext", undefined, "Ready.", { name: "status" });
  status.alignment = ["fill", "top"];

  function setStatus(text) { status.text = text; }

  function activeComp() {
    var item = app.project ? app.project.activeItem : null;
    if (item && item instanceof CompItem) return item;
    var proj = app.project;
    if (proj && proj.numItems === 1 && proj.item(1) instanceof CompItem) return proj.item(1);
    return null;
  }

  function targetText() { return target.selection ? String(target.selection) : "Comp Markers"; }

  detectBtn.onClick = function () {
    var comp = activeComp();
    if (!comp) { setStatus("Open a composition first."); return; }
    try {
      var path = filePath.text ? String(filePath.text).replace(/^\s+|\s+$/g, "") : "";
      var analysis, source;
      if (path) {
        var wav = readWav(path);
        analysis = onsetEnvelope(wav.mono, wav.rate);
        analysis.t0 = 0;
        source = "WAV";
      } else {
        analysis = compEnvelope(comp);
        source = "comp audio";
      }
      var grid = detectGrid(analysis.env, analysis.rate, parseFloat(minBpm.text) || 60, parseFloat(maxBpm.text) || 200, Number(sens.value));
      var times = [], t;
      for (t = grid.phase; ; t += grid.period) {
        var at = analysis.t0 + t / analysis.rate;
        if (at >= comp.duration) break;
        times.push(at);
      }
      var count = addMarkers(comp, times, targetText(), "Beat");
      setStatus("Detected " + grid.bpm.toFixed(1) + " BPM from " + source + ": " + times.length + " beats, " + count + " marker(s).");
    } catch (err) {
      setStatus("Error: " + (err && err.message ? err.message : err));
    }
  };

  gridBtn.onClick = function () {
    var comp = activeComp();
    if (!comp) { setStatus("Open a composition first."); return; }
    var bpm = parseFloat(bpmField.text);
    if (!(bpm > 0)) { setStatus("Grid BPM must be a number above 0."); return; }
    var offset = parseFloat(offsetField.text) || 0;
    var period = 60 / bpm, times = [], t;
    for (t = offset; t < comp.duration; t += period) if (t >= 0) times.push(t);
    var count = addMarkers(comp, times, targetText(), "Beat");
    setStatus(count + " marker(s) on a " + bpm + " BPM grid.");
  };

  clearBtn.onClick = function () {
    var comp = activeComp();
    if (!comp) { setStatus("Open a composition first."); return; }
    setStatus(clearMarkers(comp, targetText()) + " marker(s) cleared.");
  };

  if (ui instanceof Window) ui.show();
  else ui.layout.layout(true);
})(this);
