# Graph Report - VirtualCopyPaste  (2026-12-27)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 570 nodes · 846 edges · 33 communities (26 shown, 7 thin omitted)
- Extraction: 91% EXTRACTED · 9% INFERRED · 0% AMBIGUOUS · INFERRED: 75 edges (avg confidence: 0.84)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `cecd9a26`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- Win32 Hook & Input Core
- Features & Settings Konzepte
- Yeti-Animation
- Multi-Slot & Hotkeys (M004)
- Release-Workflow Secrets
- Projektentscheidungen & Setup
- app.js UI-Logik
- tauri.conf.json
- package.json & Abhängigkeiten
- Tastatursimulation Regeln
- Update-Manifest-Skript
- macOS-Port Stubs
- Win32 Typen & Alt-Tab
- Keyboard Layout Tabellen
- M004 Hotkey-Zuverlässigkeit
- Dependabot-Konfiguration
- M005 Auto-Clear-Timer
- Tauri-Commands & Fenster
- Core Paste & macOS CGEvent
- M003 Smart Focus Paste
- Atomic-Flags Pause/Abbruch
- M006 Auto-Paste bei Fokus
- macOS CGEvent-Details
- Mask-Toggle & Yeti-Augen
- Scaffold & GSAP-Risiko
- macOS CI-Build
- macOS-Port Branch-Entscheidung
- Release-Profil
- macOS ungetestet
- Mutex & Keylog
- GSD Queue
- Paketname

## God Nodes (most connected - your core abstractions)
1. `type_text_blocking()` - 15 edges
2. `Configurable paste-to-target shortcut (M008 S02, default Enter)` - 12 edges
3. `send_unicode_char()` - 10 edges
4. `send_vkey_char()` - 10 edges
5. `send_vkey_char_dede()` - 10 edges
6. `with` - 10 edges
7. `applyInputMode()` - 9 edges
8. `bundle` - 9 edges
9. `Window-global Enter triggers paste (M008 S01)` - 9 edges
10. `Auto-paste clipboard into input on window focus` - 9 edges

## Surprising Connections (you probably didn't know these)
- `onWindowFocusClipboard()` --implements--> `Auto-paste clipboard into input on window focus`  [INFERRED]
  src/app.js → .gsd/phases/06-m006-clipboard-auto-paste-on-window-focu/06-CONTEXT.md
- `.gsd workflow state is tracked on purpose` --references--> `M007 milestone validation (macOS port)`  [INFERRED]
  CLAUDE.md → .gsd/phases/07-macos-port/07-VALIDATION.md
- `Project CLAUDE.md (Virtual Copy Paste)` --references--> `macOS port (M007)`  [INFERRED]
  CLAUDE.md → .gsd/phases/07-macos-port/07-VALIDATION.md
- `M007 milestone validation (macOS port)` --conceptually_related_to--> `Windows-only platform decision`  [AMBIGUOUS]
  .gsd/phases/07-macos-port/07-VALIDATION.md → CLAUDE.md
- `tests/README.md (manual regression procedure)` --references--> `Nested Horizon to vCenter to VM target session`  [EXTRACTED]
  tests/README.md → CLAUDE.md

## Import Cycles
- None detected.

