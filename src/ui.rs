use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Clear, Paragraph},
};

use crate::app::{App, GLYPHS, Tool};
use crate::color::{PALETTE, Rgb};
use crate::theme::{ACCENT, DIM, MUTED, OVERLAY_BG, SELECTED_BG, SELECTION_BG, SUBTLE, TEXT};

pub fn draw(frame: &mut Frame, app: &mut App) {
    let area = frame.area();
    // Click targets are rebuilt every frame; stale ones from hidden panels must not linger.
    app.clear_hits();
    if area.width < 34 || area.height < 10 {
        app.canvas_rect = Rect::default();
        frame.render_widget(
            Paragraph::new("smudge needs a little more room").style(Style::default().fg(TEXT)),
            area,
        );
        return;
    }

    let [header, body, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(4),
        Constraint::Length(2),
    ])
    .areas(area);

    let side = if area.width >= 94 { 20 } else { 0 };
    let ink = if area.width >= 112 { 26 } else { 0 };
    let [tools, canvas, swatches] = Layout::horizontal([
        Constraint::Length(side),
        Constraint::Min(24),
        Constraint::Length(ink),
    ])
    .areas(body);

    draw_header(frame, header, app);
    if side > 0 {
        draw_tools(frame, tools, app);
    }
    if ink > 0 {
        draw_ink(frame, swatches, app);
    }
    draw_canvas(frame, canvas, app);
    draw_footer(frame, footer, app);
    if app.help_open() {
        draw_help(frame, area);
    }
}

fn draw_header(frame: &mut Frame, area: Rect, app: &App) {
    let logo = Line::from(vec![
        Span::styled(" ▓▒░ ", Style::default().fg(ACCENT)),
        Span::styled(
            "s m u d g e",
            Style::default().fg(TEXT).add_modifier(Modifier::BOLD),
        ),
        Span::styled(" ░▒▓", Style::default().fg(ACCENT)),
        Span::styled("   ink ", Style::default().fg(MUTED)),
        Span::styled(app.glyph.to_string(), Style::default().fg(app.fg.into())),
        Span::styled(format!(" {}", app.fg.hex()), Style::default().fg(SUBTLE)),
        Span::styled("  size ", Style::default().fg(MUTED)),
        Span::styled(app.brush.to_string(), Style::default().fg(SUBTLE)),
        Span::styled("   ? for help", Style::default().fg(DIM)),
    ]);
    frame.render_widget(Paragraph::new(logo), area);
}

fn draw_tools(frame: &mut Frame, area: Rect, app: &mut App) {
    let block = panel("tools");
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let mut rows = Vec::new();
    for (i, tool) in Tool::ALL.into_iter().enumerate() {
        if i as u16 >= inner.height {
            break;
        }
        app.tool_hits
            .push((Rect::new(inner.x, inner.y + i as u16, inner.width, 1), tool));
        let selected = tool == app.tool;
        let mut style = Style::default().fg(if selected { TEXT } else { MUTED });
        if selected {
            style = style.bg(SELECTED_BG);
        }
        rows.push(Line::from(vec![
            Span::styled(if selected { " ▌ " } else { "   " }, style),
            Span::styled(format!("{} {:<7}", tool.icon(), tool.name()), style),
            Span::styled(
                format!(" {}", tool.key()),
                Style::default().fg(if selected { ACCENT } else { DIM }),
            ),
        ]));
    }
    frame.render_widget(Paragraph::new(rows), inner);
}

