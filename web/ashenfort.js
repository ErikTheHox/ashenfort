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
    }
  });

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
  load('ashenfort.wasm');
})();