## Hyperedges (group relationships)
- **Accessibility permission flow** — gsd_phases_07_macos_port_07_03_summary_tap_failure, gsd_phases_07_macos_port_07_04_summary_ax_permission_check, gsd_phases_07_macos_port_07_04_summary_banner, gsd_phases_07_macos_port_07_04_summary_open_settings [EXTRACTED 1.00]
- **M001 milestone slices and validation** — gsd_phases_01_m001_01_roadmap_m001, gsd_phases_01_m001_01_summary_s01_tauri_yeti, gsd_phases_01_m001_01_04_summary_s04, gsd_phases_01_m001_01_validation_m001 [EXTRACTED 1.00]
- **macOS type_text flow (Cmd+Tab, click wait, typing)** — gsd_phases_07_macos_port_07_02_summary_cmd_tab, gsd_phases_07_macos_port_07_03_summary_wait_for_user_click, gsd_phases_07_macos_port_07_02_summary_unicode_input, gsd_phases_07_macos_port_07_02_summary_enus_keycode, gsd_phases_07_macos_port_07_02_summary_send_enter_macos [EXTRACTED 1.00]
- **settings-changed event feeding auto-clear and auto-paste** — settings_changed_event, auto_clear_timer, auto_paste_on_focus [EXTRACTED 1.00]
- **Character typing path via SendInput** — gsd_project_sendinput_keyboard, gsd_project_character_paste, gsd_phases_01_m001_01_02_plan_type_text_command, gsd_phases_01_m001_01_02_summary_unicode_sendinput, gsd_phases_01_m001_01_02_summary_frontend_countdown [INFERRED 0.75]
- **Yeti animation stack** — gsd_project_yeti_mascot, gsd_decisions_d002_vyetti_animation, gsd_phases_01_m001_01_01_summary_gsap_free_tier, gsd_phases_01_m001_01_01_summary_yetianimation_api, gsd_phases_01_m001_01_03_plan_mask_toggle [INFERRED 0.75]
- **Global hotkey to slot paste pipeline** — gsd_phases_01_m001_01_04_summary_rust_side_registration, gsd_phases_01_m001_01_04_summary_event_driven, gsd_phases_01_m001_01_04_summary_tauri_global_shortcut_plugin, gsd_phases_01_m001_01_04_plan_t02_global_hotkeys, gsd_phases_01_m001_01_validation_type_text_command [INFERRED 0.85]
- **macOS port M007 capabilities** — _gsd_phases_07_macos_port_07_02_plan_cgevent_keyboard, _gsd_phases_07_macos_port_07_03_plan_cgeventtap_click, _gsd_phases_07_macos_port_07_04_plan_accessibility_permission, _gsd_phases_07_macos_port_07_05_plan_release_workflow [INFERRED 0.85]
- **macOS port: shipped, then removed from master** — gsd_roadmap_m007_macos_port, gsd_knowledge_mem004_macos_gotcha, gsd_knowledge_mem005_macos_removed [INFERRED 0.85]
- **Paste trigger flow (M008)** — window_global_enter_paste, configurable_paste_shortcut, multiline_enter_contract, double_paste_removed, alt_tab_modifier_release [INFERRED 0.85]
- **Release pipeline safety rules** — release_three_stage_approval, no_signing_key_in_build, updater_no_zip_artifacts, version_bump_three_files [INFERRED 0.85]
- **Target layout tables and dead-key handling** — enus_target_layout, de_de_target_layout, target_layout_tables_describe_target, dede_dead_keys_hardcoded [INFERRED 0.85]
- **Yeti animation stack across M001 and M002** — gsd_phases_01_m001_01_summary_s01_tauri_yeti, gsd_phases_01_m001_01_summary_gsap_free_tier, gsd_phases_01_m001_01_summary_yetianimation_api, gsd_phases_02_m002_02_01_plan_s01_morph_removal, gsd_phases_02_m002_02_01_summary_keep_mouth_element, gsd_phases_02_m002_02_01_summary_morphsvg_removed [INFERRED 0.85]

## Communities (33 total, 7 thin omitted)

### Community 0 - "Win32 Hook & Input Core"
Cohesion: 0.03
Nodes (8): ALLOWED_URLS, CLICK_COUNT, FOCUS_PAUSE_TIMEOUT, GATE_TARGET, HOOK_THREAD, KEYLOG_ON, VCP_INPUT_TAG, WM_REHOOK

### Community 1 - "Features & Settings Konzepte"
Cohesion: 0.07
Nodes (42): Global activate hotkey (default Ctrl+Shift+V), Held modifiers released before simulated Alt+Tab, Auto-clear countdown after paste, Automatic line mode switch on paste, Buy Me a Coffee funding for macOS port, Configurable paste-to-target shortcut (M008 S02, default Enter), Double-click to type trigger, Element-bound keydown listeners removed, one paste path (+34 more)

### Community 2 - "Yeti-Animation"
Cohesion: 0.10
Nodes (30): blowText(), cheer(), dripTimeline(), endReaction(), getAngle(), getCoord(), getPosition(), headGroup() (+22 more)

### Community 3 - "Multi-Slot & Hotkeys (M004)"
Cohesion: 0.07
Nodes (25): T01 Multi-slot clipboard UI (3 numbered slots, auto-save), T02 Global hotkeys Ctrl+Shift+1/2/3 wired to slot paste, S04 Multi-slot clipboard and global hotkeys, tauri-plugin-global-shortcut, S04 UAT: slot switching, slot paste, global hotkeys, registration log, M001: Yeti paste tool milestone (AutoIt rewrite as Tauri app), S01 Tauri scaffold and Yeti SVG animation, window.yetiAnimation cross-module animation API (+17 more)

### Community 4 - "Release-Workflow Secrets"
Cohesion: 0.07
Nodes (33): permissions, runs-on, steps, GH_TOKEN, TAURI_SIGNING_PRIVATE_KEY, TAURI_SIGNING_PRIVATE_KEY_PASSWORD, jobs, build (+25 more)