fn draw_ink(frame: &mut Frame, area: Rect, app: &mut App) {
    let block = panel("ink");
    let inner = block.inner(area);
    frame.render_widget(block, area);

    // Only register click targets for rows that are actually on screen.
    let row_at = |offset: u16| (offset < inner.height).then_some(inner.y + offset);
    let mut lines = Vec::new();

    for row in 0..2 {
        let mut spans = vec![Span::raw(" ")];
        for col in 0..8 {
            let rgb = PALETTE[row * 8 + col];
            let span = if app.fg == rgb {
                let mark = if rgb.luma() > 0.5 {
                    Color::Black
                } else {
                    Color::White
                };
                Span::styled("◂▸", Style::default().fg(mark).bg(rgb.into()))
            } else {
                Span::styled("██", Style::default().fg(rgb.into()))
            };
            spans.push(span);
            spans.push(Span::raw(" "));
            if let Some(y) = row_at(row as u16) {
                app.swatch_hits
                    .push((Rect::new(inner.x + 1 + col as u16 * 3, y, 2, 1), rgb));
            }
        }
        lines.push(Line::from(spans));
    }

    lines.push(Line::from(""));
    lines.push(Line::from(vec![
        Span::styled("  fg    ", Style::default().fg(MUTED)),
        Span::styled(app.fg.hex(), Style::default().fg(TEXT)),
    ]));
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "  glyphs",
        Style::default().fg(MUTED),
    )));

    for row in 0..2 {
        let mut spans = vec![Span::raw("  ")];
        for col in 0..8 {
            let value = GLYPHS[row * 8 + col];
            let selected = app.glyph == value;
            let style = if selected {
                Style::default()
                    .fg(app.fg.into())
                    .add_modifier(Modifier::REVERSED)
            } else {
                Style::default().fg(MUTED)
            };
            spans.push(Span::styled(value.to_string(), style));
            spans.push(Span::raw(" "));
            if let Some(y) = row_at(6 + row as u16) {
                app.glyph_hits
                    .push((Rect::new(inner.x + 2 + col as u16 * 2, y, 1, 1), value));
            }
        }
        lines.push(Line::from(spans));
    }

    lines.push(Line::from(""));
    let mut pips = vec![Span::styled("  size  ", Style::default().fg(MUTED))];
    for i in 1..=8u8 {
        let on = i <= app.brush;
        pips.push(Span::styled(
            if on { "▰" } else { "▱" },
            Style::default().fg(if on { ACCENT } else { DIM }),
        ));
        if let Some(y) = row_at(9) {
            app.brush_hits
                .push((Rect::new(inner.x + 7 + i as u16, y, 1, 1), i));
        }
    }
    lines.push(Line::from(pips));
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "  1-8 / shift+1-8",
        Style::default().fg(DIM),
    )));
    frame.render_widget(Paragraph::new(lines), inner);
}

fn draw_canvas(frame: &mut Frame, area: Rect, app: &mut App) {
    let title = format!(
        "canvas · {}×{} · {},{}",
        area.width.saturating_sub(2),
        area.height.saturating_sub(2),
        app.cursor.0,
        app.cursor.1
    );
    let block = panel(&title);
    let inner = block.inner(area);
    frame.render_widget(block, area);
    app.canvas_rect = inner;

    if inner.width == 0 || inner.height == 0 {
        return;
    }
    app.set_view(inner.width, inner.height);
    let (vw, vh) = (inner.width, inner.height);
    let visible = |x: u16, y: u16| x < vw && y < vh;

    let buf = frame.buffer_mut();
    for y in 0..vh {
        for x in 0..vw {
            let cell = app.canvas.get(x, y);
            let out = &mut buf[(inner.x + x, inner.y + y)];

            if !cell.is_blank() {
                out.set_char(cell.ch);
                out.set_fg(cell.fg_color());
                out.set_bg(cell.bg_color());
                continue;
            }
            let under = app
                .underlay_visible
                .then(|| {
                    app.underlay
                        .get(y as usize * app.canvas.width as usize + x as usize)
                })
                .flatten()
                .filter(|under| !under.is_blank());
            if let Some(under) = under {
                out.set_char(under.ch);
                out.set_fg(shade(under.fg));
                out.set_bg(under.bg.map_or(Color::Reset, shade));
            } else {
                let dot = x % 4 == 2 && y % 2 == 0;
                out.set_char(if dot { '·' } else { ' ' });
                out.set_fg(if dot { DIM } else { Color::Reset });
                out.set_bg(Color::Reset);
            }
        }
    }

    for &(x, y, cell) in &app.preview {
        if visible(x, y) {
            let out = &mut buf[(inner.x + x, inner.y + y)];
            out.set_char(cell.ch);
            out.set_fg(cell.fg_color());
            out.set_bg(cell.bg_color());
        }
    }

    if let Some((x0, y0, x1, y1)) = app.selection {
        let (x0, x1) = (x0.min(x1), x0.max(x1));
        let (y0, y1) = (y0.min(y1), y0.max(y1));
        let phase = (app.started.elapsed().as_millis() / 140) as u16;
        for y in y0..=y1.min(vh.saturating_sub(1)) {
            for x in x0..=x1.min(vw.saturating_sub(1)) {
                let out = &mut buf[(inner.x + x, inner.y + y)];
                out.set_bg(SELECTION_BG);
                if x == x0 || x == x1 || y == y0 || y == y1 {
                    let ant = if x.wrapping_add(y).wrapping_add(phase) % 2 == 0 {
                        '▚'
                    } else {
                        '▞'
                    };
                    out.set_char(ant);
                    out.set_fg(ACCENT);
                }
            }
        }
    }

    if app.pasting
        && let Some(clip) = app.clipboard()
    {
        let (cx, cy) = app.cursor;
        for y in 0..clip.height {
            for x in 0..clip.width {
                let (px, py) = (cx.saturating_add(x), cy.saturating_add(y));
                if visible(px, py) {
                    let cell = clip.cells[y as usize * clip.width as usize + x as usize];
                    let out = &mut buf[(inner.x + px, inner.y + py)];
                    out.set_char(cell.ch);
                    out.set_fg(cell.fg_color());
                    out.set_bg(cell.bg_color());
                }
            }
        }
        let w = clip.width.saturating_sub(1);
        let h = clip.height.saturating_sub(1);
        let corners = [((0, 0), '┌'), ((w, 0), '┐'), ((0, h), '└'), ((w, h), '┘')];
        for ((x, y), corner) in corners {
            let (px, py) = (cx.saturating_add(x), cy.saturating_add(y));
            if visible(px, py) {
                let out = &mut buf[(inner.x + px, inner.y + py)];
                out.set_char(corner);
                out.set_fg(ACCENT);
                out.set_bg(SELECTION_BG);
            }
        }
    }

    if let Some((ax, ay)) = app.anchor
        && visible(ax, ay)
    {
        let out = &mut buf[(inner.x + ax, inner.y + ay)];
        out.set_char('+');
        out.set_fg(ACCENT);
        out.set_bg(Color::Reset);
    }

    let (cx, cy) = app.cursor;
    if visible(cx, cy) {
        let out = &mut buf[(inner.x + cx, inner.y + cy)];
        if app.blink() {
            out.set_style(
                Style::default()
                    .fg(app.fg.into())
                    .add_modifier(Modifier::REVERSED),
            );
        } else if out.symbol() == " " {
            out.set_char('·');
            out.set_fg(app.fg.into());
        }
    }
}

