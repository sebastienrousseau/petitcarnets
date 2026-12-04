/* petitcarnets.com: the menu and colour-scheme toggle from the Cipher
   theme, copy buttons, and the hero recording, which plays only while it
   is on screen, never with reduced motion, and always has a pause
   button (WCAG 2.2.2). */
(function () {
  'use strict';
  var root = document.documentElement;

  /* Menu, as in Cipher. */
  var toggle = document.getElementById('navToggle');
  var menu = document.getElementById('navMenu');
  function setMenu(open) {
    if (!toggle || !menu) return;
    toggle.setAttribute('aria-expanded', String(open));
    menu.setAttribute('data-open', String(open));
  }
  if (toggle && menu) {
    setMenu(false);
    toggle.addEventListener('click', function () {
      setMenu(toggle.getAttribute('aria-expanded') !== 'true');
    });
    menu.addEventListener('click', function (event) {
      if (event.target.closest('a')) setMenu(false);
    });
    document.addEventListener('keydown', function (event) {
      if (event.key === 'Escape' && toggle.getAttribute('aria-expanded') === 'true') {
        setMenu(false);
        toggle.focus();
      }
    });
    var wide = window.matchMedia('(min-width: 64em)');
    if (typeof wide.addEventListener === 'function') {
      wide.addEventListener('change', function (mq) { if (mq.matches) setMenu(false); });
    }
  }

  /* Colour scheme, as in Cipher: system, light, dark. */
  var mode = document.getElementById('mode-toggle');
  var state = document.getElementById('mode-state');
  if (mode && state) {
    var order = ['system', 'light', 'dark'];
    var labels = {
      system: state.dataset.labelSystem || 'System',
      light: mode.dataset.labelLight || 'Light',
      dark: mode.dataset.labelDark || 'Dark'
    };
    var current = function () {
      var value = root.getAttribute('data-theme');
      return value === 'light' || value === 'dark' ? value : 'system';
    };
    var apply = function (value) {
      if (value === 'system') {
        root.removeAttribute('data-theme');
        try { localStorage.removeItem('theme'); } catch (error) { /* no storage */ }
      } else {
        root.setAttribute('data-theme', value);
        try { localStorage.setItem('theme', value); } catch (error) { /* no storage */ }
      }
      state.textContent = labels[value];
    };
    state.textContent = labels[current()];
    mode.addEventListener('click', function () {
      apply(order[(order.indexOf(current()) + 1) % order.length]);
    });
  }

  /* ssg's search button, docked into the top bar's slot, as in Cipher. */
  var slot = document.querySelector('[data-ssg-search]');
  var dock = function () {
    var found = document.getElementById('ssg-search-btn');
    if (slot && found) { slot.replaceWith(found); return true; }
    return false;
  };
  if (slot && !dock() && typeof MutationObserver === 'function') {
    var watch = new MutationObserver(function () { if (dock()) watch.disconnect(); });
    watch.observe(document.body, { childList: true, subtree: true });
  }

  /* Copy buttons: data-copy holds the text. */
  document.querySelectorAll('[data-copy]').forEach(function (button) {
    button.addEventListener('click', function () {
      var text = button.getAttribute('data-copy');
      var done = function () {
        var was = button.textContent;
        button.textContent = 'Copied';
        setTimeout(function () { button.textContent = was; }, 1600);
      };
      if (navigator.clipboard && navigator.clipboard.writeText) {
        navigator.clipboard.writeText(text).then(done, function () { /* left as is */ });
      }
    });
  });

  /* The hero recording. */
  var video = document.querySelector('[data-demo]');
  var button = document.querySelector('[data-demo-toggle]');
  if (video && button) {
    var still = window.matchMedia('(prefers-reduced-motion: reduce)');
    var paused = still.matches;
    var label = function () {
      button.textContent = video.paused ? 'Play' : 'Pause';
      button.setAttribute('aria-label', (video.paused ? 'Play' : 'Pause') + ' the recording');
    };
    video.addEventListener('playing', function () { video.classList.add('started'); });
    var play = function () {
      var p = video.play();
      if (p && typeof p.then === 'function') p.then(label, label); else label();
    };
    button.addEventListener('click', function () {
      paused = !video.paused;
      if (paused) { video.pause(); label(); } else { play(); }
    });
    var watch = function () {
      if ('IntersectionObserver' in window) {
        new IntersectionObserver(function (entries) {
          entries.forEach(function (entry) {
            if (entry.isIntersecting && !paused) play();
            else if (!entry.isIntersecting) { video.pause(); label(); }
          });
        }, { threshold: 0.35 }).observe(video);
      } else if (!paused) {
        play();
      }
    };
    /* Playback starts once the page has painted: the poster is already on
       screen, and a browser that cannot decode the first source holds
       its first frame while it tries the next (PageSpeed's mobile run
       painted 1.9 s after its load event). */
    var painted = false;
    var start = function () { if (!painted) { painted = true; watch(); } };
    var types = (window.PerformanceObserver && PerformanceObserver.supportedEntryTypes) || [];
    if (types.indexOf('paint') >= 0) {
      new PerformanceObserver(function (list, observer) {
        if (list.getEntriesByName('first-contentful-paint').length) { observer.disconnect(); start(); }
      }).observe({ type: 'paint', buffered: true });
      window.addEventListener('load', function () { setTimeout(start, 3000); });
    } else {
      start();
    }
    label();
  }
})();
