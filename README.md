# draw-rs

smudge, a sketchpad for the terminal. Draw with the mouse or the keyboard in
colour block glyphs, trace over an image, and save sketches as JSON.

## Install

Download `draw-rs-x86_64-linux` from the
[latest release](https://github.com/karan-rusty/draw-rs/releases/latest), or
build it (Rust 1.88 or newer):

```sh
cargo install --git https://github.com/karan-rusty/draw-rs
```

## Use

Run `draw-rs` and press `?` for the full key list.

| Key | Action |
| --- | --- |
| `p` `e` `l` `r` `c` `g` `s` `i` | pencil, eraser, line, rect, circle, fill, select, pick |
| space, left click | draw |
| right click | erase |
| `1`–`8`, shift+`1`–`8` | colour |
| `[` `]` | glyph |
| `-` `=` | brush size |
| `^z` `^y` | undo, redo |
| `^s` `^o` | save, open `sketch.json` |
| `:w path`, `:e path` | save, open another file |
| `:image path` | trace an image |
| `q` | quit |

`v` shows the traced image at full resolution in kitty, Ghostty, or WezTerm.