fn draw_footer(frame: &mut Frame, area: Rect, app: &App) {
    let sep = || Span::styled("  ·  ", Style::default().fg(DIM));
    let (x, y) = app.cursor;
    let mut status = vec![
        Span::styled(" x ", Style::default().fg(MUTED)),
        Span::styled(format!("{x:02}"), Style::default().fg(TEXT)),
        Span::styled("  y ", Style::default().fg(MUTED)),
        Span::styled(format!("{y:02}"), Style::default().fg(TEXT)),
        sep(),
        Span::styled(app.tool.name(), Style::default().fg(ACCENT)),
    ];
    if matches!(app.tool, Tool::Rect | Tool::Circle) {
        status.push(Span::styled(
            if app.fill_shapes {
                " solid"
            } else {
                " outline"
            },
            Style::default().fg(MUTED),
        ));
    }

    if app.image_path.is_some() {
        status.push(sep());
        status.push(Span::styled(
            if app.underlay_visible {
                "trace"
            } else {
                "trace off"
            },
            Style::default().fg(MUTED),
        ));
    }

    if let Some((x0, y0, x1, y1)) = app.selection {
        let w = x1.abs_diff(x0) + 1;
        let h = y1.abs_diff(y0) + 1;
        status.push(sep());
        status.push(Span::styled(
            format!("sel {w}x{h}"),
            Style::default().fg(TEXT),
        ));
    }
    status.push(sep());
    status.push(Span::styled(
        if app.pasting {
            "arrows/mouse move · space/click stamps · esc cancels"
        } else if app.anchor.is_some() {
            "space/click finishes · esc cancels"
        } else {
            "space or click to draw"
        },
        Style::default().fg(MUTED),
    ));

    if app.undo_len() > 0 {
        status.push(sep());
        status.push(Span::styled(
            format!("{} undo", app.undo_len()),
            Style::default().fg(MUTED),
        ));
    }

    let key = |text: &'static str| Span::styled(text, Style::default().fg(ACCENT));
    let label = |text: &'static str| Span::styled(text, Style::default().fg(MUTED));
    let hints = if let Some(command) = app.command() {
        Line::from(vec![
            key(" :"),
            Span::styled(command.to_string(), Style::default().fg(TEXT)),
            key("█"),
            Span::styled(
                "  save · open · image · color · clear · view · q",
                Style::default().fg(DIM),
            ),
        ])
    } else if let Some(message) = app.message() {
        Line::from(vec![
            key(" ▸ "),
            Span::styled(message.to_string(), Style::default().fg(TEXT)),
        ])
    } else if app.tool == Tool::Select || app.pasting {
        Line::from(vec![
            key(" drag"),
            label(" select   "),
            key("^a"),
            label(" all   "),
            key("^c"),
            label(" copy   "),
            key("^x"),
            label(" cut   "),
            key("^v"),
            label(" paste   "),
            key("del"),
            label(" clear   "),
            key("esc"),
            label(" drop"),
        ])
    } else {
        Line::from(vec![
            key(" f"),
            label(" solid   "),
            key("^z"),
            label(" undo   "),
            key("[ ]"),
            label(" glyph   "),
            key("- ="),
            label(" size   "),
            key(":"),
            label(" command   "),
            key("tab"),
            label(" trace   "),
            key("?"),
            label(" help   "),
            key("q"),
            label(" quit"),
        ])
    };
    frame.render_widget(Paragraph::new(vec![Line::from(status), hints]), area);
}

