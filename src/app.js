/**
 * Virtual Copy Paste — App Controller
 * Loads settings from tauri-plugin-store. Opens settings window.
 * Paste switches to next window (like ALT+TAB) then types.
 */
(async function () {
  var textInput = document.querySelector('#textInput');
  var pasteBtn = document.querySelector('#pasteBtn');
  var statusEl = document.querySelector('#status');
  var maskToggle = document.querySelector('#maskToggle');
  var inputRow = textInput.parentElement;
  var clearBtn = document.querySelector('#clearInput');
  var modeToggle = document.querySelector('#modeToggle');
  var lineModeToggle = document.querySelector('#lineModeToggle');
  var settingsBtn = document.querySelector('#settingsBtn');
  var cartoonWrapper = document.querySelector('#cartoonWrapper');
  var isPasting = false;
  var isMasked = false;
  var inputMode = 'single';
  var hasPastedToTarget = false;

  // ── Clear button visibility ──
  function updateClearButton() {
    clearBtn.style.display = textInput.value.length > 0 ? '' : 'none';
  }

  function handleClear() {
    textInput.value = '';
    updateClearButton();
    textInput.focus();
    hasPastedToTarget = false;
    markClipboardConsumed();
    if (window.yetiCountdown) window.yetiCountdown.stopCountdown();
    if (window.yetiAnimation) window.yetiAnimation.resetFace();
  }

  // ── Settings (loaded from store, with defaults) ──
  var typingDelay = 20;
  var focusLost = false;
  var keyPressDelay = 30;
  var keyboardMode = 'unicode';
  var targetLayout = 'auto';
  var clearAutoIndent = true;
  var autoClearEnabled = false;
  var autoClearTimeout = 30;
  var doubleClickEnabled = false;
  var autoPasteEnabled = false;
  var autoPasteMode = 'always';

  // ── Window sizing per input mode ──
  var WINDOW_WIDTH = 300;
  var SINGLE_LINE_HEIGHT = 286;
  var MULTI_LINE_HEIGHT = 316;
  var NOTICE_HEIGHT = 28;
  var updateNoticeVisible = false;
  // A long status (e.g. "Paused at …") wraps to a second line; the window grows by that
  // much so the buttons below are not pushed out of view.
  var statusExtraHeight = 0;

  function resizeWindowForMode(mode) {
    try {
      var win = window.__TAURI__.window.getCurrentWindow();
      var h = mode === 'multi' ? MULTI_LINE_HEIGHT : SINGLE_LINE_HEIGHT;
      if (updateNoticeVisible) h += NOTICE_HEIGHT;
      h += statusExtraHeight;
      win.setSize(new window.__TAURI__.window.LogicalSize(WINDOW_WIDTH, h));
    } catch (e) { console.warn('Could not resize window:', e); }
  }

  // ── Input mode switching ──
  function applyInputMode(mode) {
    var oldValue = textInput.value;
    inputMode = mode;

    if (mode === 'multi') {
      stopAutoClear();
      // Switch to textarea if currently an input
      if (textInput.tagName === 'INPUT') {
        var ta = document.createElement('textarea');
        ta.id = 'textInput';
        ta.autocomplete = 'off';
        ta.rows = 3;
        ta.placeholder = 'Paste multi-line text here (Ctrl+Enter to send)';
        ta.value = oldValue;
        inputRow.replaceChild(ta, textInput);
        textInput = ta;
        attachInputListeners();
        if (window.yetiAnimation) window.yetiAnimation.rebind();
      }
      // Hide mask toggle — masking doesn't apply to multi-line
      maskToggle.style.display = 'none';
      // Move clear button to mask toggle's position
      clearBtn.style.right = '3px';
      clearBtn.style.top = '6px';
      clearBtn.style.transform = 'none';
      // Line-mode switch moves to the bottom right corner of the textarea
      lineModeToggle.style.top = 'auto';
      lineModeToggle.style.bottom = '6px';
      lineModeToggle.style.transform = 'none';
      // Reset mask state
      if (isMasked) {
        isMasked = false;
        if (window.yetiAnimation) window.yetiAnimation.uncoverEyes();
      }
    } else {
      // Switch to input if currently a textarea
      if (textInput.tagName === 'TEXTAREA') {
        var inp = document.createElement('input');
        inp.type = 'text';
        inp.id = 'textInput';
        inp.autocomplete = 'off';
        inp.placeholder = 'Enter text to copy paste into target';
        inp.value = oldValue.replace(/[\r\n]+/g, ' ');
        inputRow.replaceChild(inp, textInput);
        textInput = inp;
        attachInputListeners();
        if (window.yetiAnimation) window.yetiAnimation.rebind();
      }
      // Show mask toggle
      maskToggle.style.display = '';
      // Reset clear button position
      clearBtn.style.right = '43px';
      clearBtn.style.top = '50%';
      clearBtn.style.transform = 'translateY(-50%)';
      lineModeToggle.style.top = '';
      lineModeToggle.style.bottom = '';
      lineModeToggle.style.transform = '';
    }

    updateLineModeToggle();
    resizeWindowForMode(mode);
  }

  // ── Auto-clear countdown management ──
  function shouldRunTimer() {
    return autoClearEnabled && inputMode === 'single' && hasPastedToTarget && textInput.value.length > 0;
  }

  function startOrResetAutoClear() {
    if (!window.yetiCountdown) return;
    if (!shouldRunTimer()) {
      window.yetiCountdown.stopCountdown();
      return;
    }
    if (window.yetiCountdown.isRunning()) {
      window.yetiCountdown.resetCountdown(autoClearTimeout);
    } else {
      window.yetiCountdown.startCountdown(autoClearTimeout);
    }
  }

  function stopAutoClear() {
    if (window.yetiCountdown) window.yetiCountdown.stopCountdown();
  }

  function onAutoClearExpired() {
    if (window.yetiAnimation && window.yetiAnimation.blowText) {
      window.yetiAnimation.blowText(function () {
        textInput.value = '';
        updateClearButton();
        hasPastedToTarget = false;
        markClipboardConsumed();
      });
    } else {
      textInput.value = '';
      updateClearButton();
      hasPastedToTarget = false;
      markClipboardConsumed();
      if (window.yetiAnimation) window.yetiAnimation.resetFace();
    }
  }

  function handleInputForAutoClear() {
    updateClearButton();
    stopAutoClear();
  }

  // The pasted text decides the input mode: line breaks need the <textarea> (an <input>
  // would flatten them), text without any in the result goes back to the single-line field.
  function handlePasteIntoInput(e) {
    var clip = e.clipboardData && e.clipboardData.getData('text/plain');
    if (!clip) return;
    var v = textInput.value;
    var start = textInput.selectionStart != null ? textInput.selectionStart : v.length;
    var end = textInput.selectionEnd != null ? textInput.selectionEnd : v.length;
    var result = v.slice(0, start) + clip + v.slice(end);
    var wanted = /[\r\n]/.test(result) ? 'multi' : 'single';
    if (wanted === inputMode) return;
    e.preventDefault();
    applyInputMode(wanted);
    announceInputMode(wanted);
    textInput.value = result;
    var caret = start + clip.length;
    textInput.focus();
    textInput.setSelectionRange(caret, caret);
    handleInputForAutoClear();
  }

  function attachInputListeners() {
    textInput.addEventListener('keydown', handleKeyDown);
    textInput.addEventListener('input', handleInputForAutoClear);
    textInput.addEventListener('paste', handlePasteIntoInput);
    updateClearButton();
  }

  function handleKeyDown(e) {
    if (isPasting) return;
    if (inputMode === 'multi') {
      // Ctrl+Enter = paste, Enter = newline
      if (e.key === 'Enter' && (e.ctrlKey || e.metaKey)) {
        e.preventDefault();
        handlePaste();
      }
    } else {
      // Enter = paste
      if (e.key === 'Enter') {
        e.preventDefault();
        handlePaste();
      }
    }
  }

  async function loadSettings() {
    try {
      var store = await window.__TAURI__.store.load('settings.json', { autoSave: false });
      var td = await store.get('typingDelay');
      if (td != null) typingDelay = td;
      var kpd = await store.get('keyPressDelay');
      if (kpd != null) keyPressDelay = kpd;
      var km = await store.get('keyboardMode');
      if (km != null) keyboardMode = km;
      var tl = await store.get('targetLayout');
      if (tl != null) targetLayout = tl;
      var cai = await store.get('clearAutoIndent');
      if (cai != null) clearAutoIndent = cai;

      var ace = await store.get('autoClearEnabled');
      if (ace != null) autoClearEnabled = ace;
      var act = await store.get('autoClearTimeout');
      if (act != null) autoClearTimeout = act;
      var dce = await store.get('doubleClickEnabled');
      if (dce != null) doubleClickEnabled = dce;

      var ape = await store.get('autoPasteEnabled');
      if (ape != null) autoPasteEnabled = ape;
      var apm = await store.get('autoPasteMode');
      if (apm != null) autoPasteMode = apm;

      var im = await store.get('inputMode');
      if (im != null) applyInputMode(im);

      // Apply always-on-top
      var aot = await store.get('alwaysOnTop');
      if (aot) {
        var win = window.__TAURI__.window.getCurrentWindow();
        await win.setAlwaysOnTop(true);
      }
    } catch (e) {
      console.warn('Failed to load settings:', e);
    }
  }

  // ── Listen for settings changes ──
  window.__TAURI__.event.listen('settings-changed', function (event) {
    var s = event.payload;
    if (s.typingDelay != null) typingDelay = s.typingDelay;
    if (s.keyPressDelay != null) keyPressDelay = s.keyPressDelay;
    if (s.keyboardMode != null) { keyboardMode = s.keyboardMode; updateModeToggle(); }
    if (s.targetLayout != null) targetLayout = s.targetLayout;
    if (s.clearAutoIndent != null) clearAutoIndent = s.clearAutoIndent;
    if (s.inputMode != null) applyInputMode(s.inputMode);
    if (s.autoClearEnabled != null) autoClearEnabled = s.autoClearEnabled;
    if (s.autoClearTimeout != null) autoClearTimeout = s.autoClearTimeout;
    if (s.doubleClickEnabled != null) doubleClickEnabled = s.doubleClickEnabled;
    if (s.autoPasteEnabled != null) autoPasteEnabled = s.autoPasteEnabled;
    if (s.autoPasteMode != null) autoPasteMode = s.autoPasteMode;
  });

  // ── Listen for paste status updates from backend ──
  window.__TAURI__.event.listen('paste-status', function (event) {
    var status = event.payload;
    if (status === 'waiting-for-click') {
      setStatus('Click in target window...', 'waiting');
      pasteBtn.textContent = 'Click target...';
    } else if (status === 'waiting-for-double-click') {
      setStatus('Double-click in target window...', 'waiting');
      pasteBtn.textContent = 'Double-click target...';
    } else if (status === 'typing') {
      setStatus('Esc to cancel', 'typing');
      pasteBtn.textContent = 'Typing...';
      if (window.yetiAnimation) {
        // Long texts make the Yeti work hard; first 'typing' starts it, later ones resume after a pause.
        if (strainActive) window.yetiAnimation.resumeStrain();
        else if (strainText.length >= STRAIN_MIN_CHARS) {
          strainActive = true;
          window.yetiAnimation.startStrain();
        }
      }
    } else if (typeof status === 'string' && status.indexOf('paused:') === 0) {
      // Paused (click or focus loss): backend waits for Enter with the target in front.
      focusLost = true;
      var parts = status.split(':'); // paused:<click|focus>:<typed>/<total>
      // Enter only resumes when pressed in the target: in VCP it would land in the text box.
      var how = parts[1] === 'click' ? 'Enter in target' : 'Alt+Tab back to target, Enter';
      setStatus('Paused at ' + parts[2] + ' — ' + how + ' resumes, Esc cancels', 'waiting');
      pasteBtn.textContent = 'Paused...';
      if (strainActive && window.yetiAnimation) window.yetiAnimation.pauseStrain();
    }
  });

  // ── Yeti strain during long pastes ──
  var STRAIN_MIN_CHARS = 500, strainText = '', strainActive = false;
  function stopStrain() {
    if (strainActive && window.yetiAnimation) window.yetiAnimation.stopStrain();
    strainActive = false;
  }

  // ── Paste ──
  async function handlePaste() {
    var text = textInput.value;
    if (!text || isPasting) return;

    isPasting = true;
    focusLost = false;
    strainText = text;
    strainActive = false;
    stopAutoClear();
    pasteBtn.disabled = true;
    pasteBtn.classList.add('pasting');
    pasteBtn.textContent = 'Switching...';

    var cheered = false;
    try {
      var result = await window.__TAURI__.core.invoke('type_text', {
        text: text,
        delayMs: typingDelay,
        keyboardMode: keyboardMode,
        keyPressDelay: keyPressDelay,
        targetLayout: targetLayout,
        doubleClick: doubleClickEnabled,
        clearAutoIndent: clearAutoIndent
      });
      stopStrain();
      setStatus(result, 'success');
      cheered = true;
    } catch (err) {
      // A cancel is always red, even after a pause (focusLost would make it 'waiting').
      stopStrain();
      var cancelled = typeof err === 'string' && err.indexOf('Cancelled') === 0;
      if (err === 'Target is VCP itself') {
        // Clicked into VCP as target: nothing was typed. Say so and let the Yeti shake its head.
        err = 'VCP cannot be the target — click into another window';
        if (window.yetiAnimation) window.yetiAnimation.shakeHead();
      }
      setStatus(err, focusLost && !cancelled ? 'waiting' : 'error');
      if (cancelled && window.yetiAnimation) window.yetiAnimation.startled();
    }

    pasteBtn.textContent = 'Paste to Target';
    pasteBtn.disabled = false;
    pasteBtn.classList.remove('pasting');
    isPasting = false;
    hasPastedToTarget = true;
    // After success the clear timer starts only once the Yeti has finished cheering.
    if (cheered && window.yetiAnimation) window.yetiAnimation.cheer(function () { if (!isPasting) startOrResetAutoClear(); });
    else startOrResetAutoClear();

    // A focus-lost hint stays longer: the user has to notice the target is half-typed.
    var keepMs = focusLost ? 15000 : 4000;
    focusLost = false;
    setTimeout(function () { if (!isPasting) setStatus('', ''); }, keepMs);
  }

  // ── Mask toggle (single-line only) ──
  function handleMaskToggle() {
    if (inputMode === 'multi') return;
    isMasked = !isMasked;
    var icon = maskToggle.querySelector('.mask-icon');
    if (isMasked) {
      textInput.type = 'password';
      if (icon) icon.src = 'eye-off.svg';
      if (window.yetiAnimation) window.yetiAnimation.coverEyes();
    } else {
      textInput.type = 'text';
      if (icon) icon.src = 'eye.svg';
      if (window.yetiAnimation) window.yetiAnimation.uncoverEyes();
    }
  }

  function setStatus(text, type) {
    statusEl.textContent = text;
    statusEl.className = 'status ' + (type || '');
    // Height beyond one line (CSS caps it at two). Resize only when it actually changes.
    var lineHeight = parseFloat(getComputedStyle(statusEl).lineHeight) || 13;
    var extra = Math.max(0, Math.round(statusEl.offsetHeight - lineHeight));
    if (extra !== statusExtraHeight) {
      statusExtraHeight = extra;
      resizeWindowForMode(inputMode);
    }
  }

  // ── Mode toggle ──
  function updateModeToggle() {
    if (keyboardMode === 'vkey') {
      modeToggle.classList.add('compat');
      modeToggle.title = 'Keyboard mode: Compatible (VDI/Remote) — click to switch to Standard';
    } else {
      modeToggle.classList.remove('compat');
      modeToggle.title = 'Keyboard mode: Standard (Unicode) — click to switch to Compatible';
    }
  }

  async function handleModeToggleClick() {
    keyboardMode = keyboardMode === 'unicode' ? 'vkey' : 'unicode';
    updateModeToggle();

    var label = keyboardMode === 'vkey' ? 'Compatible' : 'Standard';
    setStatus('Mode: ' + label, 'success');
    setTimeout(function () { if (!isPasting) setStatus('', ''); }, 2000);

    try {
      var store = await window.__TAURI__.store.load('settings.json', { autoSave: false });
      await store.set('keyboardMode', keyboardMode);
      await store.save();
      await window.__TAURI__.event.emit('mode-changed', { keyboardMode: keyboardMode });
    } catch (e) { console.warn('Failed to persist keyboard mode:', e); }
  }

  // ── Line mode toggle (single/multi) ──
  function updateLineModeToggle() {
    if (inputMode === 'multi') {
      lineModeToggle.classList.add('multi');
      lineModeToggle.title = 'Multi-line — click to switch to Single-line';
    } else {
      lineModeToggle.classList.remove('multi');
      lineModeToggle.title = 'Single-line — click to switch to Multi-line';
    }
  }

  // Confirms an automatic line-mode switch, same style as the keyboard mode toggle.
  function announceInputMode(mode) {
    if (isPasting) return;
    setStatus('Input: ' + (mode === 'multi' ? 'Multi-line' : 'Single-line'), 'success');
    setTimeout(function () { if (!isPasting) setStatus('', ''); }, 2000);
  }

  async function handleLineModeToggleClick() {
    applyInputMode(inputMode === 'single' ? 'multi' : 'single');
    announceInputMode(inputMode);
    textInput.focus();
    try {
      var store = await window.__TAURI__.store.load('settings.json', { autoSave: false });
      await store.set('inputMode', inputMode);
      await store.save();
      await window.__TAURI__.event.emit('input-mode-changed', { inputMode: inputMode });
    } catch (e) { console.warn('Failed to persist input mode:', e); }
  }

  // ── Hidden feature: a click into the Yeti circle stops a running auto-clear countdown.
  // The text stays; the next Paste to Target starts the countdown again.
  cartoonWrapper.addEventListener('click', function () {
    if (window.yetiCountdown && window.yetiCountdown.isRunning()) stopAutoClear();
  });

  // ── Event listeners ──
  pasteBtn.addEventListener('click', handlePaste);
  maskToggle.addEventListener('click', handleMaskToggle);
  clearBtn.addEventListener('click', handleClear);
  modeToggle.addEventListener('click', handleModeToggleClick);
  lineModeToggle.addEventListener('click', handleLineModeToggleClick);
  settingsBtn.addEventListener('click', openSettingsWindow);
  textInput.addEventListener('keydown', handleKeyDown);
  textInput.addEventListener('input', handleInputForAutoClear);
  textInput.addEventListener('paste', handlePasteIntoInput);

  // ── Global ESC handler (works even when input is not focused) ──
  document.addEventListener('keydown', function (e) {
    if (e.key === ',' && e.ctrlKey && !e.altKey && !e.metaKey) {
      e.preventDefault();
      openSettingsWindow();
      return;
    }
    if (e.key === 'Escape') {
      e.preventDefault();
      // While a paste runs (typing or paused), Esc cancels it instead of hiding VCP.
      if (isPasting) {
        // With VCP in front the hook does not see Esc, so cancel explicitly.
        window.__TAURI__.core.invoke('cancel_paste').catch(function (err) {
          console.warn('Could not cancel paste:', err);
        });
        return;
      }
      try {
        var win = window.__TAURI__.window.getCurrentWindow();
        win.hide();
      } catch (err) { console.warn('Could not hide window:', err); }
    }
  });

  // ── Update notice in main window ──
  var updateNotice = document.getElementById('updateNotice');
  var updateNoticeText = document.getElementById('updateNoticeText');
  var updateNoticeBtn = document.getElementById('updateNoticeBtn');

  var pendingUpdateVersion = null;
  var currentAppVersion = null;

  function isNewerVersion(remote, current) {
    if (!remote || !current) return false;
    var r = remote.replace(/^v/, '').split('.').map(Number);
    var c = current.replace(/^v/, '').split('.').map(Number);
    for (var i = 0; i < Math.max(r.length, c.length); i++) {
      var rp = r[i] || 0;
      var cp = c[i] || 0;
      if (rp > cp) return true;
      if (rp < cp) return false;
    }
    return false;
  }

  function showUpdateNotice(version) {
    if (!isNewerVersion(version, currentAppVersion)) return;
    pendingUpdateVersion = version;
    updateNoticeText.textContent = 'Update available: v' + version;
    updateNotice.style.display = '';
    updateNoticeVisible = true;
    resizeWindowForMode(inputMode);
  }

  window.__TAURI__.event.listen('update-available', function (event) {
    if (event.payload && event.payload.version) {
      showUpdateNotice(event.payload.version);
    }
  });

  window.__TAURI__.event.listen('update-dismissed', function () {
    updateNotice.style.display = 'none';
    updateNoticeVisible = false;
    pendingUpdateVersion = null;
    resizeWindowForMode(inputMode);
  });

  // Check for updates from JS side to avoid race with backend event
  (async function () {
    try {
      currentAppVersion = await window.__TAURI__.core.invoke('get_version');
    } catch (e) {
      currentAppVersion = null;
    }

    try {
      var store = await window.__TAURI__.store.load('settings.json', { autoSave: false });
      var autoCheck = await store.get('autoCheckUpdates');
      if (autoCheck === false) return;

      var updater = window.__TAURI__.updater;
      if (!updater || !updater.check) return;

      var checkOpts = {};
      try {
        var sysProxy = await window.__TAURI__.core.invoke('get_system_proxy');
        if (sysProxy) checkOpts.proxy = sysProxy;
      } catch (e) { /* no proxy */ }

      var update = await updater.check(checkOpts);
      if (update && update.version && isNewerVersion(update.version, currentAppVersion)) {
        showUpdateNotice(update.version);
      }
    } catch (e) {
      console.warn('Frontend update check failed:', e);
    }
  })();

  if (updateNoticeBtn) {
    updateNoticeBtn.addEventListener('click', function () {
      openSettingsWindow();
      if (pendingUpdateVersion) {
        setTimeout(function () {
          window.__TAURI__.event.emit('update-available', { version: pendingUpdateVersion });
        }, 1500);
      }
    });
  }

  function openSettingsWindow() {
    window.__TAURI__.core.invoke('open_settings').catch(function (e) {
      console.error('Could not open settings:', e);
    });
  }

  // ── Auto-paste clipboard on window focus ──
  var lastPastedClipboard = null;

  // A cleared field must stay empty: whatever is in the clipboard now counts as used,
  // also when it came in by Ctrl+V instead of auto-paste. Only new content fills it again.
  async function markClipboardConsumed() {
    try {
      var clip = await window.__TAURI__.core.invoke('plugin:clipboard-manager|read_text');
      if (clip) lastPastedClipboard = clip;
    } catch (e) { /* clipboard unreadable: keep the old marker */ }
  }

  async function onWindowFocusClipboard() {
    // Runs in both input modes: an auto-switch to multi-line must not end auto-paste.
    if (!autoPasteEnabled || isPasting) return;
    // After a paste only NEW clipboard content may replace the text (checked below via
    // lastPastedClipboard). Blocking outright left multi-line mode stuck: auto-clear,
    // which resets hasPastedToTarget, only runs in single-line mode.
    if (autoPasteMode === 'empty-only' && textInput.value.length > 0) return;

    try {
      var clip = await window.__TAURI__.core.invoke('plugin:clipboard-manager|read_text');
      if (!clip) return;
      if (clip === lastPastedClipboard) return;

      // Same rule as a manual paste: the clipboard content decides the input mode.
      var wanted = /[\r\n]/.test(clip) ? 'multi' : 'single';
      if (wanted !== inputMode) {
        applyInputMode(wanted);
        announceInputMode(wanted);
      }
      stopAutoClear();
      hasPastedToTarget = false;
      textInput.value = clip;
      lastPastedClipboard = clip;
      updateClearButton();
      if (window.yetiAnimation) window.yetiAnimation.resetFace();
    } catch (e) {
      // Clipboard access denied or empty
    }
  }

  // Use Tauri's native window focus event (browser focus event is unreliable in Tauri)
  window.__TAURI__.event.listen('tauri://focus', onWindowFocusClipboard);

  // ── Init ──
  await loadSettings();
  updateModeToggle();
  updateLineModeToggle();

  if (window.yetiCountdown) {
    window.yetiCountdown.onCountdownExpired = onAutoClearExpired;
  }
})();
