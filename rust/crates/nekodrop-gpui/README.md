# NekoDrop GPUI · Windows visual preview

Isolated development target, not the installed client. From rust/:

    cargo run --locked -p nekodrop-gpui -- --demo

No arguments selects the same in-memory fixtures. The demo never connects to
the transfer service or saves settings. --local instead reads existing
settings and history via nekodrop-core; it is not a live transfer client.

* --snapshot freezes animation for visual comparison and expands the main
  window to the reference height. --receiving uses the compact window.
* --list / --grid switch the initial layout.
* --history / --wifi / --settings / --send select a preview window.
* --measure samples five seconds of GPUI Render intervals, skipping the first
  twelve intervals. Use stdout redirection on Windows. Not a GPU present test.

Reference: app/client/Radar.cs, RadarView.xaml and WPF snapshot states.
This preview covers the light Chinese layout, not full settings, drag/drop,
network operations, tray, updates or IPC. Some controls are visual only.
No Tauri or WebView is used for drawing. GPUI and the existing core still
include transitive dependencies outside the proposed lightweight budget.