fn draw_help(frame: &mut Frame, area: Rect) {
    let head = |left: &'static str, mid: &'static str, right: &'static str| {
        Line::from(vec![
            Span::styled(format!("  {left:<16}"), Style::default().fg(ACCENT)),
            Span::styled(format!("{mid:<19}"), Style::default().fg(ACCENT)),
            Span::styled(right, Style::default().fg(ACCENT)),
        ])
    };
    let row = |left: &'static str, mid: &'static str, right: &'static str| {
        Line::from(vec![
            Span::styled(format!("  {left:<16}"), Style::default().fg(TEXT)),
            Span::styled(format!("{mid:<19}"), Style::default().fg(TEXT)),
            Span::styled(right, Style::default().fg(TEXT)),
        ])
    };

    let lines = vec![
        Line::from(""),
        head("DRAW", "SHAPES", "CANVAS"),
        row("p  pencil", "l  line", "space  draw/place"),
        row("e  eraser", "r  rect", "drag   paint"),
        row("g  fill", "c  circle", "rmb    erase"),
        row("i  pick", "f  solid/outline", "arrows move"),
        Line::from(""),
        head("SELECT", "HISTORY", "FILES"),
        row("s  select", "^z  undo", "^s  save"),
        row("^a all", "^y  redo", "^o  open"),
        row("^c copy  ^x cut", "^n  clear all", ":w :e  <path>"),
        row("^v paste", "del clear sel", ":image <path>"),
        Line::from(""),
        head("INK", "VIEW", "MORE"),
        row("1-8 !-*  colour", "tab  trace", ":color #hex"),
        row("[ ]  glyph", "v    kitty view", "esc  cancel"),
        row("- =  brush size", "wheel  glyph", "q    quit"),
        Line::from(""),
        Line::from(vec![
            Span::styled("      ▓▒░ ", Style::default().fg(ACCENT)),
            Span::styled(
                "draw something",
                Style::default().fg(TEXT).add_modifier(Modifier::BOLD),
            ),
            Span::styled(" ░▒▓", Style::default().fg(ACCENT)),
        ]),
    ];

    let width = 64.min(area.width.saturating_sub(2));
    let height = (lines.len() as u16 + 2).min(area.height.saturating_sub(2));
    let popup = Rect::new(
        area.x + area.width.saturating_sub(width) / 2,
        area.y + area.height.saturating_sub(height) / 2,
        width,
        height,
    );
    frame.render_widget(Clear, popup);

    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(ACCENT))
        .style(Style::default().bg(OVERLAY_BG))
        .title(Span::styled(
            " smudge · keys · ? closes ",
            Style::default().fg(ACCENT),
        ));
    let inner = block.inner(popup);
    frame.render_widget(block, popup);
    frame.render_widget(Paragraph::new(lines), inner);
}

fn panel(title: &str) -> Block<'_> {
    Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(DIM))
        .title(Span::styled(
            format!(" {title} "),
            Style::default().fg(SUBTLE),
        ))
}

fn shade(rgb: Rgb) -> Color {
    rgb.dim(200).into()
}