### Community 5 - "Projektentscheidungen & Setup"
Cohesion: 0.08
Nodes (26): Legacy AutoIt script Virtual Copy Paste.au3, Codebase map snapshot (35 files), M001 S01 plan: Tauri scaffold and Yeti SVG animation, window.yetiAnimation API (coverEyes / uncoverEyes), M001 S02 plan: type_text Tauri command via SendInput, M001 S03 plan: mask toggle with Yeti arm cover, Auto-clear timer with Yeti countdown, Built-in auto-updater with proxy support (+18 more)

### Community 6 - "app.js UI-Logik"
Cohesion: 0.17
Nodes (25): announceInputMode(), applyInputMode(), attachInputListeners(), handleClear(), handleInputForAutoClear(), handleKeyDown(), handleLineModeToggleClick(), handleModeToggleClick() (+17 more)

### Community 7 - "tauri.conf.json"
Cohesion: 0.07
Nodes (27): app, security, windows, withGlobalTauri, build, frontendDist, bundle, active (+19 more)

### Community 8 - "package.json & Abhängigkeiten"
Cohesion: 0.09
Nodes (26): author, dependencies, gsap@^3.14.2, @tauri-apps/plugin-autostart@^2.5.1, @tauri-apps/plugin-clipboard-manager@^2.3.2, @tauri-apps/plugin-global-shortcut@^2.3.1, @tauri-apps/plugin-store@^2.4.2, @tauri-apps/plugin-updater@^2.10.1 (+18 more)

### Community 9 - "Tastatursimulation Regeln"
Cohesion: 0.12
Nodes (13): Project CLAUDE.md (Virtual Copy Paste), CRLF line endings in working tree, DE-DE target layout, EN-US target layout, M007 milestone validation (macOS port), macOS port (M007), Manual keyboard regression procedure, Notepad++ word completion eats Enter (known-bad target) (+5 more)

### Community 10 - "Update-Manifest-Skript"
Cohesion: 0.10
Nodes (17): conf, entry, manifest, [tag, repo, dist, notesFile], version, platform, name, on (+9 more)

### Community 11 - "macOS-Port Stubs"
Cohesion: 0.16
Nodes (15): Planned macOS cfg stubs for platform functions, core-graphics 0.24 and core-foundation 0.10 macOS dependencies, CGEventTap creation fails without Accessibility permission, wait_for_user_click_macos() via listen-only CGEventTap, AXIsProcessTrusted permission check and accessibility-missing event, Non-blocking accessibility banner with Grant Access button, open_accessibility_settings via x-apple.systempreferences URL, build-macos job in release workflow (+7 more)

### Community 12 - "Win32 Typen & Alt-Tab"
Cohesion: 0.16
Nodes (10): alt_tab(), cancel_hook_proc(), CancelHook, hwnd_desc(), keylog_flush(), keylog_note(), mouse_hook_proc(), pause_mouse_hook_proc() (+2 more)

### Community 13 - "Keyboard Layout Tabellen"
Cohesion: 0.26
Nodes (15): dede_char_to_scancode(), dede_dead_compose(), dede_is_dead(), EnterOpts, enus_char_to_scancode(), flush_dead_key(), is_dead_key(), make_key_input() (+7 more)

### Community 14 - "M004 Hotkey-Zuverlässigkeit"
Cohesion: 0.16
Nodes (13): M004 context (Hotkey and Paste Reliability), M004 roadmap, M004 milestone summary, M004 milestone validation, S01 assessment (M004, roadmap adjusted), S01 plan (M004): switch get_store to store, S01 summary (M004): hotkey persistence fix, S01 UAT (M004): hotkey persistence (+5 more)

### Community 15 - "Dependabot-Konfiguration"
Cohesion: 0.12
Nodes (15): patterns, patterns, default-days, actions, cargo, npm, patterns, interval (+7 more)

### Community 16 - "M005 Auto-Clear-Timer"
Cohesion: 0.24
Nodes (11): M005 context (Auto-Clear Timer with Yeti Countdown), M005 roadmap, M005 milestone summary, M005 milestone validation, M006 context (Clipboard Auto-Paste on Window Focus), M006 roadmap, Auto-clear timer for single-line input, Auto-paste clipboard into input on window focus (+3 more)

### Community 17 - "Tauri-Commands & Fenster"
Cohesion: 0.21
Nodes (12): always_on_top_enabled(), focus_child_window(), get_system_proxy(), get_version(), get_windows_system_proxy(), main(), open_settings(), position_child_near_main() (+4 more)

