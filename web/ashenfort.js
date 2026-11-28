// Ashenfort in a browser: starts the game (ashenfort.wasm) on the page's canvas with
// miniquad's loader (gl.js, which must be loaded first), and hands the game
// the page's address as its command line: play/?seed=7&map=fjord is --seed 7 --map fjord
// (src/browser.rs in the game's repository).
(function () {
  'use strict';

  // The arguments, one to a line.
  var lines = [];
  new URLSearchParams(location.search).forEach(function (value, key) {
    lines.push('--' + key);
    if (value !== '') lines.push(value);
  });
  var bytes = new TextEncoder().encode(lines.join('\n'));

  miniquad_add_plugin({
    name: 'ashenfort',
    version: 1,
    register_plugin: function (imports) {
      imports.env.af_args_len = function () { return bytes.length; };
      imports.env.af_args_read = function (at) { new Uint8Array(wasm_memory.buffer, at, bytes.length).set(bytes); };
    }
  });

  // What goes wrong is said on the page, not only in the console: a game that stops
  // (a Rust panic ends as "unreachable") would otherwise leave a still picture.
  var said = document.getElementById('said');
  function say(what) {
    if (said && !said.textContent) said.textContent = 'The game has stopped: ' + what + '\nReload the page to start again.';
  }
  window.addEventListener('error', function (e) { say(e.message || String(e.error)); });
  window.addEventListener('unhandledrejection', function (e) { say(String(e.reason)); });

  if (typeof WebAssembly !== 'object' || !document.getElementById('glcanvas').getContext('webgl')) {
    say('this browser has no WebAssembly or no WebGL.');
    return;
  }
  load('ashenfort.wasm');
})();
