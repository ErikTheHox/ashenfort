// Ashenfort in a browser: starts the game (ashenfort.wasm) on the page's canvas with
// miniquad's loader (gl.js, which must be loaded first), and hands the game
// the page's address as its command line: play/?seed=7&map=fjord is --seed 7 --map fjord
// (src/browser.rs in the game's repository). And it is the game's sound device there:
// the sound files beside this script (audio/), fetched one after another once the game
// runs and played with the browser's Web Audio (src/audio_web.rs).
(function () {
  'use strict';

  // The arguments, one to a line.
  var lines = [];
  new URLSearchParams(location.search).forEach(function (value, key) {
    lines.push('--' + key);
    if (value !== '') lines.push(value);
  });
  var bytes = new TextEncoder().encode(lines.join('\n'));

  var canvas = document.getElementById('glcanvas');

  miniquad_add_plugin({
    name: 'ashenfort',
    version: 2,
    register_plugin: function (imports) {
      imports.env.af_args_len = function () { return bytes.length; };
      imports.env.af_args_read = function (at) { new Uint8Array(wasm_memory.buffer, at, bytes.length).set(bytes); };
      // Fullscreen. Whether the canvas has the screen is the page's to say (the browser's
      // own Esc leaves it without the game's doing). And the loader's switch, in place of
      // its own: that one asks to leave a fullscreen the page is not in, which a browser
      // refuses with an error nobody catches (DEFAULTS in the settings did it). Here
      // nothing is asked that is already so, and a refusal - a browser lets a page take
      // the screen only just after a click or a key - is let be.
      var full = function () { return (document.fullscreenElement || document.webkitFullscreenElement) === canvas; };
      imports.env.af_fullscreen = function () { return full() ? 1 : 0; };
      imports.env.sapp_set_fullscreen = function (on) {
        if (!!on === full()) return;
        try {
          var asked = on ? (canvas.requestFullscreen || canvas.webkitRequestFullscreen).call(canvas)
                         : (document.exitFullscreen || document.webkitExitFullscreen).call(document);
          if (asked && asked.catch) asked.catch(function () {});
        } catch (e) { /* a browser with no fullscreen: the game stays in its page */ }
      };
      imports.env.af_save_len = function () { return saved ? saved.length : 0; };
      imports.env.af_save_read = function (at) { new Uint8Array(wasm_memory.buffer, at, saved.length).set(saved); };
      imports.env.af_save_put = function (at, len) {
        if (!store) return 0;
        saved = new Uint8Array(wasm_memory.buffer, at, len).slice();
        keep(saved);
        return 1;
      };
      sound(imports.env);
    }
  });

  // The save (src/save.rs): one, the player's, kept in this browser's IndexedDB - not
  // localStorage, which holds a few MB of text where a town's save is MB of bytes. It is
  // read before the game starts (below), so the game has it at once; SAVE hands the game's
  // bytes over, and they are written while the game goes on. The browser is asked to keep
  // the site's storage (persist) when it is first used, so it is not cleared to make room.
  var saved = null, store = null;
  function keep(bytes) {
    if (navigator.storage && navigator.storage.persist) navigator.storage.persist().catch(function () {});
    var put = store.transaction('saves', 'readwrite');
    put.objectStore('saves').put(bytes, 'save');
    put.onerror = put.onabort = function () {
      say('the game could not be kept in this browser (' + (put.error ? put.error.name : 'no room') + '). It is still running: play on, and try SAVE again later.', false);
    };
  }
  function open_saves(then) {
    var done = false, go = function () { if (!done) { done = true; then(); } };
    // A browser that keeps nothing (some private windows) or answers late: the game starts
    // without a save, and SAVE says it could not save.
    setTimeout(go, 3000);
    try {
      var ask = indexedDB.open('ashenfort', 1);
      ask.onupgradeneeded = function () { ask.result.createObjectStore('saves'); };
      ask.onerror = go;
      ask.onsuccess = function () {
        var db = ask.result, get;
        try { get = db.transaction('saves').objectStore('saves').get('save'); } catch (e) { return go(); }
        get.onsuccess = function () {
          if (done) return;
          store = db;
          if (get.result) saved = new Uint8Array(get.result);
          go();
        };
        get.onerror = go;
      };
    } catch (e) { go(); }
  }

  // The sound (src/audio_web.rs asks; what is heard when is the game's to decide,
  // src/audio.rs). Three tracks - effects, ambience, music - into one way out.
  //  - Effects: audio/sfx/NAME.ogg, all fetched in the background from the start, a few
  //    at a time, and unpacked as they come. Till one is here it is not heard.
  //  - Beds (the looped ambience: forest, river, rain ...) are among them, but unpacked
  //    only when first to be heard: 20 s of sound each, 7 MB unpacked.
  //  - Music: audio/music/NAME.ogg, a tune fetched when it is to play, and played as it
  //    arrives (an <audio> element), never unpacked whole.
  // A browser lets a page sound only once it has been clicked or a key pressed in it:
  // till then the game is told the device is not ready, and starts nothing. A hidden
  // page is silent (the game stands still there).
  function sound(env) {
    var Context = window.AudioContext || window.webkitAudioContext;
    var ctx = null, out = null, stamp = '';
    var files = [];      // effects, by number: { name, bytes, buffer, bed, wanted, asked }
    var tunes = [];      // the tunes' names, by number
    var beds = [];       // by number: { file, from, level, gain, node }
    var tune = null;     // the tune playing: { el, gain, over }
    var heard = null;    // the sound list's file: { node, over }
    var SILENT = 0.001;  // -60 dB: nothing, as the desktop's sound has it
    // The sound is Ogg Vorbis. A browser that cannot play it stays silent, and is not
    // made to fetch what it cannot use: no tune is asked for, and the effects are left
    // once the first of them has not unpacked.
    var probe = document.createElement('audio');
    var tunes_play = !!probe.canPlayType && probe.canPlayType('audio/ogg; codecs="vorbis"') !== '';
    var effects_unpack = true;

    function running() { return !!ctx && ctx.state === 'running'; }
    function wake() {
      if (ctx && ctx.state === 'suspended' && !document.hidden) {
        var woken = ctx.resume();
        if (woken && woken.catch) woken.catch(function () {});
      }
    }

    // A level moved to `to` over `secs`, evenly in decibels - silence counted as -60 dB,
    // as the desktop's sound fades.
    function fade(param, to, secs) {
      var now = ctx.currentTime, from = param.value;
      param.cancelScheduledValues(now);
      if (!(secs > 0.02)) secs = 0.02;
      param.setValueAtTime(Math.max(from, SILENT), now);
      param.exponentialRampToValueAtTime(Math.max(to, SILENT), now + secs);
      if (to < SILENT) param.setValueAtTime(0, now + secs);
    }

    // An effect's file unpacked into sound (once), and its bed begun if it is one.
    function unpack(file) {
      if (!ctx || file.buffer || file.asked || !file.bytes) return;
      file.asked = true;
      var bytes = file.bytes;
      file.bytes = null;
      ctx.decodeAudioData(bytes, function (buffer) {
        file.buffer = buffer;
        if (file.bed) begin(file.bed);
      }, function () {
        if (effects_unpack) console.warn('ashenfort: this browser does not unpack Ogg Vorbis (' + file.name + '.ogg): no sound effects');
        effects_unpack = false;
      });
    }

    // The effects fetched, a few at a time, in the order they are numbered.
    function fetch_all() {
      var next = 0;
      function one() {
        var file = files[next++];
        if (!file || !effects_unpack) return;
        fetch('audio/sfx/' + file.name + '.ogg?v=' + stamp).then(function (answer) {
          if (!answer.ok) throw new Error(answer.status);
          return answer.arrayBuffer();
        }).then(function (bytes) {
          file.bytes = bytes;
          if (!file.bed || file.wanted) unpack(file);
        }).catch(function (why) { console.warn('ashenfort: no ' + file.name + '.ogg (' + why + ')'); }).then(one);
      }
      for (var k = 0; k < 4; k++) one();
    }

    // A bed begun: looped, from its own point, at the level last asked for.
    function begin(bed) {
      if (bed.node || !bed.file.buffer) return;
      bed.node = ctx.createBufferSource();
      bed.node.buffer = bed.file.buffer;
      bed.node.loop = true;
      bed.node.connect(bed.gain);
      bed.gain.gain.value = 0;
      bed.node.start(0, bed.from * bed.file.buffer.duration);
      fade(bed.gain.gain, bed.level, 1);
    }

    function let_go(t) {
      t.over = true;
      t.el.pause();
      t.el.removeAttribute('src');
      t.el.load();
      t.gain.disconnect();
    }

    env.af_sound_start = function (at, len) {
      var lines = new TextDecoder().decode(new Uint8Array(wasm_memory.buffer, at, len).slice()).split('\n');
      stamp = encodeURIComponent(lines.shift() || '');
      lines.forEach(function (line) {
        var cut = line.indexOf('/'), name = line.slice(cut + 1);
        if (line.slice(0, cut) === 'sfx') files.push({ name: name, bytes: null, buffer: null, bed: null, wanted: false, asked: false });
        else if (line.slice(0, cut) === 'music') tunes.push(name);
      });
      if (!Context) return;
      try { ctx = new Context(); } catch (e) { ctx = null; return; }
      out = { all: ctx.createGain(), effects: ctx.createGain(), ambience: ctx.createGain(), music: ctx.createGain() };
      out.all.connect(ctx.destination);
      out.effects.connect(out.all);
      out.ambience.connect(out.all);
      out.music.connect(out.all);
      ['pointerdown', 'keydown', 'touchend'].forEach(function (what) { window.addEventListener(what, wake, true); });
      document.addEventListener('visibilitychange', function () {
        if (document.hidden) {
          ctx.suspend();
          if (tune && !tune.over) tune.el.pause();
        } else {
          wake();
          if (tune && !tune.over) { var played = tune.el.play(); if (played && played.catch) played.catch(function () {}); }
        }
      });
      wake();
      fetch_all();
    };
    env.af_sound_ready = function () { return running() ? 1 : 0; };
    env.af_sound_volumes = function (effects, ambience, music) {
      if (!ctx) return;
      fade(out.effects.gain, effects, 0);
      fade(out.ambience.gain, ambience, 0);
      fade(out.music.gain, music, 0);
    };
    env.af_sound_secs = function (k) { return files[k] && files[k].buffer ? files[k].buffer.duration : -1; };
    env.af_sound_play = function (ambience, k, level, pan, rate) {
      var file = files[k];
      if (!running() || !file || !file.buffer) return 0;
      var node = ctx.createBufferSource(), gain = ctx.createGain(), last = gain;
      node.buffer = file.buffer;
      node.playbackRate.value = rate;
      gain.gain.value = level;
      node.connect(gain);
      if (ctx.createStereoPanner) {
        last = ctx.createStereoPanner();
        last.pan.value = Math.max(-1, Math.min(1, pan));
        gain.connect(last);
      }
      last.connect(ambience ? out.ambience : out.effects);
      node.start();
      return 1;
    };
    env.af_sound_bed = function (number, k, from) {
      if (!ctx || !files[k]) return;
      var bed = { file: files[k], from: from, level: 0, gain: ctx.createGain(), node: null };
      bed.gain.gain.value = 0;
      bed.gain.connect(out.ambience);
      files[k].bed = bed;
      beds[number] = bed;
    };
    env.af_sound_bed_level = function (number, level, secs) {
      var bed = beds[number];
      if (!bed) return;
      bed.level = level;
      if (bed.node) fade(bed.gain.gain, level, secs);
      else if (level > 0) { bed.file.wanted = true; unpack(bed.file); }
    };
    env.af_sound_tune = function (k, fade_in) {
      if (!running() || !tunes[k] || !tunes_play) return 0;
      var t = { el: new Audio(), gain: ctx.createGain(), over: false };
      t.gain.gain.value = 0;
      ctx.createMediaElementSource(t.el).connect(t.gain);
      t.gain.connect(out.music);
      // (The fade in from when the tune sounds, not from when it was asked for.)
      t.el.addEventListener('playing', function () { if (t === tune && t.gain.gain.value === 0) fade(t.gain.gain, 1, fade_in); });
      t.el.addEventListener('ended', function () { let_go(t); });
      t.el.addEventListener('error', function () { let_go(t); });
      t.el.preload = 'auto';
      t.el.src = 'audio/music/' + tunes[k] + '.ogg?v=' + stamp;
      var played = t.el.play();
      if (played && played.catch) played.catch(function () { if (!document.hidden) let_go(t); });
      tune = t;
      return 1;
    };
    env.af_sound_tune_stop = function (secs) {
      var t = tune;
      tune = null;
      if (!t || t.over) return;
      fade(t.gain.gain, 0, secs);
      setTimeout(function () { if (!t.over) let_go(t); }, secs * 1000 + 100);
    };
    env.af_sound_tune_over = function () { return !tune || tune.over ? 1 : 0; };
    env.af_sound_audition = function (k) {
      var file = files[k];
      if (file && !file.buffer) { file.wanted = true; unpack(file); }
      if (!running() || !file || !file.buffer) return 0;
      var a = { node: ctx.createBufferSource(), over: false };
      a.node.buffer = file.buffer;
      a.node.onended = function () { a.over = true; };
      a.node.connect(out.effects);
      a.node.start();
      heard = a;
      return 1;
    };
    env.af_sound_audition_stop = function () {
      var a = heard;
      heard = null;
      if (!a || a.over) return 0;
      try { a.node.stop(); } catch (e) { /* not begun */ }
      return 1;
    };
  }

  // What goes wrong is said on the page, not only in the console: a game that stops
  // (a Rust panic ends as "unreachable") would otherwise leave a still picture. A
  // promise nobody caught is said too, but need not have stopped anything. The first
  // message stays till it is closed (its button, or Esc on it); then the next may show.
  var said = document.getElementById('said');
  function say(what, stopped) {
    if (!said || said.textContent) return;
    said.textContent = stopped ? 'The game has stopped: ' + what + '\nReload the page to start again.'
                               : 'Something went wrong: ' + what + '\nIf the game stands still, reload the page.';
    var close = document.createElement('button');
    close.type = 'button';
    close.textContent = 'Close';
    close.setAttribute('aria-label', 'Close this message');
    close.style.cssText = 'float: right; margin: 0 0 8px 16px; padding: 4px 12px; font: inherit; color: inherit; background: transparent; border: 1px solid currentColor; cursor: pointer;';
    close.addEventListener('click', function () { said.textContent = ''; canvas.focus(); });
    close.addEventListener('keydown', function (e) { if (e.key === 'Escape') close.click(); });
    said.insertBefore(close, said.firstChild);
  }
  window.addEventListener('error', function (e) { say(e.message || String(e.error), true); });
  window.addEventListener('unhandledrejection', function (e) { say(String(e.reason), false); });

  if (typeof WebAssembly !== 'object' || !canvas.getContext('webgl')) {
    say('this browser has no WebAssembly or no WebGL.', true);
    return;
  }
  open_saves(function () { load('ashenfort.wasm'); });
})();
