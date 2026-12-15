<p align="center">
  <img src="assets/zwaybar.svg" width="136" height="124" alt="zwaybar logo">
</p>

# zwaybar

A minimal status bar written in plain Rust (no external crates). It is not a
compositor bar itself: it speaks the **i3bar protocol** on stdout, and
**swaybar** renders it. Each poll cycle prints one JSON array of blocks.

![zwaybar running in swaybar: BAT 80%, VOL 81%, LUM 100%, 22:21:31, WX Partly Cloudy +9°C](docs/ex.png)

*The default config in swaybar: battery, volume, brightness, clock and
weather, each in its own pastel colour.*

## Build

```sh
make          # debug build -> ./zwaybar
make release  # optimized build
make check    # type-check only
make run      # build + run (prints JSON until killed)
```

Requires `rustc` with edition 2024 support. That's the only dependency.

## Wiring it up (sway)

`status_command` in `~/.config/sway/config` starts zwaybar as swaybar's child:

```
bar {
    position top
    status_command /home/poulpy/project/zwaybar/zwaybar

    colors {
        statusline #ffffff
        background #32323200

        # swaybar draws a default vertical line between blocks. Colors take
        # #RRGGBBAA, so a fully transparent alpha hides it. (focused_separator
        # falls back to this value, so one line is enough.)
        separator #00000000

        inactive_workspace #32323200 #32323200 #5c5c5c
    }
}
```

After editing, reload with `$mod+Shift+c` or `swaymsg reload`.

Two other ways to get rid of the separator lines, if you ever want them back
as real gaps or symbols instead of colors:

- `separator_symbol <text>` in the `bar { }` block replaces the line with text.
- The protocol itself allows per-block control (`man 7 swaybar-protocol`):
  `"separator": false` on a block suppresses the line after it, and
  `"separator_block_width": N` tunes the spacing. zwaybar currently does not
  emit either field, so swaybar's defaults apply.

## Configuration

The bar contents live in **`config.rs`** (included via `#[path]`, not a crate).
`get_config()` is a plain Rust function that builds a `zwaybar_config` with
chained calls. Widgets render left to right in the order they are added.
Rebuild after editing.

```rust
pub fn get_config() -> zwaybar_config {
    zwaybar_config::init()
        .add_widget(Box::new(Label::new("VOL").set_color(Colors::PASTEL_BLUE)))
        .add_widget(Box::new(Volume::new().set_color(Colors::PASTEL_BLUE)))
        .add_widget(Box::new(Clock::new().set_color(Colors::PASTEL_PURPLE)))
        .kill_sibling(true)
        .build()
}
```

| Builder call         | Effect |
|----------------------|--------|
| `init()`             | empty config, `kill_sibling` off |
| `add_widget(Box<dyn Widget>)` | appends a widget |
| `kill_sibling(bool)` | on startup, `kill` every other process named `zwaybar` (avoids duplicate bars after `swaymsg reload`) |
| `build()`            | finishes the chain |

Widgets that ship but are not in the default config (`AiUsage`, `Cpu`, `Disk`,
`Lunar`, `Memory`) have commented-out `use` lines at the top of `config.rs`.
Uncomment the matching line before you add one.

### Colors

`Colors` (`data.rs`) has two sets of colours:

- Saturated: `RED ORANGE YELLOW GREEN CYAN BLUE PURPLE MAGENTA PINK WHITE GRAY BLACK`
- Pastel: `PASTEL_{RED, CORAL, ORANGE, YELLOW, LIME, GREEN, MINT, CYAN, BLUE,
  PERIWINKLE, PURPLE, LILAC, PINK, ROSE, GRAY, SAND, SLATE}`

The default config uses green (battery), blue (volume), yellow (brightness),
purple (clock) and cyan (weather).

### Naming convention: widgets show values, labels show names

Widgets never print their own name — `Volume` renders `44%`, not `VOL 44%`.
The name is a `Label` widget placed in front of it, in the same color, so the
pair reads as one module:

```
BAT 100%  ·  VOL 44%  ·  LUM 1%  ·  08:44:12  ·  WX ☁️ Overcast +3°C
 ^Label    ^Volume     ^Label ...  (Clock needs no label, it is self-describing)
```

Fallback states are values too: `n/a`, `--%`, `MUTE`. `Label::new("")` falls
back to the text `zwaybar`.

### Traits

Every widget implements:

- `Widget` (`data.rs`): `get_name`, `render` (one JSON block line), `update`
  (poll, called every 5 s), `hide`, and optionally `click(button, double)`.
- `WidgetMut`: `set_color` builder.

## Widgets

| Widget     | Reads                                          | Clicks |
|------------|------------------------------------------------|--------|
| `Label`    | text given in config; `with_uptime()` adds `up 3d 4h` from `/proc/uptime` | — |
| `Battery`  | `/sys/class/power_supply/` (first battery found, not summed); red + override under 20 % discharging | — |
| `Volume`   | `wpctl` (PipeWire), falls back to `amixer` (ALSA) | left = mute toggle, scroll = ±5 % |
| `Brightness` | `/sys/class/backlight/`; prefers intel/amdgpu/nvbacklight | left = cycle 25/50/75/100 %, scroll = ±5 % (needs `brightnessctl` + udev permission; silently no-op otherwise) |
| `Clock`    | system clock via `date +%H:%M:%S` (chrony-synced, TZ applied — deliberately not raw `/sys/class/rtc/rtc0/time`, which is UTC and would lag the wall clock by the timezone offset) | — |
| `Weather`  | wttr.in one-liner via `curl`, refetch ≤ every 30 min, keeps last good value on failure | — |
| `Cpu`      | `/proc/stat` delta between cycles + `/proc/loadavg` tooltip | — |
| `Memory`   | `/proc/meminfo`                                | — |
| `Disk`     | `df -kP /`                                     | — |
| `Lunar`    | computed moon phase (icon + illumination %; the icon stands in for a name, no label needed) | — |
| `AiUsage`  | token counters in recent Claude Code transcripts (`~/.claude/projects`) — **approximation, not a quota reading** | left = force rescan |

Click events: zwaybar requests them in its handshake (`"click_events": true`)
and parses swaybar's stdin; `Volume`/`Brightness`/`AiUsage` react, the rest
ignore them. After a click, the bar redraws on the next 200 ms tick instead
of waiting for the 5 s poll.

## Logo

The mark is a derpy face whose mouth is an orange `Z` with its tongue out:
zwaybar is swaybar that can't quite say its own name ("thwaybar!!"). The source
is `assets/zwaybar.svg`. The design canvas, with the wordmark, dark variant,
GitHub social preview, README header mockup and palette (orange `#F7A41D`,
blue `#4FB3F0`, pink `#FF7A9A`, ink `#16161D`), is at
<https://claude.ai/artifact/6QPULyymm7ZNyhgdKqp27q> (private until shared).

## Caveats

- The loop in `main.rs` wakes every 200 ms to handle clicks and redraws every
  5 s. `Weather` (30 min) and `AiUsage` (60 s) limit their own refreshes.
- The `name` field in the JSON is swaybar's block identifier; all labels share
  the name `Label`.