### Community 18 - "Core Paste & macOS CGEvent"
Cohesion: 0.17
Nodes (12): M001 S02 Assessment, S02 UAT: Core Paste Functionality, Windows SendInput character-by-character paste, M007 S02 Plan: CGEvent keyboard simulation, macOS CGEvent keyboard simulation (cmd_tab, unicode, EN-US keycodes), M007 S02 UAT, M007 S03 Plan: CGEventTap click detection, wait_for_user_click_macos (listen-only CGEventTap) (+4 more)

### Community 19 - "M003 Smart Focus Paste"
Cohesion: 0.25
Nodes (7): S02 Smart Focus Paste summary (M003), S02 Smart Focus Paste UAT (M003), M003 roadmap (UI Polish and Smart Focus Paste), M003 milestone summary, M003 milestone validation, M003 UI Polish and Smart Focus Paste, GetCursorPos/SetCursorPos + SendInput click focus pattern

### Community 20 - "Atomic-Flags Pause/Abbruch"
Cohesion: 0.33
Nodes (5): CANCEL_REQUESTED, CLICK_PAUSE, KEY_DROPPED, PAUSED, RESUME_REQUESTED

### Community 21 - "M006 Auto-Paste bei Fokus"
Cohesion: 0.40
Nodes (5): navigator.clipboard.readText() JS API, M006 Clipboard Auto-Paste on Window Focus, Replace modes: always and only-when-empty, M006 retroactive validation (verdict pass), Auto-paste excluded in multi-line mode

### Community 22 - "macOS CGEvent-Details"
Cohesion: 0.47
Nodes (4): cmd_tab() Cmd+Tab window switch via CGEvent, EN-US keycode mapping and send_vkey_char_enus_macos, send_enter_macos() with auto-indent clearing, send_unicode_char_macos via CGEventKeyboardSetUnicodeString

### Community 23 - "Mask-Toggle & Yeti-Augen"
Cohesion: 0.40
Nodes (5): M001 S03 Assessment, S03 Summary: Mask Toggle + Yeti Eye Covering, Mask toggle (password input, Yeti covers eyes), S03 UAT: Mask Toggle + Yeti Eye Covering, M002 S01 UAT: Yeti Animation Fix

### Community 24 - "Scaffold & GSAP-Risiko"
Cohesion: 0.67
Nodes (3): M001 S01 Assessment, GSAP morphSVG risk retired, S01 UAT: Tauri Scaffold + Yeti SVG Animation

### Community 25 - "macOS CI-Build"
Cohesion: 0.67
Nodes (3): M007 S05 Plan: CI/CD multi-platform build, release.yml macOS universal .dmg build job, M007 S05 UAT

## Ambiguous Edges - Review These
- `settings.js` → `Configurable paste-to-target shortcut (M008 S02, default Enter)`  [AMBIGUOUS]
  src/settings.html · relation: references
- `M007 milestone validation (macOS port)` → `Windows-only platform decision`  [AMBIGUOUS]
  .gsd/phases/07-macos-port/07-VALIDATION.md · relation: conceptually_related_to

## Knowledge Gaps
- **63 isolated node(s):** `virtual-copy-paste`, `Buy Me a Coffee funding for macOS port`, `S02 summary: configurable paste shortcut`, `core-graphics 0.24 and core-foundation 0.10 macOS dependencies`, `open_accessibility_settings via x-apple.systempreferences URL` (+58 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 230 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **7 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Auto-paste clipboard into input on window focus` connect `M005 Auto-Clear-Timer` to `Features & Settings Konzepte`, `app.js UI-Logik`?**
  _High betweenness centrality (0.024) - this node is a cross-community bridge._
- **What connects `virtual-copy-paste`, `Buy Me a Coffee funding for macOS port`, `S02 summary: configurable paste shortcut` to the rest of the system?**
  _63 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Win32 Hook & Input Core` be split into smaller, more focused modules?**
  _Cohesion score 0.030728709394205442 - nodes in this community are weakly interconnected._
- **Why does `onWindowFocusClipboard()` connect `app.js UI-Logik` to `M005 Auto-Clear-Timer`?**
  _High betweenness centrality (0.017) - this node is a cross-community bridge._
- **Should `Features & Settings Konzepte` be split into smaller, more focused modules?**
  _Cohesion score 0.0701344243132671 - nodes in this community are weakly interconnected._

### Low-confidence Hints
_AMBIGUOUS edges — the extractor was unsure. Verify before acting on these._

- **What is the exact relationship between `settings.js` and `Configurable paste-to-target shortcut (M008 S02, default Enter)`?**
  _Edge tagged AMBIGUOUS (relation: references) - confidence is low._
- **What is the exact relationship between `M007 milestone validation (macOS port)` and `Windows-only platform decision`?**
  _Edge tagged AMBIGUOUS (relation: conceptually_related_to) - confidence is low._